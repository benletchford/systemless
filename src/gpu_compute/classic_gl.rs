//! Shared wgpu render pipeline for Classic OpenGL 1.2 with synchronous
//! RGBA8/Depth32Float readback into `ClassicGlFramebuffer`.
//!
//! Host-agnostic (`wgpu-compute` feature): takes a caller-supplied
//! `wgpu::Device`, `wgpu::Queue`, and [`ComputeHealth`], with no native
//! backend or blocking runtime dependency.

use super::{read_mapped, ComputeHealth, Scopes};
use crate::loader::ppc::classic_gl::consts::*;
use crate::loader::ppc::classic_gl::gpu::{
    ClassicGlGpuBatch, ClassicGlGpuCommand, ClassicGlGpuDrawState, ClassicGlGpuFlushStats,
    ClassicGlGpuSamplerState, ClassicGlGpuTextureKey, ClassicGlGpuTextureSnapshot,
    ClassicGlGpuUnitState, ClassicGlGpuVertex,
};
use crate::loader::ppc::classic_gl::texture::BaseFormat;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

const VERTEX_STRIDE: u64 = 80;
const DRAW_UNIFORM_BYTES: usize = 176;
const MAX_CACHED_TEXTURES: usize = 1024;
const MAX_CACHED_SAMPLERS: usize = 256;
const MAX_CACHED_PIPELINES: usize = 512;
const MAX_CACHED_BIND_GROUPS: usize = 1024;

const SEED_DEPTH_WGSL: &str = r#"
@group(0) @binding(0)
var seed_depth_tex: texture_2d<f32>;

