// Fixed-function Classic OpenGL 1.2 render pipeline for wgpu.
//
// Clip Y is negated in the vertex shader (and pipeline front_face is flipped
// correspondingly) so wgpu texture row 0 matches ClassicGlFramebuffer's
// bottom-up OpenGL row 0 directly with zero vertical flipping during upload,
// readback, viewport, or scissor setup.

struct VertexIn {
    @location(0) clip_pos: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) tex0: vec4<f32>,
    @location(3) tex1: vec4<f32>,
    @location(4) specular_fog: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) tex0: vec4<f32>,
    @location(2) tex1: vec4<f32>,
    @location(3) specular_fog: vec4<f32>,
}

struct UnitUniform {
    // x: enabled (0/1), y: base_format (0..5), z: env_mode (0..5), w: combine_rgb (0..5)
    flags: vec4<u32>,
    // x: combine_alpha (0..5),
    // y: src_rgb[0] | (src_rgb[1] << 4) | (src_rgb[2] << 8),
    // z: src_a[0] | (src_a[1] << 4) | (src_a[2] << 8),
    // w: op_rgb[0..2] (bits 0..11) | op_a[0..2] (bits 12..23)
    combine: vec4<u32>,
    // x: rgb_scale, y: alpha_scale
    scales: vec4<f32>,
    env_color: vec4<f32>,
}

struct DrawUniform {
    // x: alpha_test_enabled (0/1),
    // y: alpha_func (0=NEVER..7=ALWAYS),
    // z: bit0=fog_enabled, bits1..2=fog_mode (0=EXP,1=EXP2,2=LINEAR), bit4=separate_specular,
    // w: clear_mode (0=draw, 1=clear quad)
    flags: vec4<u32>,
    // x: alpha_ref, y: fog_density, z: fog_start, w: fog_end
    params: vec4<f32>,
    fog_color: vec4<f32>,
    unit0: UnitUniform,
    unit1: UnitUniform,
}

@group(0) @binding(0)
var<uniform> draw_u: DrawUniform;

@group(1) @binding(0)
var tex0: texture_2d<f32>;
@group(1) @binding(1)
var samp0: sampler;
@group(1) @binding(2)
var tex1: texture_2d<f32>;
@group(1) @binding(3)
var samp1: sampler;

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(
        in.clip_pos.x,
        -in.clip_pos.y,
        0.5 * (in.clip_pos.z + in.clip_pos.w),
        in.clip_pos.w,
    );
    out.color = in.color;
    out.tex0 = in.tex0;
    out.tex1 = in.tex1;
    out.specular_fog = in.specular_fog;
    return out;
}

fn combine_source(
    selector: u32,
    previous: vec4<f32>,
    texel: vec4<f32>,
    constant: vec4<f32>,
    primary: vec4<f32>,
) -> vec4<f32> {
    switch selector {
        case 1u: { return texel; }
        case 2u: { return constant; }
        case 3u: { return primary; }
        default: { return previous; }
    }
}

fn combine_operand_rgb(operand: u32, value: vec4<f32>) -> vec3<f32> {
    switch operand {
        case 1u: { return vec3<f32>(1.0) - value.rgb; }
        case 2u: { return vec3<f32>(value.a); }
        case 3u: { return vec3<f32>(1.0 - value.a); }
        default: { return value.rgb; }
    }
}

fn combine_operand_alpha(operand: u32, value: vec4<f32>) -> f32 {
    if (operand == 3u) {
        return 1.0 - value.a;
    }
    return value.a;
}

fn combine_fn_rgb(func: u32, a: vec3<f32>, b: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    switch func {
        case 1u: { return a; }
        case 2u: { return a + b; }
        case 3u: { return a + b - vec3<f32>(0.5); }
        case 4u: { return a * c + b * (vec3<f32>(1.0) - c); }
        case 5u: { return a - b; }
        default: { return a * b; }
    }
}

fn combine_fn_alpha(func: u32, a: f32, b: f32, c: f32) -> f32 {
    switch func {
        case 1u: { return a; }
        case 2u: { return a + b; }
        case 3u: { return a + b - 0.5; }
        case 4u: { return a * c + b * (1.0 - c); }
        case 5u: { return a - b; }
        default: { return a * b; }
    }
}

