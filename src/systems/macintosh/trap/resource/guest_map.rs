//! Guest-visible resource maps.
//!
//! Every open resource file has a resource map in the guest heap, linked
//! from `TopMapHndl` through each map's next-map handle. Some applications
//! walk these maps themselves instead of calling the Resource Manager, so a
//! map has to follow the file while it is open: resources added, removed or
//! renamed, resource attribute changes, and the handle held by each
//! reference.
//! Inside Macintosh Volume I (1985), pp. I-126 to I-130; More Macintosh
//! Toolbox (1993), p. 1-147.

use super::super::dispatch::{ResourceFileMap, TrapDispatcher};
use crate::managers::resource::ResourceFork;
use crate::memory::{MacMemoryBus, MemoryBus};

use std::collections::{BTreeMap, HashSet};

/// Offsets within a resource map, as in the resource fork and in memory.
const MAP_NEXT_HANDLE: u32 = 16;
const MAP_REFNUM: u32 = 20;
const MAP_ATTRS: u32 = 22;
const MAP_TYPE_LIST_OFFSET: u32 = 24;
const MAP_NAME_LIST_OFFSET: u32 = 26;
/// The type list follows the fixed part of the map.
const TYPE_LIST_START: usize = 28;
const TYPE_ENTRY_LEN: u32 = 8;
const REFERENCE_LEN: u32 = 12;
const NO_NAME: u16 = 0xFFFF;
/// Upper bound on map entries read back from guest memory, so a damaged
/// map cannot make the walk run away.
const MAX_REFERENCES: usize = 0x4000;

/// A reference-list entry read from a map in guest memory.
struct GuestReference {
    res_type: [u8; 4],
    id: i16,
    /// Guest address of the 12-byte reference-list entry.
    address: u32,
    name: Option<Vec<u8>>,
    /// Offset of the resource data in the fork, from the entry.
    data_offset: u32,
    /// Resource handle held by the entry.
    handle: u32,
}

/// Find the map for `refnum` in the chain starting at `TopMapHndl`.
/// The application's file is `refnum` 0 here; its map records 0 until the
/// application's resource fork has an access path, then `CurApRefNum`.
pub(crate) fn guest_resource_map_handle(bus: &MacMemoryBus, refnum: u16) -> Option<u32> {
    let application_refnum = bus.read_word(crate::memory::globals::addr::CUR_APREF_NUM);
    let matches =
        |map_refnum: u16| map_refnum == refnum || (refnum == 0 && map_refnum == application_refnum);
    let mut handle = bus.read_long(crate::memory::globals::addr::TOP_MAP_HNDL);
    for _ in 0..256 {
        if handle == 0 {
            return None;
        }
        let map = bus.read_long(handle);
        if map == 0 || map.checked_add(28)? > bus.ram_size() {
            return None;
        }
        if matches(bus.read_word(map + MAP_REFNUM)) {
            return Some(handle);
        }
        handle = bus.read_long(map + MAP_NEXT_HANDLE);
    }
    None
}