@vertex
fn vs_seed_depth(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(idx & 1u) * 4 - 1);
    let y = f32(i32(idx >> 1u) * 4 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

struct SeedDepthOut {
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_seed_depth(@builtin(position) pos: vec4<f32>) -> SeedDepthOut {
    let d = textureLoad(seed_depth_tex, vec2<i32>(pos.xy), 0).r;
    return SeedDepthOut(clamp(d, 0.0, 1.0));
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PipelineKey {
    color_mask: [bool; 4],
    depth_write: bool,
    depth_compare: u32,
    cull_mode: u8, // 0=none, 1=front, 2=back
    front_face_cw: bool,
    blend_enabled: bool,
    blend_src: u32,
    blend_dst: u32,
    polygon_offset_enabled: bool,
    polygon_offset_factor_bits: u32,
    polygon_offset_units_bits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TextureSlotKey {
    texture_id: u64,
    base_level: u32,
    max_level: u32,
    mipmapped: bool,
}

impl TextureSlotKey {
    fn from_key(key: ClassicGlGpuTextureKey) -> Self {
        Self {
            texture_id: key.texture_id,
            base_level: key.base_level,
            max_level: key.max_level,
            mipmapped: key.mipmapped,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TexBindGroupKey {
    view0: Option<u64>,
    samp0: Option<ClassicGlGpuSamplerState>,
    view1: Option<u64>,
    samp1: Option<ClassicGlGpuSamplerState>,
}

// Bind groups hold texture views, so callers must also drop them on eviction.
fn trim_texture_cache<K: Eq + std::hash::Hash, T>(
    cache: &mut HashMap<K, T>,
    keys: impl ExactSizeIterator<Item = K>,
) -> bool {
    if cache.len().saturating_add(keys.len()) <= MAX_CACHED_TEXTURES {
        return false;
    }
    let active: std::collections::HashSet<_> = keys.collect();
    let before = cache.len();
    cache.retain(|key, _| active.contains(key));
    cache.len() != before
}

struct CachedTexture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    width: u32,
    height: u32,
    mip_count: u32,
    view_id: u64,
}

struct CachedSlotTexture {
    image_revision: u64,
    cached: CachedTexture,
}

enum ResolvedTexRef {
    Slot(TextureSlotKey),
    MultiRev(ClassicGlGpuTextureKey),
}

struct ColorTargetSlot {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// `(fb_id, color_plane_id, color_revision)` currently resident in `texture`.
    resident: Option<(u64, u64, u64)>,
}

struct RenderTargets {
    width: u32,
    height: u32,
    color_slots: [ColorTargetSlot; 2],
    next_evict_slot: usize,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    seed_depth_texture: wgpu::Texture,
    seed_depth_bind_group: wgpu::BindGroup,
}

struct MutableState {
    targets: Option<RenderTargets>,
    /// `(fb_id, depth_revision)` currently resident in `targets.depth_texture`.
    resident_depth: Option<(u64, u64)>,
    vertex_buffer: Option<(wgpu::Buffer, u64)>,
    uniform_buffer: Option<(wgpu::Buffer, u64, wgpu::BindGroup)>,
    readback_buffer: Option<(wgpu::Buffer, u64)>,
    pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
    slot_textures: HashMap<TextureSlotKey, CachedSlotTexture>,
    multi_rev_textures: HashMap<ClassicGlGpuTextureKey, CachedTexture>,
    next_view_id: u64,
    samplers: HashMap<ClassicGlGpuSamplerState, wgpu::Sampler>,
    tex_bind_groups: HashMap<TexBindGroupKey, wgpu::BindGroup>,
    vertex_staging: Vec<u8>,
    uniform_staging: Vec<u8>,
}

impl MutableState {
    fn new() -> Self {
        Self {
            targets: None,
            resident_depth: None,
            vertex_buffer: None,
            uniform_buffer: None,
            readback_buffer: None,
            pipelines: HashMap::new(),
            slot_textures: HashMap::new(),
            multi_rev_textures: HashMap::new(),
            next_view_id: 1,
            samplers: HashMap::new(),
            tex_bind_groups: HashMap::new(),
            vertex_staging: Vec::new(),
            uniform_staging: Vec::new(),
        }
    }

    fn alloc_view_id(&mut self) -> u64 {
        let id = self.next_view_id;
        self.next_view_id = self.next_view_id.wrapping_add(1).max(1);
        id
    }

    fn texture_view(&self, tex_ref: &ResolvedTexRef) -> Option<&wgpu::TextureView> {
        match tex_ref {
            ResolvedTexRef::Slot(slot_key) => self.slot_textures.get(slot_key).map(|e| &e.cached.view),
            ResolvedTexRef::MultiRev(key) => self.multi_rev_textures.get(key).map(|t| &t.view),
        }
    }
}

/// Classic OpenGL 1.2 hardware render pipeline on one wgpu device.
pub struct ClassicGlCompute {
    health: Arc<dyn ComputeHealth>,
    pub device: wgpu::Device,
    queue: wgpu::Queue,
    shader: wgpu::ShaderModule,
    uniform_bgl: wgpu::BindGroupLayout,
    tex_bgl: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    seed_depth_bgl: wgpu::BindGroupLayout,
    seed_depth_pipeline: wgpu::RenderPipeline,
    _dummy_texture: wgpu::Texture,
    dummy_view: wgpu::TextureView,
    dummy_sampler: wgpu::Sampler,
    uniform_stride: usize,
    state: RefCell<MutableState>,
}

impl ClassicGlCompute {
    pub async fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        health: Arc<dyn ComputeHealth>,
    ) -> Result<Self, String> {
        let scopes = Scopes::push(&device);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Classic GL rasterizer"),
            source: wgpu::ShaderSource::Wgsl(include_str!("classic_gl.wgsl").into()),
        });
        let seed_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Classic GL depth seed"),
            source: wgpu::ShaderSource::Wgsl(SEED_DEPTH_WGSL.into()),
        });

        let uniform_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Classic GL draw uniform layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
                },
                count: None,
            }],
        });

        let tex_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Classic GL texture units layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Classic GL pipeline layout"),
            bind_group_layouts: &[Some(&uniform_bgl), Some(&tex_bgl)],
            immediate_size: 0,
        });

        let seed_depth_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Classic GL depth seed layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let seed_depth_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Classic GL depth seed pipeline layout"),
            bind_group_layouts: &[Some(&seed_depth_bgl)],
            immediate_size: 0,
        });
        let seed_depth_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Classic GL depth seed pipeline"),
            layout: Some(&seed_depth_pl),
            vertex: wgpu::VertexState {
                module: &seed_shader,
                entry_point: Some("vs_seed_depth"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &seed_shader,
                entry_point: Some("fs_seed_depth"),
                compilation_options: Default::default(),
                targets: &[],
            }),
            multiview_mask: None,
            cache: None,
        });

        let dummy_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Classic GL dummy 1x1"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            dummy_texture.as_image_copy(),
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            dummy_texture.size(),
        );
        let dummy_view = dummy_texture.create_view(&Default::default());
        let dummy_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Classic GL dummy sampler"),
            ..Default::default()
        });

        if let Some(error) = scopes.pop_unrecorded().await {
            return Err(error);
        }
        health.check()?;

        let min_align = device.limits().min_uniform_buffer_offset_alignment.max(256) as usize;
        let uniform_stride = DRAW_UNIFORM_BYTES.div_ceil(min_align) * min_align;
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "[GPU] Classic GL wgpu pipeline: {}",
            device.adapter_info().name
        );

        Ok(Self {
            health,
            device,
            queue,
            shader,
            uniform_bgl,
            tex_bgl,
            pipeline_layout,
            seed_depth_bgl,
            seed_depth_pipeline,
            _dummy_texture: dummy_texture,
            dummy_view,
            dummy_sampler,
            uniform_stride,
            state: RefCell::new(MutableState::new()),
        })
    }

    pub async fn execute_batch(
        &self,
        batch: &ClassicGlGpuBatch,
        color: &mut [[u8; 4]],
        depth: &mut [f32],
    ) -> Result<ClassicGlGpuFlushStats, String> {
        self.health.check()?;
        let width = batch.width;
        let height = batch.height;
        let pixel_count = width as usize * height as usize;
        if width == 0 || height == 0 || color.len() != pixel_count || depth.len() != pixel_count {
            return Err("Classic GL GPU batch dimensions mismatch framebuffer".to_owned());
        }
        let limits = self.device.limits();
        let max_dim = limits.max_texture_dimension_2d;
        if width > max_dim || height > max_dim {
            return Err(format!(
                "Classic GL framebuffer {width}x{height} exceeds max texture dimension {max_dim}"
            ));
        }
        for tex in &batch.textures {
            let Some(base) = tex.levels.first() else {
                return Err("Classic GL texture snapshot missing base level".to_owned());
            };
            if base.width == 0 || base.height == 0 || base.width > max_dim || base.height > max_dim {
                return Err(format!(
                    "Classic GL texture {}x{} exceeds max texture dimension {max_dim}",
                    base.width, base.height
                ));
            }
            let (mut expected_w, mut expected_h) = (base.width, base.height);
            for (level_idx, img) in tex.levels.iter().enumerate() {
                if level_idx > 0 {
                    if expected_w == 1 && expected_h == 1 {
                        return Err("Classic GL texture mip chain exceeds 1x1".to_owned());
                    }
                    expected_w = (expected_w / 2).max(1);
                    expected_h = (expected_h / 2).max(1);
                }
                if img.width != expected_w
                    || img.height != expected_h
                    || img.texels.len() != expected_w as usize * expected_h as usize
                {
                    return Err(format!(
                        "Classic GL texture mip {level_idx} extent {}x{} mismatches expected {expected_w}x{expected_h}",
                        img.width, img.height
                    ));
                }
            }
        }

        // Pre-fold leading full-screen unmasked clears and reject oversized
        // batches BEFORE borrowing mutable GPU state or staging any texture
        // uploads, so an oversized batch leaves caches and targets untouched.
        let mut cmd_start = 0usize;
        let mut init_clear_color: Option<wgpu::Color> = None;
        let mut init_clear_depth: Option<f32> = None;
        let mut color_overwritten_by_load = false;
        let mut depth_overwritten_by_load = false;
        while cmd_start < batch.commands.len() {
            let ClassicGlGpuCommand::Clear(clear) = &batch.commands[cmd_start] else {
                break;
            };
            let full_rect = clear.scissor.is_none()
                || clear.scissor == Some([0, 0, width, height]);
            if !full_rect {
                break;
            }
            let color_clearable = match clear.color {
                Some(_) => clear.color_mask == [true; 4],
                None => true,
            };
            if !color_clearable {
                break;
            }
            if let Some(c) = clear.color {
                init_clear_color = Some(wgpu::Color {
                    r: f64::from(sanitize_unit_f32(c[0], 0.0)),
                    g: f64::from(sanitize_unit_f32(c[1], 0.0)),
                    b: f64::from(sanitize_unit_f32(c[2], 0.0)),
                    a: f64::from(sanitize_unit_f32(c[3], 0.0)),
                });
                color_overwritten_by_load = true;
            }
            if let Some(d) = clear.depth {
                if clear.depth_mask {
                    init_clear_depth = Some(sanitize_unit_f32(d, 1.0));
                    depth_overwritten_by_load = true;
                }
            }
            cmd_start += 1;
        }

        let remaining_cmds = &batch.commands[cmd_start..];
        let extra_clear_quads = remaining_cmds
            .iter()
            .filter(|cmd| matches!(cmd, ClassicGlGpuCommand::Clear(_)))
            .count();
        let total_vertices = batch.vertices.len() + extra_clear_quads * 6;
        let vertex_bytes = (total_vertices as u64 * VERTEX_STRIDE).max(VERTEX_STRIDE);
        let uniform_slots = remaining_cmds.len().max(1);
        let uniform_bytes = (uniform_slots * self.uniform_stride) as u64;

        if vertex_bytes > limits.max_buffer_size || uniform_bytes > limits.max_buffer_size {
            return Err("Classic GL batch exceeds adapter max_buffer_size".to_owned());
        }

        #[cfg(not(target_arch = "wasm32"))]
        let encode_start = std::time::Instant::now();

        let mut st = self
            .state
            .try_borrow_mut()
            .map_err(|_| "Classic GL GPU backend is busy".to_owned())?;
        let scopes = Scopes::push(&self.device);

        // 1. Ensure render targets match framebuffer dimensions.
        let need_targets = st
            .targets
            .as_ref()
            .is_none_or(|t| t.width != width || t.height != height);
        if need_targets {
            st.targets = Some(self.create_render_targets(width, height));
            st.resident_depth = None;
        }

        // 2. Upload any new or updated textures referenced by this batch.
        //    When a texture slot appears once in the batch with matching
        //    dimensions/mip count, update its existing wgpu::Texture in place
        //    so dynamic textures (e.g. cinematics, lightmaps) avoid per-frame
        //    Metal texture/bind-group allocation and deallocation churn.
        let mut texture_uploads = 0u32;
        let mut texture_upload_bytes = 0u64;
        if trim_texture_cache(
            &mut st.slot_textures,
            batch.textures.iter().map(|snap| TextureSlotKey::from_key(snap.key)),
        ) {
            st.tex_bind_groups.clear();
        }
        if trim_texture_cache(
            &mut st.multi_rev_textures,
            batch.textures.iter().map(|snap| snap.key),
        ) {
            st.tex_bind_groups.clear();
        }
        let mut resolved_textures: Vec<(u64, ResolvedTexRef)> =
            Vec::with_capacity(batch.textures.len());
        for (idx, snap) in batch.textures.iter().enumerate() {
            let slot_key = TextureSlotKey::from_key(snap.key);
            let slot_shared_in_batch = batch
                .textures
                .iter()
                .enumerate()
                .any(|(j, other)| j != idx && TextureSlotKey::from_key(other.key) == slot_key);
            if !slot_shared_in_batch {
                let base = &snap.levels[0];
                let mip_count = snap.levels.len().max(1) as u32;
                let mut replaced_view = None;
                let view_id = if let Some(entry) = st.slot_textures.get_mut(&slot_key) {
                    if entry.image_revision == snap.key.image_revision {
                        entry.cached.view_id
                    } else if entry.cached.width == base.width
                        && entry.cached.height == base.height
                        && entry.cached.mip_count == mip_count
                    {
                        let bytes = self.write_texture_mips(&entry.cached.texture, snap);
                        entry.image_revision = snap.key.image_revision;
                        texture_uploads += 1;
                        texture_upload_bytes += bytes;
                        entry.cached.view_id
                    } else {
                        replaced_view = Some(entry.cached.view_id);
                        let view_id = st.alloc_view_id();
                        let (cached, bytes) = self.upload_texture(snap, view_id);
                        st.slot_textures.insert(
                            slot_key,
                            CachedSlotTexture {
                                image_revision: snap.key.image_revision,
                                cached,
                            },
                        );
                        texture_uploads += 1;
                        texture_upload_bytes += bytes;
                        view_id
                    }
                } else {
                    let view_id = st.alloc_view_id();
                    let (cached, bytes) = self.upload_texture(snap, view_id);
                    st.slot_textures.insert(
                        slot_key,
                        CachedSlotTexture {
                            image_revision: snap.key.image_revision,
                            cached,
                        },
                    );
                    texture_uploads += 1;
                    texture_upload_bytes += bytes;
                    view_id
                };
                if let Some(old_view_id) = replaced_view {
                    st.tex_bind_groups
                        .retain(|k, _| k.view0 != Some(old_view_id) && k.view1 != Some(old_view_id));
                }
                resolved_textures.push((view_id, ResolvedTexRef::Slot(slot_key)));
            } else {
                let view_id = if let Some(cached) = st.multi_rev_textures.get(&snap.key) {
                    cached.view_id
                } else {
                    let view_id = st.alloc_view_id();
                    let (cached, bytes) = self.upload_texture(snap, view_id);
                    st.multi_rev_textures.insert(snap.key, cached);
                    texture_uploads += 1;
                    texture_upload_bytes += bytes;
                    view_id
                };
                resolved_textures.push((view_id, ResolvedTexRef::MultiRev(snap.key)));
            }
        }

        // 3. Determine whether GPU render targets already hold live color/depth
        //    or need seeding from CPU memory.
        let (color_slot_idx, color_already_resident) = {
            let targets = st.targets.as_mut().unwrap();
            if !need_targets && batch.fb_id != 0 && batch.color_plane_id != 0 {
                let exact = Some((batch.fb_id, batch.color_plane_id, batch.color_revision));
                if targets.color_slots[0].resident == exact {
                    (0, true)
                } else if targets.color_slots[1].resident == exact {
                    (1, true)
                } else if targets.color_slots[0]
                    .resident
                    .is_some_and(|(f, p, _)| f == batch.fb_id && p == batch.color_plane_id)
                {
                    (0, false)
                } else if targets.color_slots[1]
                    .resident
                    .is_some_and(|(f, p, _)| f == batch.fb_id && p == batch.color_plane_id)
                {
                    (1, false)
                } else {
                    let slot = targets.next_evict_slot;
                    targets.next_evict_slot ^= 1;
                    (slot, false)
                }
            } else {
                (0, false)
            }
        };
        let depth_already_resident = !need_targets
            && batch.fb_id != 0
            && st.resident_depth == Some((batch.fb_id, batch.depth_revision));
        let seed_color =
            batch.needs_color_upload && !color_overwritten_by_load && !color_already_resident;
        let seed_depth =
            batch.needs_depth_upload && !depth_overwritten_by_load && !depth_already_resident;

        // 4. Upload CPU framebuffer color/depth if needed before the pass.
        if seed_color {
            let slot = &mut st.targets.as_mut().unwrap().color_slots[color_slot_idx];
            slot.resident = None;
            let color_tex = &slot.texture;
            self.queue.write_texture(
                color_tex.as_image_copy(),
                color.as_flattened(),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                color_tex.size(),
            );
        }
        if seed_depth {
            let targets = st.targets.as_ref().unwrap();
            let depth_bytes = little_endian_f32_bytes(depth);
            self.queue.write_texture(
                targets.seed_depth_texture.as_image_copy(),
                &depth_bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                targets.seed_depth_texture.size(),
            );
        }

        // 6. Pack vertex buffer (batch vertices + any mid-pass clear quads) and
        //    dynamic uniform buffer (one slot per non-folded command).

        st.vertex_staging.clear();
        st.vertex_staging.reserve(total_vertices * VERTEX_STRIDE as usize);
        for v in &batch.vertices {
            push_vertex(&mut st.vertex_staging, v);
        }

        st.uniform_staging.clear();
        st.uniform_staging.resize(uniform_slots * self.uniform_stride, 0);

        struct EncodedDraw {
            pipeline_key: PipelineKey,
            tex_bg_key: Option<TexBindGroupKey>,
            tex_indices: [Option<usize>; 2],
            uniform_offset: u32,
            viewport: [f32; 6],
            scissor: [u32; 4],
            blend_constant: Option<wgpu::Color>,
            first_vertex: u32,
            vertex_count: u32,
        }

        let mut encoded_draws = Vec::with_capacity(remaining_cmds.len());
        let mut next_clear_vertex = batch.vertices.len() as u32;

        for (slot_idx, cmd) in remaining_cmds.iter().enumerate() {
            let u_offset = slot_idx * self.uniform_stride;
            match cmd {
                ClassicGlGpuCommand::Clear(clear) => {
                    let clear_color = clear
                        .color
                        .unwrap_or([0.0; 4])
                        .map(|c| sanitize_unit_f32(c, 0.0));
                    let clear_z_gl =
                        sanitize_unit_f32(clear.depth.unwrap_or(1.0), 1.0) * 2.0 - 1.0;
                    let quad = [
                        [-1.0f32, -1.0],
                        [1.0, -1.0],
                        [1.0, 1.0],
                        [-1.0, -1.0],
                        [1.0, 1.0],
                        [-1.0, 1.0],
                    ];
                    for [qx, qy] in quad {
                        let v = ClassicGlGpuVertex {
                            clip: [qx, qy, clear_z_gl, 1.0],
                            color: clear_color,
                            tex0: [0.0; 4],
                            tex1: [0.0; 4],
                            specular_fog: [0.0; 4],
                        };
                        push_vertex(&mut st.vertex_staging, &v);
                    }
                    pack_clear_uniform(&mut st.uniform_staging[u_offset..u_offset + DRAW_UNIFORM_BYTES]);
                    let color_mask = if clear.color.is_some() {
                        clear.color_mask
                    } else {
                        [false; 4]
                    };
                    let depth_write = clear.depth.is_some() && clear.depth_mask;
                    let pipeline_key = PipelineKey {
                        color_mask,
                        depth_write,
                        depth_compare: ALWAYS,
                        cull_mode: 0,
                        front_face_cw: true,
                        blend_enabled: false,
                        blend_src: ONE,
                        blend_dst: ZERO,
                        polygon_offset_enabled: false,
                        polygon_offset_factor_bits: 0,
                        polygon_offset_units_bits: 0,
                    };
                    let scissor = clear.scissor.unwrap_or([0, 0, width, height]);
                    encoded_draws.push(EncodedDraw {
                        pipeline_key,
                        tex_bg_key: None,
                        tex_indices: [None, None],
                        uniform_offset: u_offset as u32,
                        viewport: [0.0, 0.0, width as f32, height as f32, 0.0, 1.0],
                        scissor,
                        blend_constant: None,
                        first_vertex: next_clear_vertex,
                        vertex_count: 6,
                    });
                    next_clear_vertex += 6;
                }
                ClassicGlGpuCommand::Draw {
                    state,
                    first_vertex,
                    vertex_count,
                } => {
                    pack_draw_uniform(
                        state,
                        &mut st.uniform_staging[u_offset..u_offset + DRAW_UNIFORM_BYTES],
                    );
                    let pipeline_key = pipeline_key_for_draw(state);
                    let tex_bg_key = tex_bind_group_key(&resolved_textures, state);
                    let tex_indices = [
                        state.units[0].map(|u| u.texture_index),
                        state.units[1].map(|u| u.texture_index),
                    ];
                    let blend_constant = blend_constant_for_draw(state);
                    let scissor = state.scissor.unwrap_or([0, 0, width, height]);
                    let [vx, vy, vw, vh] = state.viewport;
                    encoded_draws.push(EncodedDraw {
                        pipeline_key,
                        tex_bg_key: Some(tex_bg_key),
                        tex_indices,
                        uniform_offset: u_offset as u32,
                        viewport: [
                            vx as f32,
                            vy as f32,
                            vw as f32,
                            vh as f32,
                            state.depth_range[0],
                            state.depth_range[1],
                        ],
                        scissor,
                        blend_constant,
                        first_vertex: *first_vertex,
                        vertex_count: *vertex_count,
                    });
                }
            }
        }

        // Ensure pipelines, samplers, and texture bind groups exist in cache.
        if st.pipelines.len() > MAX_CACHED_PIPELINES {
            st.pipelines.clear();
        }
        if st.samplers.len() > MAX_CACHED_SAMPLERS {
            st.samplers.clear();
            st.tex_bind_groups.clear();
        }
        if st.tex_bind_groups.len() > MAX_CACHED_BIND_GROUPS {
            st.tex_bind_groups.clear();
        }
        for draw in &encoded_draws {
            if !st.pipelines.contains_key(&draw.pipeline_key) {
                let pipeline = self.create_draw_pipeline(draw.pipeline_key);
                st.pipelines.insert(draw.pipeline_key, pipeline);
            }
            if let Some(bg_key) = draw.tex_bg_key {
                if let Some(s) = bg_key.samp0 {
                    st.samplers
                        .entry(s)
                        .or_insert_with(|| self.create_sampler(s));
                }
                if let Some(s) = bg_key.samp1 {
                    st.samplers
                        .entry(s)
                        .or_insert_with(|| self.create_sampler(s));
                }
                if !st.tex_bind_groups.contains_key(&bg_key) {
                    let v0 = draw.tex_indices[0]
                        .and_then(|idx| st.texture_view(&resolved_textures[idx].1))
                        .unwrap_or(&self.dummy_view);
                    let s0 = bg_key
                        .samp0
                        .and_then(|k| st.samplers.get(&k))
                        .unwrap_or(&self.dummy_sampler);
                    let v1 = draw.tex_indices[1]
                        .and_then(|idx| st.texture_view(&resolved_textures[idx].1))
                        .unwrap_or(&self.dummy_view);
                    let s1 = bg_key
                        .samp1
                        .and_then(|k| st.samplers.get(&k))
                        .unwrap_or(&self.dummy_sampler);
                    let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("Classic GL texture units"),
                        layout: &self.tex_bgl,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::TextureView(v0),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::Sampler(s0),
                            },
                            wgpu::BindGroupEntry {
                                binding: 2,
                                resource: wgpu::BindingResource::TextureView(v1),
                            },
                            wgpu::BindGroupEntry {
                                binding: 3,
                                resource: wgpu::BindingResource::Sampler(s1),
                            },
                        ],
                    });
                    st.tex_bind_groups.insert(bg_key, bg);
                }
            }
        }
        // Ensure a dummy texture bind group exists for clear quads.
        let empty_bg_key = TexBindGroupKey {
            view0: None,
            samp0: None,
            view1: None,
            samp1: None,
        };
        if !st.tex_bind_groups.contains_key(&empty_bg_key) {
            let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Classic GL empty texture units"),
                layout: &self.tex_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&self.dummy_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.dummy_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&self.dummy_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.dummy_sampler),
                    },
                ],
            });
            st.tex_bind_groups.insert(empty_bg_key, bg);
        }

        // Grow GPU vertex, uniform, and readback buffers as needed.
        if st
            .vertex_buffer
            .as_ref()
            .is_none_or(|(_, cap)| *cap < vertex_bytes)
        {
            let cap = vertex_bytes.next_power_of_two().min(limits.max_buffer_size);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Classic GL vertices"),
                size: cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            st.vertex_buffer = Some((buf, cap));
        }
        if !st.vertex_staging.is_empty() {
            let vbuf = &st.vertex_buffer.as_ref().unwrap().0;
            self.queue.write_buffer(vbuf, 0, &st.vertex_staging);
        }

        if st
            .uniform_buffer
            .as_ref()
            .is_none_or(|(_, cap, _)| *cap < uniform_bytes)
        {
            let cap = uniform_bytes.next_power_of_two().min(limits.max_buffer_size);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Classic GL uniforms"),
                size: cap,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Classic GL uniform bind group"),
                layout: &self.uniform_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &buf,
                        offset: 0,
                        size: wgpu::BufferSize::new(DRAW_UNIFORM_BYTES as u64),
                    }),
                }],
            });
            st.uniform_buffer = Some((buf, cap, bg));
        }
        {
            let ubuf = &st.uniform_buffer.as_ref().unwrap().0;
            self.queue.write_buffer(ubuf, 0, &st.uniform_staging);
        }

        let unpadded_row = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_row = unpadded_row.div_ceil(align) * align;
        let plane_bytes = u64::from(padded_row) * u64::from(height);
        let readback_color = batch.writes_color;
        let readback_depth = batch.writes_depth && !batch.skip_depth_readback;
        let readback_bytes = (if readback_color { plane_bytes } else { 0 })
            + (if readback_depth { plane_bytes } else { 0 });

        if readback_bytes > 0
            && st
                .readback_buffer
                .as_ref()
                .is_none_or(|(_, cap)| *cap < readback_bytes)
        {
            let cap = readback_bytes;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Classic GL readback"),
                size: cap,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            st.readback_buffer = Some((buf, cap));
        }

        // 6. Encode depth-seed pass (if needed), main render pass, and copies.
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Classic GL batch"),
        });

        let targets = st.targets.as_ref().unwrap();
        let color_slot = &targets.color_slots[color_slot_idx];
        if seed_depth {
            let mut seed_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Classic GL seed depth"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            seed_pass.set_pipeline(&self.seed_depth_pipeline);
            seed_pass.set_bind_group(0, &targets.seed_depth_bind_group, &[]);
            seed_pass.draw(0..3, 0..1);
        }

        {
            let color_load = match init_clear_color {
                Some(c) => wgpu::LoadOp::Clear(c),
                None => wgpu::LoadOp::Load,
            };
            let depth_load = match init_clear_depth {
                Some(d) => wgpu::LoadOp::Clear(d),
                None => wgpu::LoadOp::Load,
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Classic GL render"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_slot.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: color_load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: depth_load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            if !encoded_draws.is_empty() {
                let vbuf = &st.vertex_buffer.as_ref().unwrap().0;
                let u_bg = &st.uniform_buffer.as_ref().unwrap().2;
                pass.set_vertex_buffer(0, vbuf.slice(..));
                let mut current_pipeline: Option<PipelineKey> = None;
                let mut current_tex_bg: Option<TexBindGroupKey> = None;

                for draw in &encoded_draws {
                    if current_pipeline != Some(draw.pipeline_key) {
                        let pipeline = &st.pipelines[&draw.pipeline_key];
                        pass.set_pipeline(pipeline);
                        current_pipeline = Some(draw.pipeline_key);
                    }
                    let bg_key = draw.tex_bg_key.unwrap_or(empty_bg_key);
                    if current_tex_bg != Some(bg_key) {
                        let bg = &st.tex_bind_groups[&bg_key];
                        pass.set_bind_group(1, bg, &[]);
                        current_tex_bg = Some(bg_key);
                    }
                    pass.set_bind_group(0, u_bg, &[draw.uniform_offset]);
                    pass.set_viewport(
                        draw.viewport[0],
                        draw.viewport[1],
                        draw.viewport[2],
                        draw.viewport[3],
                        draw.viewport[4],
                        draw.viewport[5],
                    );
                    pass.set_scissor_rect(
                        draw.scissor[0],
                        draw.scissor[1],
                        draw.scissor[2],
                        draw.scissor[3],
                    );
                    if let Some(c) = draw.blend_constant {
                        pass.set_blend_constant(c);
                    }
                    pass.draw(draw.first_vertex..draw.first_vertex + draw.vertex_count, 0..1);
                }
            }
        }

        let depth_readback_offset = if readback_color { plane_bytes } else { 0 };
        if readback_bytes > 0 {
            let rbuf = &st.readback_buffer.as_ref().unwrap().0;
            if readback_color {
                encoder.copy_texture_to_buffer(
                    color_slot.texture.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: rbuf,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(padded_row),
                            rows_per_image: Some(height),
                        },
                    },
                    color_slot.texture.size(),
                );
            }
            if readback_depth {
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo {
                        texture: &targets.depth_texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::DepthOnly,
                    },
                    wgpu::TexelCopyBufferInfo {
                        buffer: rbuf,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: depth_readback_offset,
                            bytes_per_row: Some(padded_row),
                            rows_per_image: Some(height),
                        },
                    },
                    targets.depth_texture.size(),
                );
            }
        }

        if seed_color || color_overwritten_by_load || batch.writes_color {
            st.targets.as_mut().unwrap().color_slots[color_slot_idx].resident = None;
        }
        if seed_depth || depth_overwritten_by_load || batch.writes_depth {
            st.resident_depth = None;
        }
        self.queue.submit([encoder.finish()]);

        #[cfg(not(target_arch = "wasm32"))]
        let encode_submit_ns = encode_start.elapsed().as_nanos() as u64;
        #[cfg(target_arch = "wasm32")]
        let encode_submit_ns = 0u64;

        #[cfg(not(target_arch = "wasm32"))]
        let readback_start = std::time::Instant::now();

        let scope_err = scopes.pop(self.health.as_ref()).await;
        if let Some(error) = scope_err {
            st.resident_depth = None;
            return Err(error);
        }
        if let Err(error) = self.health.check() {
            st.resident_depth = None;
            return Err(error);
        }

        if readback_bytes > 0 {
            let rbuf = &st.readback_buffer.as_ref().unwrap().0;
            let row_stride = padded_row as usize;
            let w_usize = width as usize;
            let h_usize = height as usize;
            let depth_off = depth_readback_offset as usize;
            if let Err(error) = read_mapped(
                self.health.as_ref(),
                &self.device,
                rbuf,
                readback_bytes,
                |mapped| {
                    if readback_color {
                        if row_stride == w_usize * 4 {
                            color
                                .as_flattened_mut()
                                .copy_from_slice(&mapped[..h_usize * row_stride]);
                        } else {
                            for row in 0..h_usize {
                                let src =
                                    &mapped[row * row_stride..row * row_stride + w_usize * 4];
                                let dst = &mut color[row * w_usize..(row + 1) * w_usize];
                                dst.as_flattened_mut().copy_from_slice(src);
                            }
                        }
                    }
                    if readback_depth {
                        for row in 0..h_usize {
                            let base = depth_off + row * row_stride;
                            let src = &mapped[base..base + w_usize * 4];
                            let dst = &mut depth[row * w_usize..(row + 1) * w_usize];
                            copy_le_f32_row(dst, src);
                        }
                    }
                },
            )
            .await
            {
                st.resident_depth = None;
                return Err(error);
            }
        }

        {
            let targets = st.targets.as_mut().unwrap();
            if batch.fb_id != 0
                && batch.color_plane_id != 0
                && (batch.writes_color
                    || color_overwritten_by_load
                    || seed_color
                    || color_already_resident)
            {
                targets.color_slots[color_slot_idx].resident = Some((
                    batch.fb_id,
                    batch.color_plane_id,
                    batch.next_color_revision,
                ));
                targets.next_evict_slot = color_slot_idx ^ 1;
            } else if color_overwritten_by_load || seed_color || batch.writes_color {
                targets.color_slots[color_slot_idx].resident = None;
            }
        }

        if batch.fb_id != 0
            && (batch.writes_depth
                || depth_overwritten_by_load
                || seed_depth
                || depth_already_resident)
        {
            st.resident_depth = Some((batch.fb_id, batch.next_depth_revision));
        } else if depth_overwritten_by_load || seed_depth || batch.writes_depth {
            st.resident_depth = None;
        }

        #[cfg(not(target_arch = "wasm32"))]
        let readback_ns = readback_start.elapsed().as_nanos() as u64;
        #[cfg(target_arch = "wasm32")]
        let readback_ns = 0u64;

        Ok(ClassicGlGpuFlushStats {
            encode_submit_ns,
            readback_ns,
            texture_uploads,
            texture_upload_bytes,
            seeded_color: seed_color,
            seeded_depth: seed_depth,
            readback_depth,
        })
    }

    pub fn max_texture_dimension_2d(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    /// Return the currently resident `(fb_id, depth_revision, width, height)`
    /// depth texture key, if any and while the device is healthy.
    pub fn resident_depth(&self) -> Option<(u64, u64, u32, u32)> {
        if self.health.check().is_err() {
            return None;
        }
        let st = self.state.try_borrow().ok()?;
        let (fb_id, depth_revision) = st.resident_depth?;
        let targets = st.targets.as_ref()?;
        Some((fb_id, depth_revision, targets.width, targets.height))
    }

    pub fn has_resident_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
    ) -> bool {
        if fb_id == 0 || self.health.check().is_err() {
            return false;
        }
        let Ok(st) = self.state.try_borrow() else {
            return false;
        };
        st.resident_depth == Some((fb_id, depth_revision))
            && st
                .targets
                .as_ref()
                .is_some_and(|t| t.width == width && t.height == height)
    }

    pub async fn readback_depth(
        &self,
        fb_id: u64,
        depth_revision: u64,
        width: u32,
        height: u32,
        depth: &mut [f32],
    ) -> Result<bool, String> {
        self.health.check()?;
        let pixel_count = width as usize * height as usize;
        if width == 0 || height == 0 || depth.len() != pixel_count {
            return Err("Classic GL depth readback dimensions mismatch framebuffer".to_owned());
        }
        let mut st = self
            .state
            .try_borrow_mut()
            .map_err(|_| "Classic GL GPU backend is busy".to_owned())?;
        if fb_id == 0 || st.resident_depth != Some((fb_id, depth_revision)) {
            return Ok(false);
        }
        let Some(targets) = st.targets.as_ref() else {
            return Ok(false);
        };
        if targets.width != width || targets.height != height {
            return Ok(false);
        }

        let unpadded_row = width * 4;
        let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_row = unpadded_row.div_ceil(align) * align;
        let plane_bytes = u64::from(padded_row) * u64::from(height);
        if st
            .readback_buffer
            .as_ref()
            .is_none_or(|(_, cap)| *cap < plane_bytes)
        {
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Classic GL readback"),
                size: plane_bytes,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            st.readback_buffer = Some((buf, plane_bytes));
        }

        let scopes = Scopes::push(&self.device);
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Classic GL depth readback"),
        });
        let targets = st.targets.as_ref().unwrap();
        let rbuf = &st.readback_buffer.as_ref().unwrap().0;
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &targets.depth_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::DepthOnly,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: rbuf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            targets.depth_texture.size(),
        );
        self.queue.submit([encoder.finish()]);

        let scope_err = scopes.pop(self.health.as_ref()).await;
        if let Some(error) = scope_err {
            st.resident_depth = None;
            return Err(error);
        }
        if let Err(error) = self.health.check() {
            st.resident_depth = None;
            return Err(error);
        }

        let row_stride = padded_row as usize;
        let w_usize = width as usize;
        let h_usize = height as usize;
        if let Err(error) = read_mapped(
            self.health.as_ref(),
            &self.device,
            rbuf,
            plane_bytes,
            |mapped| {
                for row in 0..h_usize {
                    let base = row * row_stride;
                    let src = &mapped[base..base + w_usize * 4];
                    let dst = &mut depth[row * w_usize..(row + 1) * w_usize];
                    copy_le_f32_row(dst, src);
                }
            },
        )
        .await
        {
            st.resident_depth = None;
            return Err(error);
        }
        Ok(true)
    }

    fn create_render_targets(&self, width: u32, height: u32) -> RenderTargets {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let make_color_slot = |label| {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            ColorTargetSlot {
                texture,
                view,
                resident: None,
            }
        };
        let color_slots = [
            make_color_slot("Classic GL color target 0"),
            make_color_slot("Classic GL color target 1"),
        ];

        let depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Classic GL depth target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth_view = depth_texture.create_view(&Default::default());

        let seed_depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Classic GL depth seed upload"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let seed_depth_view = seed_depth_texture.create_view(&Default::default());
        let seed_depth_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Classic GL depth seed bind group"),
            layout: &self.seed_depth_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&seed_depth_view),
            }],
        });

        RenderTargets {
            width,
            height,
            color_slots,
            next_evict_slot: 0,
            depth_texture,
            depth_view,
            seed_depth_texture,
            seed_depth_bind_group,
        }
    }

    fn write_texture_mips(&self, texture: &wgpu::Texture, snap: &ClassicGlGpuTextureSnapshot) -> u64 {
        let mut total_bytes = 0u64;
        for (level_idx, img) in snap.levels.iter().enumerate() {
            let bytes = img.texels.as_flattened();
            total_bytes += bytes.len() as u64;
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: level_idx as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(img.width * 4),
                    rows_per_image: Some(img.height),
                },
                wgpu::Extent3d {
                    width: img.width,
                    height: img.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        total_bytes
    }

    fn upload_texture(
        &self,
        snap: &ClassicGlGpuTextureSnapshot,
        view_id: u64,
    ) -> (CachedTexture, u64) {
        let base = &snap.levels[0];
        let mip_count = snap.levels.len().max(1) as u32;
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Classic GL texture"),
            size: wgpu::Extent3d {
                width: base.width,
                height: base.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: mip_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let total_bytes = self.write_texture_mips(&texture, snap);
        let view = texture.create_view(&Default::default());
        (
            CachedTexture {
                texture,
                view,
                width: base.width,
                height: base.height,
                mip_count,
                view_id,
            },
            total_bytes,
        )
    }

    fn create_sampler(&self, state: ClassicGlGpuSamplerState) -> wgpu::Sampler {
        let address = |wrap: u32| {
            if wrap == REPEAT {
                wgpu::AddressMode::Repeat
            } else {
                wgpu::AddressMode::ClampToEdge
            }
        };
        let min_filter = match state.min_filter {
            LINEAR | LINEAR_MIPMAP_NEAREST | LINEAR_MIPMAP_LINEAR => wgpu::FilterMode::Linear,
            _ => wgpu::FilterMode::Nearest,
        };
        let mipmap_filter = match state.min_filter {
            NEAREST_MIPMAP_LINEAR | LINEAR_MIPMAP_LINEAR => wgpu::MipmapFilterMode::Linear,
            _ => wgpu::MipmapFilterMode::Nearest,
        };
        let mag_filter = if state.mag_filter == LINEAR {
            wgpu::FilterMode::Linear
        } else {
            wgpu::FilterMode::Nearest
        };
        let raw_min = f32::from_bits(state.min_lod_bits);
        let raw_max = f32::from_bits(state.max_lod_bits);
        let lod_min = if raw_min.is_nan() {
            0.0
        } else {
            raw_min.clamp(0.0, 32.0)
        };
        let lod_max = if raw_max.is_nan() {
            32.0
        } else {
            raw_max.clamp(lod_min, 32.0)
        };
        self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Classic GL sampler"),
            address_mode_u: address(state.wrap_s),
            address_mode_v: address(state.wrap_t),
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter,
            min_filter,
            mipmap_filter,
            lod_min_clamp: lod_min,
            lod_max_clamp: lod_max,
            ..Default::default()
        })
    }

    fn create_draw_pipeline(&self, key: PipelineKey) -> wgpu::RenderPipeline {
        let mut write_mask = wgpu::ColorWrites::empty();
        if key.color_mask[0] {
            write_mask |= wgpu::ColorWrites::RED;
        }
        if key.color_mask[1] {
            write_mask |= wgpu::ColorWrites::GREEN;
        }
        if key.color_mask[2] {
            write_mask |= wgpu::ColorWrites::BLUE;
        }
        if key.color_mask[3] {
            write_mask |= wgpu::ColorWrites::ALPHA;
        }
        let blend = key.blend_enabled.then(|| {
            let component = wgpu::BlendComponent {
                src_factor: map_blend_factor(key.blend_src),
                dst_factor: map_blend_factor(key.blend_dst),
                operation: wgpu::BlendOperation::Add,
            };
            wgpu::BlendState {
                color: component,
                alpha: component,
            }
        });
        let cull_mode = match key.cull_mode {
            1 => Some(wgpu::Face::Front),
            2 => Some(wgpu::Face::Back),
            _ => None,
        };
        let front_face = if key.front_face_cw {
            wgpu::FrontFace::Cw
        } else {
            wgpu::FrontFace::Ccw
        };
        let bias = if key.polygon_offset_enabled {
            wgpu::DepthBiasState {
                constant: f32::from_bits(key.polygon_offset_units_bits).round() as i32,
                slope_scale: f32::from_bits(key.polygon_offset_factor_bits),
                clamp: 0.0,
            }
        } else {
            wgpu::DepthBiasState::default()
        };

        const ATTRS: [wgpu::VertexAttribute; 5] = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 16,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 32,
                shader_location: 2,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 48,
                shader_location: 3,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x4,
                offset: 64,
                shader_location: 4,
            },
        ];

        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Classic GL draw pipeline"),
                layout: Some(&self.pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &self.shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: VERTEX_STRIDE,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &ATTRS,
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face,
                    cull_mode,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(key.depth_write),
                    depth_compare: Some(map_compare(key.depth_compare)),
                    stencil: wgpu::StencilState::default(),
                    bias,
                }),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &self.shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        blend,
                        write_mask,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
    }
}