fn apply_env(
    unit: UnitUniform,
    previous: vec4<f32>,
    texel: vec4<f32>,
    primary: vec4<f32>,
) -> vec4<f32> {
    let base = unit.flags.y;
    let mode = unit.flags.z;
    let cf = previous.rgb;
    let af = previous.a;
    let ct = texel.rgb;
    let at = texel.a;
    let cc = unit.env_color.rgb;
    let ac = unit.env_color.a;

    var out_rgb = cf;
    var out_a = af;

    switch mode {
        case 1u: {
            // REPLACE
            if (base == 0u) {
                out_rgb = cf;
                out_a = at;
            } else if (base == 1u || base == 4u) {
                out_rgb = ct;
                out_a = af;
            } else {
                out_rgb = ct;
                out_a = at;
            }
        }
        case 2u: {
            // DECAL
            if (base == 4u) {
                out_rgb = ct;
                out_a = af;
            } else if (base == 5u) {
                out_rgb = cf * (1.0 - at) + ct * at;
                out_a = af;
            } else {
                out_rgb = cf;
                out_a = af;
            }
        }
        case 3u: {
            // BLEND
            if (base == 0u) {
                out_rgb = cf;
                out_a = af * at;
            } else if (base == 3u) {
                out_rgb = cf * (vec3<f32>(1.0) - ct) + cc * ct;
                out_a = af * (1.0 - at) + ac * at;
            } else if (base == 1u || base == 4u) {
                out_rgb = cf * (vec3<f32>(1.0) - ct) + cc * ct;
                out_a = af;
            } else {
                out_rgb = cf * (vec3<f32>(1.0) - ct) + cc * ct;
                out_a = af * at;
            }
        }
        case 4u: {
            // ADD
            if (base == 0u) {
                out_rgb = cf;
                out_a = af * at;
            } else if (base == 3u) {
                out_rgb = cf + ct;
                out_a = af + at;
            } else if (base == 1u || base == 4u) {
                out_rgb = cf + ct;
                out_a = af;
            } else {
                out_rgb = cf + ct;
                out_a = af * at;
            }
        }
        case 5u: {
            // COMBINE
            let sr = unit.combine.y;
            let sa = unit.combine.z;
            let ops = unit.combine.w;
            let r0 = combine_operand_rgb(ops & 0xFu, combine_source(sr & 0xFu, previous, texel, unit.env_color, primary));
            let r1 = combine_operand_rgb((ops >> 4u) & 0xFu, combine_source((sr >> 4u) & 0xFu, previous, texel, unit.env_color, primary));
            let r2 = combine_operand_rgb((ops >> 8u) & 0xFu, combine_source((sr >> 8u) & 0xFu, previous, texel, unit.env_color, primary));
            let a0 = combine_operand_alpha((ops >> 12u) & 0xFu, combine_source(sa & 0xFu, previous, texel, unit.env_color, primary));
            let a1 = combine_operand_alpha((ops >> 16u) & 0xFu, combine_source((sa >> 4u) & 0xFu, previous, texel, unit.env_color, primary));
            let a2 = combine_operand_alpha((ops >> 20u) & 0xFu, combine_source((sa >> 8u) & 0xFu, previous, texel, unit.env_color, primary));
            out_rgb = combine_fn_rgb(unit.flags.w, r0, r1, r2) * unit.scales.x;
            out_a = combine_fn_alpha(unit.combine.x, a0, a1, a2) * unit.scales.y;
        }
        default: {
            // MODULATE
            if (base == 0u) {
                out_rgb = cf;
                out_a = af * at;
            } else if (base == 1u || base == 4u) {
                out_rgb = cf * ct;
                out_a = af;
            } else {
                out_rgb = cf * ct;
                out_a = af * at;
            }
        }
    }

    return clamp(vec4<f32>(out_rgb, out_a), vec4<f32>(0.0), vec4<f32>(1.0));
}

fn compare_alpha(func: u32, incoming: f32, reference: f32) -> bool {
    switch func {
        case 0u: { return false; }
        case 1u: { return incoming < reference; }
        case 2u: { return incoming == reference; }
        case 3u: { return incoming <= reference; }
        case 4u: { return incoming > reference; }
        case 5u: { return incoming != reference; }
        case 6u: { return incoming >= reference; }
        default: { return true; }
    }
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    if (draw_u.flags.w != 0u) {
        return clamp(in.color, vec4<f32>(0.0), vec4<f32>(1.0));
    }

    let primary = in.color;
    var color = primary;

    if (draw_u.unit0.flags.x != 0u) {
        let uv0 = select(in.tex0.xy, in.tex0.xy / in.tex0.w, in.tex0.w != 0.0 && in.tex0.w != 1.0);
        let t0 = textureSample(tex0, samp0, uv0);
        color = apply_env(draw_u.unit0, color, t0, primary);
    }

    if (draw_u.unit1.flags.x != 0u) {
        let uv1 = select(in.tex1.xy, in.tex1.xy / in.tex1.w, in.tex1.w != 0.0 && in.tex1.w != 1.0);
        let t1 = textureSample(tex1, samp1, uv1);
        color = apply_env(draw_u.unit1, color, t1, primary);
    }

    if ((draw_u.flags.z & 16u) != 0u) {
        color = vec4<f32>(min(color.rgb + in.specular_fog.rgb, vec3<f32>(1.0)), color.a);
    }

    if ((draw_u.flags.z & 1u) != 0u) {
        let dist = in.specular_fog.w;
        let fog_mode = (draw_u.flags.z >> 1u) & 3u;
        var f = 1.0;
        if (fog_mode == 2u) {
            let range = draw_u.params.w - draw_u.params.z;
            f = select((draw_u.params.w - dist) / range, 1.0, range == 0.0);
        } else if (fog_mode == 1u) {
            let d = draw_u.params.y * dist;
            f = exp(-(d * d));
        } else {
            f = exp(-(draw_u.params.y * dist));
        }
        f = clamp(f, 0.0, 1.0);
        color = vec4<f32>(f * color.rgb + (1.0 - f) * draw_u.fog_color.rgb, color.a);
    }

    if (draw_u.flags.x != 0u && !compare_alpha(draw_u.flags.y, color.a, draw_u.params.x)) {
        discard;
    }

    return clamp(color, vec4<f32>(0.0), vec4<f32>(1.0));
}