/// Read the reference-list entries of the map at `map`, or `None` when the
/// map's offsets or counts are not plausible.
fn read_guest_references(bus: &MacMemoryBus, map: u32) -> Option<Vec<GuestReference>> {
    // Guest offsets must stay inside this map, including later in-place writes.
    let end = map.checked_add(bus.get_alloc_size(map)?)?;
    if end > bus.ram_size() || map.checked_add(28)? > end {
        return None;
    }
    let type_list = map.checked_add(u32::from(bus.read_word(map + MAP_TYPE_LIST_OFFSET)))?;
    let name_list = map.checked_add(u32::from(bus.read_word(map + MAP_NAME_LIST_OFFSET)))?;
    if type_list < map + 28 || type_list.checked_add(2)? > name_list || name_list > end {
        return None;
    }
    let type_count = bus.read_word(type_list).wrapping_add(1) as usize;
    if type_count > MAX_REFERENCES
        || type_list.checked_add(2 + type_count as u32 * TYPE_ENTRY_LEN)? > name_list
    {
        return None;
    }
    let mut references = Vec::new();
    for type_index in 0..type_count as u32 {
        let type_entry = type_list + 2 + type_index * TYPE_ENTRY_LEN;
        let res_type = bus.read_long(type_entry).to_be_bytes();
        let count = bus.read_word(type_entry + 4) as usize + 1;
        let ref_list = type_list.checked_add(u32::from(bus.read_word(type_entry + 6)))?;
        if ref_list < type_list + 2 + type_count as u32 * TYPE_ENTRY_LEN
            || ref_list.checked_add(count as u32 * REFERENCE_LEN)? > name_list
        {
            return None;
        }
        if references.len() + count > MAX_REFERENCES {
            return None;
        }
        for index in 0..count as u32 {
            let address = ref_list + index * REFERENCE_LEN;
            let name_offset = bus.read_word(address + 2);
            let name = if name_offset != NO_NAME {
                let at = name_list.checked_add(u32::from(name_offset))?;
                if at >= end {
                    return None;
                }
                let len = bus.read_byte(at) as usize;
                if at.checked_add(1 + len as u32)? > end {
                    return None;
                }
                Some(bus.read_bytes(at + 1, len))
            } else {
                None
            };
            references.push(GuestReference {
                res_type,
                id: bus.read_word(address) as i16,
                address,
                name,
                data_offset: bus.read_long(address + 4) & 0x00FF_FFFF,
                handle: bus.read_long(address + 8),
            });
        }
    }
    Some(references)
}

/// Guest address of the reference-list entry for a resource, if the file's
/// map in guest memory holds one.
pub(crate) fn guest_reference_address(
    bus: &MacMemoryBus,
    refnum: u16,
    res_type: [u8; 4],
    id: i16,
) -> Option<(u32, u32)> {
    let map_handle = guest_resource_map_handle(bus, refnum)?;
    let map = bus.read_long(map_handle);
    read_guest_references(bus, map)?
        .into_iter()
        .find(|reference| reference.res_type == res_type && reference.id == id)
        .map(|reference| (map_handle, reference.address))
}

/// Disk locations recorded in a resource fork's own map: its 16-byte
/// header and the data offset of each resource.
struct DiskLayout {
    header: [u8; 16],
    data_offsets: BTreeMap<([u8; 4], i16), u32>,
}

impl DiskLayout {
    fn from_fork(bytes: &[u8]) -> Option<Self> {
        let fork = ResourceFork::parse(bytes)?;
        let map = fork.map();
        let header = map.get(..16)?.try_into().ok()?;
        let data_offsets = fork
            .resources()
            .values()
            .filter_map(|resource| {
                let at = resource.reference_offset + 4;
                let word = map.get(at..at + 4)?;
                let offset = u32::from_be_bytes(word.try_into().ok()?) & 0x00FF_FFFF;
                Some(((resource.res_type, resource.id), offset))
            })
            .collect();
        Some(Self {
            header,
            data_offsets,
        })
    }
}

fn file_resource_name(file: &ResourceFileMap, key: &([u8; 4], i16)) -> Option<Vec<u8>> {
    file.names_by_id
        .get(key)
        .map(|name| crate::trap::types::encode_mac_roman_lossy(name))
        .filter(|name| !name.is_empty())
        .map(|name| name.into_iter().take(255).collect())
}

impl TrapDispatcher {
    /// Record that any open file's guest map may no longer match its file.
    pub(crate) fn mark_all_guest_resource_maps_stale(&mut self) {
        self.with_resource_manager_mut(|resource_manager| {
            let Some(resources) = resource_manager.resources.as_ref() else {
                return;
            };
            let refnums: Vec<u16> = resources.files.keys().copied().collect();
            resource_manager.stale_guest_resource_maps.extend(refnums);
        });
    }