fn pipeline_key_for_draw(state: &ClassicGlGpuDrawState) -> PipelineKey {
    let cull_mode = if !state.cull_face {
        0
    } else if state.cull_face_mode == FRONT {
        1
    } else {
        2
    };
    // Because vs_main negates clip Y, OpenGL CCW maps to wgpu CW and vice versa.
    let front_face_cw = state.front_face == CCW;
    let (depth_compare, depth_write) = if state.depth_test {
        (state.depth_func, state.depth_mask)
    } else {
        (ALWAYS, false)
    };
    let (po_en, po_f, po_u) = if state.polygon_offset_fill {
        (
            true,
            state.polygon_offset[0].to_bits(),
            state.polygon_offset[1].to_bits(),
        )
    } else {
        (false, 0, 0)
    };
    PipelineKey {
        color_mask: state.color_mask,
        depth_write,
        depth_compare,
        cull_mode,
        front_face_cw,
        blend_enabled: state.blend,
        blend_src: if state.blend { state.blend_src } else { ONE },
        blend_dst: if state.blend { state.blend_dst } else { ZERO },
        polygon_offset_enabled: po_en,
        polygon_offset_factor_bits: po_f,
        polygon_offset_units_bits: po_u,
    }
}

fn tex_bind_group_key(
    resolved_textures: &[(u64, ResolvedTexRef)],
    state: &ClassicGlGpuDrawState,
) -> TexBindGroupKey {
    let pair = |u: Option<ClassicGlGpuUnitState>| {
        u.map(|u| (resolved_textures[u.texture_index].0, u.sampler))
    };
    let p0 = pair(state.units[0]);
    let p1 = pair(state.units[1]);
    TexBindGroupKey {
        view0: p0.map(|p| p.0),
        samp0: p0.map(|p| p.1),
        view1: p1.map(|p| p.0),
        samp1: p1.map(|p| p.1),
    }
}

#[inline]
fn sanitize_unit_f32(value: f32, default: f32) -> f32 {
    if value.is_nan() {
        default
    } else {
        value.clamp(0.0, 1.0)
    }
}

fn blend_constant_for_draw(state: &ClassicGlGpuDrawState) -> Option<wgpu::Color> {
    if !state.blend {
        return None;
    }
    let uses_const_alpha = matches!(
        state.blend_src,
        CONSTANT_ALPHA | ONE_MINUS_CONSTANT_ALPHA
    ) || matches!(
        state.blend_dst,
        CONSTANT_ALPHA | ONE_MINUS_CONSTANT_ALPHA
    );
    let uses_const_color = matches!(
        state.blend_src,
        CONSTANT_COLOR | ONE_MINUS_CONSTANT_COLOR
    ) || matches!(
        state.blend_dst,
        CONSTANT_COLOR | ONE_MINUS_CONSTANT_COLOR
    );
    if uses_const_alpha {
        let a = f64::from(sanitize_unit_f32(state.blend_color[3], 0.0));
        Some(wgpu::Color {
            r: a,
            g: a,
            b: a,
            a,
        })
    } else if uses_const_color {
        let c = state.blend_color.map(|v| sanitize_unit_f32(v, 0.0));
        Some(wgpu::Color {
            r: f64::from(c[0]),
            g: f64::from(c[1]),
            b: f64::from(c[2]),
            a: f64::from(c[3]),
        })
    } else {
        None
    }
}