    /// Record that the resource fork of `refnum` was written out, so the disk
    /// locations its guest map records have changed.
    pub(crate) fn mark_guest_resource_map_rewritten(&mut self, refnum: u16) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.stale_guest_resource_maps.insert(refnum);
            resource_manager
                .rewritten_guest_resource_maps
                .insert(refnum);
        });
    }

    fn resource_fork_disk_layout(&self, refnum: u16) -> Option<DiskLayout> {
        let path = if refnum == 0 {
            self.launched_app_path()
        } else {
            self.resource_file_name(refnum)
        }?;
        DiskLayout::from_fork(self.vfs_rsrc.get(path)?)
    }

    /// Bring every guest map recorded as stale back in line with its file.
    pub(crate) fn sync_stale_guest_resource_maps(&mut self, bus: &mut MacMemoryBus) {
        if self.stale_guest_resource_maps.is_empty() {
            return;
        }
        let stale = self.with_resource_manager_mut(|resource_manager| {
            std::mem::take(&mut resource_manager.stale_guest_resource_maps)
        });
        for refnum in stale {
            self.sync_guest_resource_map(bus, refnum);
        }
    }

    /// Update the guest map of `refnum` from the file. The map is patched in
    /// place while it lists the same resources under the same names, so
    /// offsets into it stay valid; otherwise it is rebuilt under the same
    /// map handle, as the Resource Manager does when a map grows or shrinks.
    /// After the fork was written out, the map's header and data offsets
    /// are taken from the new fork.
    fn sync_guest_resource_map(&mut self, bus: &mut MacMemoryBus, refnum: u16) {
        let rewritten = self.with_resource_manager_mut(|resource_manager| {
            resource_manager
                .rewritten_guest_resource_maps
                .remove(&refnum)
        });
        let Some(map_handle) = guest_resource_map_handle(bus, refnum) else {
            return;
        };
        let map = bus.read_long(map_handle);
        let layout = rewritten
            .then(|| self.resource_fork_disk_layout(refnum))
            .flatten();
        let Some(file) = self
            .resources
            .as_ref()
            .and_then(|resources| resources.files.get(&refnum))
        else {
            return;
        };
        let Some(references) = read_guest_references(bus, map) else {
            return;
        };
        let same_resources = references.len() == file.loaded.len()
            && references.iter().all(|reference| {
                let key = (reference.res_type, reference.id);
                file.loaded.contains_key(&key) && reference.name == file_resource_name(file, &key)
            });

        if same_resources {
            let updates: Vec<(u32, Option<u8>, u32)> = references
                .iter()
                .map(|reference| {
                    let key = (reference.res_type, reference.id);
                    (
                        reference.address,
                        file.attrs.get(&key).copied(),
                        self.guest_reference_handle(refnum, file, key),
                    )
                })
                .collect();
            if let Some(layout) = &layout {
                bus.write_bytes(map, &layout.header);
                for reference in &references {
                    let key = (reference.res_type, reference.id);
                    if let Some(offset) = layout.data_offsets.get(&key) {
                        bus.write_bytes(reference.address + 5, &offset.to_be_bytes()[1..]);
                    }
                }
            }
            for (address, attrs, handle) in updates {
                if let Some(attrs) = attrs {
                    bus.write_byte(address + 4, attrs);
                }
                bus.write_long(address + 8, handle);
            }
            return;
        }

        // Where each resource's data lies in the fork: as last written, else
        // as the current map records it. SetResInfo can give a resource a new
        // ID but keeps its handle, so match the current map by handle first.
        let offsets_by_key: BTreeMap<([u8; 4], i16), u32> = references
            .iter()
            .map(|reference| ((reference.res_type, reference.id), reference.data_offset))
            .collect();
        let offsets_by_handle: BTreeMap<u32, u32> = references
            .iter()
            .filter(|reference| reference.handle != 0)
            .map(|reference| (reference.handle, reference.data_offset))
            .collect();
        let data_offsets: BTreeMap<([u8; 4], i16), u32> = file
            .loaded
            .keys()
            .filter_map(|&key| {
                let handle = self.guest_reference_handle(refnum, file, key);
                layout
                    .as_ref()
                    .and_then(|layout| layout.data_offsets.get(&key))
                    .or_else(|| offsets_by_handle.get(&handle))
                    .or_else(|| offsets_by_key.get(&key))
                    .map(|&offset| (key, offset))
            })
            .collect();
        // A jCheckLoad callback in progress holds a reference record in this
        // map; moving the map would leave it pointing at freed memory.
        let name_list = map + u32::from(bus.read_word(map + MAP_NAME_LIST_OFFSET));
        if self
            .resource_checkload_stack
            .iter()
            .any(|state| (map..name_list).contains(&state.reference))
        {
            self.keep_guest_resource_map_stale(refnum, rewritten);
            return;
        }
        let header: [u8; 16] = match &layout {
            Some(layout) => layout.header,
            None => bus.read_bytes(map, 16).try_into().unwrap_or([0; 16]),
        };
        // The map attributes word keeps the value the map was opened with.
        let map_attrs = bus.read_word(map + MAP_ATTRS).to_be_bytes();
        let Some(bytes) =
            self.encode_guest_resource_map(refnum, file, &header, &map_attrs, &data_offsets)
        else {
            return;
        };
        let new_map = bus.alloc(bytes.len() as u32);
        if new_map == 0 {
            // Try again after a later trap, when the heap may have room.
            self.keep_guest_resource_map_stale(refnum, rewritten);
            return;
        }
        bus.write_bytes(new_map, &bytes);
        bus.write_long(
            new_map + MAP_NEXT_HANDLE,
            bus.read_long(map + MAP_NEXT_HANDLE),
        );
        bus.write_word(new_map + MAP_REFNUM, bus.read_word(map + MAP_REFNUM));
        bus.write_long(map_handle, new_map);
        bus.free(map);
    }

    fn keep_guest_resource_map_stale(&mut self, refnum: u16, rewritten: bool) {
        self.with_resource_manager_mut(|resource_manager| {
            resource_manager.stale_guest_resource_maps.insert(refnum);
            if rewritten {
                resource_manager
                    .rewritten_guest_resource_maps
                    .insert(refnum);
            }
        });
    }

    /// The handle a reference record holds. A system reference added by
    /// AddReference shares the handle of the resource it names, which stays
    /// indexed under that resource's own file and ID.
    fn guest_reference_handle(
        &self,
        refnum: u16,
        file: &ResourceFileMap,
        key: ([u8; 4], i16),
    ) -> u32 {
        if let Some(&handle) = self.resource_handles_by_key.get(&(refnum, key.0, key.1)) {
            return handle;
        }
        let system_reference = file
            .attrs
            .get(&key)
            .is_some_and(|attrs| attrs & Self::RES_SYS_REF_ATTR as u8 != 0);
        // The handle table keeps each resource's data pointer even while the
        // handle is empty, as after SetResLoad(FALSE).
        let Some(&ptr) = file
            .loaded
            .get(&key)
            .filter(|&&ptr| system_reference && ptr != 0)
        else {
            return 0;
        };
        self.loaded_handles
            .iter()
            .filter(|(_, &(loaded_ptr, _, _))| loaded_ptr == ptr)
            .map(|(&handle, _)| handle)
            .min()
            .unwrap_or(0)
    }

    /// Lay out a resource map for `file`: the fixed part starting with
    /// `header` and `map_attrs`, the type list, the reference lists and the
    /// name list. Resources missing from `data_offsets` have not been
    /// written yet.
    fn encode_guest_resource_map(
        &self,
        refnum: u16,
        file: &ResourceFileMap,
        header: &[u8; 16],
        map_attrs: &[u8; 2],
        data_offsets: &BTreeMap<([u8; 4], i16), u32>,
    ) -> Option<Vec<u8>> {
        // Keep the order in which GetIndResource enumerates the file;
        // resources that order does not list yet follow in type and ID
        // order.
        let ordered: Vec<([u8; 4], i16)> = self
            .resource_file_order
            .get(&refnum)
            .into_iter()
            .flatten()
            .copied()
            .filter(|key| file.loaded.contains_key(key))
            .collect();
        let listed: HashSet<([u8; 4], i16)> = ordered.iter().copied().collect();
        let mut rest: Vec<([u8; 4], i16)> = file
            .loaded
            .keys()
            .copied()
            .filter(|key| !listed.contains(key))
            .collect();
        rest.sort_unstable();
        let mut seen = HashSet::new();
        let mut types: Vec<([u8; 4], Vec<i16>)> = Vec::new();
        for (res_type, id) in ordered.into_iter().chain(rest) {
            if !seen.insert((res_type, id)) {
                continue;
            }
            match types.iter_mut().find(|(existing, _)| *existing == res_type) {
                Some((_, ids)) => ids.push(id),
                None => types.push((res_type, vec![id])),
            }
        }
        let reference_count: usize = types.iter().map(|(_, ids)| ids.len()).sum();
        let ref_lists_start = 2 + types.len() * TYPE_ENTRY_LEN as usize;
        let name_list_start =
            TYPE_LIST_START + ref_lists_start + reference_count * REFERENCE_LEN as usize;
        // Map offsets are 16-bit.
        if name_list_start > usize::from(u16::MAX) {
            return None;
        }

        let mut bytes = vec![0u8; name_list_start];
        bytes[..16].copy_from_slice(header);
        bytes[22..24].copy_from_slice(map_attrs);
        bytes[24..26].copy_from_slice(&(TYPE_LIST_START as u16).to_be_bytes());
        let type_count = (types.len() as u16).wrapping_sub(1);
        bytes[TYPE_LIST_START..TYPE_LIST_START + 2].copy_from_slice(&type_count.to_be_bytes());

        let mut names = Vec::new();
        let mut name_offsets: BTreeMap<Vec<u8>, u16> = BTreeMap::new();
        let mut reference = TYPE_LIST_START + ref_lists_start;
        for (type_index, (res_type, ids)) in types.iter().enumerate() {
            let type_entry = TYPE_LIST_START + 2 + type_index * TYPE_ENTRY_LEN as usize;
            bytes[type_entry..type_entry + 4].copy_from_slice(res_type);
            bytes[type_entry + 4..type_entry + 6]
                .copy_from_slice(&((ids.len() as u16) - 1).to_be_bytes());
            let ref_list_offset = (reference - TYPE_LIST_START) as u16;
            bytes[type_entry + 6..type_entry + 8].copy_from_slice(&ref_list_offset.to_be_bytes());
            for &id in ids {
                let key = (*res_type, id);
                // References with the same name share one name-list entry.
                let name_offset = match file_resource_name(file, &key) {
                    Some(name) => match name_offsets.get(&name) {
                        Some(&offset) => offset,
                        // A map that cannot record every name is not published.
                        None if names.len() >= usize::from(NO_NAME) => return None,
                        None => {
                            let offset = names.len() as u16;
                            names.push(name.len() as u8);
                            names.extend_from_slice(&name);
                            name_offsets.insert(name, offset);
                            offset
                        }
                    },
                    None => NO_NAME,
                };
                let attrs = file.attrs.get(&key).copied().unwrap_or(0);
                let data_offset = data_offsets.get(&key).copied().unwrap_or(0);
                let attrs_and_offset = (u32::from(attrs) << 24) | (data_offset & 0x00FF_FFFF);
                bytes[reference..reference + 2].copy_from_slice(&id.to_be_bytes());
                bytes[reference + 2..reference + 4].copy_from_slice(&name_offset.to_be_bytes());
                bytes[reference + 4..reference + 8]
                    .copy_from_slice(&attrs_and_offset.to_be_bytes());
                bytes[reference + 8..reference + 12]
                    .copy_from_slice(&self.guest_reference_handle(refnum, file, key).to_be_bytes());
                reference += REFERENCE_LEN as usize;
            }
        }
        bytes[26..28].copy_from_slice(&(name_list_start as u16).to_be_bytes());
        bytes.extend_from_slice(&names);
        Some(bytes)
    }
}