fn map_compare(func: u32) -> wgpu::CompareFunction {
    match func {
        NEVER => wgpu::CompareFunction::Never,
        LESS => wgpu::CompareFunction::Less,
        EQUAL => wgpu::CompareFunction::Equal,
        LEQUAL => wgpu::CompareFunction::LessEqual,
        GREATER => wgpu::CompareFunction::Greater,
        NOTEQUAL => wgpu::CompareFunction::NotEqual,
        GEQUAL => wgpu::CompareFunction::GreaterEqual,
        _ => wgpu::CompareFunction::Always,
    }
}

fn map_blend_factor(factor: u32) -> wgpu::BlendFactor {
    match factor {
        ZERO => wgpu::BlendFactor::Zero,
        ONE => wgpu::BlendFactor::One,
        SRC_COLOR => wgpu::BlendFactor::Src,
        ONE_MINUS_SRC_COLOR => wgpu::BlendFactor::OneMinusSrc,
        DST_COLOR => wgpu::BlendFactor::Dst,
        ONE_MINUS_DST_COLOR => wgpu::BlendFactor::OneMinusDst,
        SRC_ALPHA => wgpu::BlendFactor::SrcAlpha,
        ONE_MINUS_SRC_ALPHA => wgpu::BlendFactor::OneMinusSrcAlpha,
        DST_ALPHA => wgpu::BlendFactor::DstAlpha,
        ONE_MINUS_DST_ALPHA => wgpu::BlendFactor::OneMinusDstAlpha,
        SRC_ALPHA_SATURATE => wgpu::BlendFactor::SrcAlphaSaturated,
        CONSTANT_COLOR | CONSTANT_ALPHA => wgpu::BlendFactor::Constant,
        ONE_MINUS_CONSTANT_COLOR | ONE_MINUS_CONSTANT_ALPHA => {
            wgpu::BlendFactor::OneMinusConstant
        }
        _ => wgpu::BlendFactor::One,
    }
}

#[inline]
fn push_vertex(out: &mut Vec<u8>, v: &ClassicGlGpuVertex) {
    for arr in [&v.clip, &v.color, &v.tex0, &v.tex1, &v.specular_fog] {
        for &f in arr {
            out.extend_from_slice(&f.to_le_bytes());
        }
    }
}

#[inline]
fn write_u32(dst: &mut [u8], offset: usize, value: u32) {
    dst[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

#[inline]
fn write_f32(dst: &mut [u8], offset: usize, value: f32) {
    dst[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn pack_clear_uniform(dst: &mut [u8]) {
    dst.fill(0);
    // flags.w = 1 (clear mode)
    write_u32(dst, 12, 1);
}

fn encode_base_format(base: BaseFormat) -> u32 {
    match base {
        BaseFormat::Alpha => 0,
        BaseFormat::Luminance => 1,
        BaseFormat::LuminanceAlpha => 2,
        BaseFormat::Intensity => 3,
        BaseFormat::Rgb => 4,
        BaseFormat::Rgba => 5,
    }
}

fn encode_env_mode(mode: u32) -> u32 {
    match mode {
        REPLACE => 1,
        DECAL => 2,
        BLEND => 3,
        ADD => 4,
        COMBINE => 5,
        _ => 0,
    }
}

fn encode_combine_fn(func: u32) -> u32 {
    match func {
        REPLACE => 1,
        ADD => 2,
        ADD_SIGNED => 3,
        INTERPOLATE => 4,
        SUBTRACT => 5,
        _ => 0,
    }
}

fn encode_combine_source(src: u32) -> u32 {
    match src {
        TEXTURE => 1,
        CONSTANT => 2,
        PRIMARY_COLOR => 3,
        _ => 0,
    }
}

fn encode_combine_operand(op: u32) -> u32 {
    match op {
        ONE_MINUS_SRC_COLOR => 1,
        SRC_ALPHA => 2,
        ONE_MINUS_SRC_ALPHA => 3,
        _ => 0,
    }
}

fn pack_unit_uniform(unit: Option<ClassicGlGpuUnitState>, dst: &mut [u8]) {
    let Some(u) = unit else {
        dst[..64].fill(0);
        return;
    };
    let env = &u.env;
    write_u32(dst, 0, 1);
    write_u32(dst, 4, encode_base_format(u.base_format));
    write_u32(dst, 8, encode_env_mode(env.mode));
    write_u32(dst, 12, encode_combine_fn(env.combine_rgb));

    let src_rgb = encode_combine_source(env.source_rgb[0])
        | (encode_combine_source(env.source_rgb[1]) << 4)
        | (encode_combine_source(env.source_rgb[2]) << 8);
    let src_a = encode_combine_source(env.source_alpha[0])
        | (encode_combine_source(env.source_alpha[1]) << 4)
        | (encode_combine_source(env.source_alpha[2]) << 8);
    let ops = encode_combine_operand(env.operand_rgb[0])
        | (encode_combine_operand(env.operand_rgb[1]) << 4)
        | (encode_combine_operand(env.operand_rgb[2]) << 8)
        | (encode_combine_operand(env.operand_alpha[0]) << 12)
        | (encode_combine_operand(env.operand_alpha[1]) << 16)
        | (encode_combine_operand(env.operand_alpha[2]) << 20);
    write_u32(dst, 16, encode_combine_fn(env.combine_alpha));
    write_u32(dst, 20, src_rgb);
    write_u32(dst, 24, src_a);
    write_u32(dst, 28, ops);

    write_f32(dst, 32, env.rgb_scale);
    write_f32(dst, 36, env.alpha_scale);
    write_f32(dst, 40, 0.0);
    write_f32(dst, 44, 0.0);

    for (i, &c) in env.color.iter().enumerate() {
        write_f32(dst, 48 + i * 4, c);
    }
}

fn pack_draw_uniform(state: &ClassicGlGpuDrawState, dst: &mut [u8]) {
    let alpha_func_idx = state.alpha_func.wrapping_sub(NEVER).min(7);
    let fog_mode_idx = match state.fog_mode {
        EXP2 => 1u32,
        LINEAR => 2u32,
        _ => 0u32,
    };
    let flags_z = u32::from(state.fog)
        | (fog_mode_idx << 1)
        | (u32::from(state.separate_specular) << 4);

    write_u32(dst, 0, u32::from(state.alpha_test));
    write_u32(dst, 4, alpha_func_idx);
    write_u32(dst, 8, flags_z);
    write_u32(dst, 12, 0);

    write_f32(dst, 16, state.alpha_ref);
    write_f32(dst, 20, state.fog_density);
    write_f32(dst, 24, state.fog_start);
    write_f32(dst, 28, state.fog_end);

    for (i, &c) in state.fog_color.iter().enumerate() {
        write_f32(dst, 32 + i * 4, c);
    }

    pack_unit_uniform(state.units[0], &mut dst[48..112]);
    pack_unit_uniform(state.units[1], &mut dst[112..176]);
}

fn little_endian_f32_bytes(values: &[f32]) -> std::borrow::Cow<'_, [u8]> {
    #[cfg(target_endian = "little")]
    {
        // SAFETY: f32 has no padding and every byte is initialized; u8 accepts
        // any alignment and bit pattern. The slice borrows `values`.
        let bytes = unsafe {
            std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
        };
        std::borrow::Cow::Borrowed(bytes)
    }
    #[cfg(target_endian = "big")]
    {
        std::borrow::Cow::Owned(values.iter().flat_map(|v| v.to_le_bytes()).collect())
    }
}

fn copy_le_f32_row(dst: &mut [f32], src: &[u8]) {
    debug_assert_eq!(src.len(), dst.len() * 4);
    #[cfg(target_endian = "little")]
    {
        // SAFETY: dst is exclusively borrowed, f32 has no padding, and any bit
        // pattern is valid for f32 (from GPU Depth32Float readback).
        let dst_bytes = unsafe {
            std::slice::from_raw_parts_mut(
                dst.as_mut_ptr().cast::<u8>(),
                std::mem::size_of_val(dst),
            )
        };
        dst_bytes.copy_from_slice(src);
    }
    #[cfg(target_endian = "big")]
    {
        for (d, chunk) in dst.iter_mut().zip(src.chunks_exact(4)) {
            *d = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
    }
}

#[test]
fn full_texture_cache_keeps_active_revisions_and_evicts_stale_views() {
    let key = |image_revision| ClassicGlGpuTextureKey {
        texture_id: 7,
        image_revision,
        base_level: 0,
        max_level: 0,
        mipmapped: false,
    };
    let mut cache: HashMap<_, _> = (0..MAX_CACHED_TEXTURES as u64)
        .map(|revision| (key(revision), revision))
        .collect();
    let active = key(MAX_CACHED_TEXTURES as u64 - 1);
    let new = key(MAX_CACHED_TEXTURES as u64);
    assert!(trim_texture_cache(&mut cache, [active, new].into_iter()));
    assert_eq!(cache.len(), 1);
    assert_eq!(cache[&active], active.image_revision);
    assert!(!trim_texture_cache(&mut cache, [active].into_iter()));
}
