//! Typed Process Manager dispatch for PowerPC imports.

use super::*;
use crate::process_context::process_hfs_dir_id;

pub(super) struct PpcProcessDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) stack_top: u32,
    pub(super) vfs_volumes: &'a [PpcVfsVolumeRecord],
    pub(super) vfs_directories: &'a [PpcVfsDirectory],
    pub(super) vfs_files: &'a [PpcVfsFileRecord],
    pub(super) vfs_resource_files: &'a [PpcVfsResourceFileRecord],
    pub(super) launched_app_path: Option<&'a str>,
    /// The virtual Finder is frontmost after SetFrontProcess switched to it.
    pub(super) suspended_for_finder: bool,
}

pub(super) fn dispatch_process_import(
    context: PpcProcessDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcProcessDispatchContext {
        binding,
        cpu,
        memory,
        stack_top,
        vfs_volumes,
        vfs_directories,
        vfs_files,
        vfs_resource_files,
        launched_app_path,
        suspended_for_finder,
    } = context;

    let result = match binding.dispatcher_target {
        PpcImportDispatcherTarget::GetCurrentProcess => {
            ppc_write_process_serial_number(cpu, memory, ProcessSerialNumber::CURRENT)
        }
        // FUNCTION GetFrontProcess(VAR PSN: ProcessSerialNumber): OSErr;
        // Inside Macintosh: Processes (1994), p. 2-25. The application is
        // frontmost unless it has switched to the Finder.
        PpcImportDispatcherTarget::GetFrontProcess => ppc_write_process_serial_number(
            cpu,
            memory,
            if suspended_for_finder {
                ProcessSerialNumber::FINDER
            } else {
                ProcessSerialNumber::CURRENT
            },
        ),
        PpcImportDispatcherTarget::WakeUpProcess => ppc_wake_up_process(cpu, memory),
        PpcImportDispatcherTarget::SameProcess => ppc_same_process(cpu, memory),
        PpcImportDispatcherTarget::GetProcessBundleLocation => ppc_get_process_bundle_location(
            cpu,
            memory,
            vfs_volumes,
            vfs_directories,
            vfs_files,
            vfs_resource_files,
            launched_app_path,
        ),
        PpcImportDispatcherTarget::GetProcessInformation => ppc_get_process_information(
            cpu,
            memory,
            stack_top,
            vfs_volumes,
            vfs_directories,
            vfs_files,
            vfs_resource_files,
            launched_app_path,
        ),
        _ => return None,
    };
    Some(PpcImportAction::Return(ppc_i16_result(result)))
}

fn ppc_write_process_serial_number(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    process: ProcessSerialNumber,
) -> i16 {
    // GetCurrentProcess (_OSDispatch, selector $0037) returns the process
    // whose A5 world is current; GetFrontProcess ($0039) the frontmost.
    // Inside Macintosh: Processes (1994), pp. 2-21 and 2-25.
    let psn_ptr = cpu.gpr[3];
    if psn_ptr == 0 || !ppc_memory_can_write_bytes(memory, psn_ptr, 8) {
        return PPC_PARAM_ERR;
    }
    if memory
        .write_u32_be(psn_ptr, process.high)
        .is_none()
        || memory
            .write_u32_be(psn_ptr + 4, process.low)
            .is_none()
    {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

fn ppc_wake_up_process(cpu: &PpcCpu, memory: &mut PpcSectionMem) -> i16 {
    // WakeUpProcess (_OSDispatch, selector $003C)
    // Makes a process suspended by WaitNextEvent eligible to receive CPU time.
    // FUNCTION WakeUpProcess (PSN: ProcessSerialNumber): OSErr;
    // Inside Macintosh: Processes (1994), pp. 2-27–2-28.
    // This runtime schedules one guest process, so waking the current process
    // is an ordering-neutral no-op; malformed pointers and unknown PSNs still
    // retain the Process Manager's error distinction.
    let psn_ptr = cpu.gpr[3];
    if psn_ptr == 0 {
        return PPC_PARAM_ERR;
    }
    let Some(psn_high) = memory.read_u32_be(psn_ptr) else {
        return PPC_PARAM_ERR;
    };
    let Some(psn_low) = memory.read_u32_be(psn_ptr + 4) else {
        return PPC_PARAM_ERR;
    };
    if !ProcessSerialNumber::new(psn_high, psn_low).is_current() {
        return PPC_PROC_NOT_FOUND_ERR;
    }
    PPC_NO_ERR
}

fn ppc_same_process(cpu: &PpcCpu, memory: &mut PpcSectionMem) -> i16 {
    let first = cpu.gpr[3];
    let second = cpu.gpr[4];
    let result_ptr = cpu.gpr[5];
    if first == 0 || second == 0 || result_ptr == 0 {
        return PPC_PARAM_ERR;
    }
    let Some(first_high) = memory.read_u32_be(first) else {
        return PPC_PARAM_ERR;
    };
    let Some(first_low) = memory.read_u32_be(first + 4) else {
        return PPC_PARAM_ERR;
    };
    let Some(second_high) = memory.read_u32_be(second) else {
        return PPC_PARAM_ERR;
    };
    let Some(second_low) = memory.read_u32_be(second + 4) else {
        return PPC_PARAM_ERR;
    };
    let first = ProcessSerialNumber::new(first_high, first_low);
    let second = ProcessSerialNumber::new(second_high, second_low);
    if memory
        .write_u8(result_ptr, u8::from(first == second))
        .is_none()
    {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

/// GetProcessBundleLocation(const ProcessSerialNumber *, FSRef *location):
/// the application package's folder when the application runs from a
/// bundle's Contents/MacOS or Contents/MacOSClassic folder, otherwise the
/// application file itself (Processes.h, CarbonLib 1.5).
fn ppc_get_process_bundle_location(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    vfs_volumes: &[PpcVfsVolumeRecord],
    vfs_directories: &[PpcVfsDirectory],
    vfs_files: &[PpcVfsFileRecord],
    vfs_resource_files: &[PpcVfsResourceFileRecord],
    launched_app_path: Option<&str>,
) -> i16 {
    let (psn_ptr, location) = (cpu.gpr[3], cpu.gpr[4]);
    if psn_ptr == 0 || location == 0 {
        return PPC_PARAM_ERR;
    }
    let psn_high = memory.read_u32_be(psn_ptr).unwrap_or(u32::MAX);
    let psn_low = memory.read_u32_be(psn_ptr + 4).unwrap_or(u32::MAX);
    if !ProcessSerialNumber::new(psn_high, psn_low).is_current() {
        return PPC_PROC_NOT_FOUND_ERR;
    }
    let app = resolve_process_application_metadata(
        vfs_directories,
        vfs_files,
        vfs_resource_files,
        None,
        launched_app_path,
    );
    let bundle = app
        .path
        .rsplit_once("/Contents/")
        .filter(|(_, inner)| inner.starts_with("MacOS"))
        .map_or(app.path.as_str(), |(bundle, _)| bundle);
    let vref = ppc_volume_ref_num_for_path(vfs_volumes, vfs_directories, bundle);
    let parent_dir_id = ppc_hfs_parent_dir_id_for_path(vfs_volumes, vfs_directories, vref, bundle);
    if !super::dispatch_fsref::ppc_write_fsref_parts(
        memory,
        location,
        vref,
        parent_dir_id,
        &ppc_vfs_basename_bytes(bundle),
    ) {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

fn ppc_get_process_information(
    cpu: &PpcCpu,
    memory: &mut PpcSectionMem,
    stack_top: u32,
    vfs_volumes: &[PpcVfsVolumeRecord],
    vfs_directories: &[PpcVfsDirectory],
    vfs_files: &[PpcVfsFileRecord],
    vfs_resource_files: &[PpcVfsResourceFileRecord],
    launched_app_path: Option<&str>,
) -> i16 {
    // GetProcessInformation (_OSDispatch, selector $003A)
    // Returns metadata for the process identified by its serial number.
    // FUNCTION GetProcessInformation(PSN: ProcessSerialNumber;
    //   VAR info: ProcessInfoRec): OSErr;
    // Inside Macintosh: Processes (1994), pp. 2-23–2-25.
    let psn_ptr = cpu.gpr[3];
    let info_ptr = cpu.gpr[4];
    if psn_ptr == 0
        || info_ptr == 0
        || !ppc_memory_can_write_bytes(memory, info_ptr, 60)
        || !ppc_memory_can_write_bytes(memory, psn_ptr, 8)
    {
        return PPC_PARAM_ERR;
    }
    let psn_high = memory.read_u32_be(psn_ptr).unwrap_or(u32::MAX);
    let psn_low = memory.read_u32_be(psn_ptr + 4).unwrap_or(u32::MAX);
    let psn = ProcessSerialNumber::new(psn_high, psn_low);
    if psn.is_finder() {
        return ppc_write_finder_process_information(memory, info_ptr);
    }
    if !psn.is_current() {
        return PPC_PROC_NOT_FOUND_ERR;
    }

    let app = resolve_process_application_metadata(
        vfs_directories,
        vfs_files,
        vfs_resource_files,
        None,
        launched_app_path,
    );
    let name_ptr = memory.read_u32_be(info_ptr + 4).unwrap_or(0);
    let app_name = ppc_vfs_basename_bytes(&app.path);
    if name_ptr != 0 && !ppc_write_pstring_bytes(memory, name_ptr, &app_name) {
        return PPC_PARAM_ERR;
    }
    let app_spec_ptr = memory.read_u32_be(info_ptr + 56).unwrap_or(0);
    let app_vref = ppc_volume_ref_num_for_path(vfs_volumes, vfs_directories, &app.path);
    if app_spec_ptr != 0
        && ppc_write_fsspec(
            memory,
            app_spec_ptr,
            app_vref,
            process_hfs_dir_id(vfs_volumes, app_vref, app.parent_dir_id),
            &app_name,
        )
        .is_none()
    {
        return PPC_PARAM_ERR;
    }

    let process_size = stack_top - PPC_CODE_BASE;
    let process_free_mem = process_size / 2;
    if memory
        .write_u32_be(info_ptr + 8, ProcessSerialNumber::CURRENT.high)
        .is_none()
        || memory
            .write_u32_be(info_ptr + 12, ProcessSerialNumber::CURRENT.low)
            .is_none()
        || memory.write_u32_be(info_ptr + 16, app.file_type).is_none()
        || memory.write_u32_be(info_ptr + 20, app.creator).is_none()
        || memory.write_u32_be(info_ptr + 24, 0).is_none()
        || memory.write_u32_be(info_ptr + 28, PPC_CODE_BASE).is_none()
        || memory.write_u32_be(info_ptr + 32, process_size).is_none()
        || memory
            .write_u32_be(info_ptr + 36, process_free_mem)
            .is_none()
        || memory.write_u32_be(info_ptr + 40, 0).is_none()
        || memory.write_u32_be(info_ptr + 44, 0).is_none()
        || memory.write_u32_be(info_ptr + 48, 0).is_none()
        || memory.write_u32_be(info_ptr + 52, 0).is_none()
    {
        return PPC_PARAM_ERR;
    }
    PPC_NO_ERR
}

/// ProcessInfoRec for the Finder listed by GetNextProcess: serial number,
/// type 'FNDR', signature 'MACS', and the Finder file in the System Folder.
/// It owns no memory in this runtime, so location, size, free memory,
/// launcher, and times are zero. Inside Macintosh: Processes (1994),
/// pp. 2-11--2-12 and 2-23--2-24.
fn ppc_write_finder_process_information(memory: &mut PpcSectionMem, info_ptr: u32) -> i16 {
    const FINDER_NAME: &[u8] = b"Finder";
    let name_ptr = memory.read_u32_be(info_ptr + 4).unwrap_or(0);
    if name_ptr != 0 && !ppc_write_pstring_bytes(memory, name_ptr, FINDER_NAME) {
        return PPC_PARAM_ERR;
    }
    let app_spec_ptr = memory.read_u32_be(info_ptr + 56).unwrap_or(0);
    if app_spec_ptr != 0
        && ppc_write_fsspec(
            memory,
            app_spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_SYSTEM_FOLDER_DIR_ID,
            FINDER_NAME,
        )
        .is_none()
    {
        return PPC_PARAM_ERR;
    }
    let fields = [
        (8, ProcessSerialNumber::FINDER.high),
        (12, ProcessSerialNumber::FINDER.low),
        (16, u32::from_be_bytes(*b"FNDR")),
        (20, u32::from_be_bytes(*b"MACS")),
        (24, 0),
        (28, 0),
        (32, 0),
        (36, 0),
        (40, ProcessSerialNumber::NONE.high),
        (44, ProcessSerialNumber::NONE.low),
        (48, 0),
        (52, 0),
    ];
    for (offset, value) in fields {
        if memory.write_u32_be(info_ptr + offset, value).is_none() {
            return PPC_PARAM_ERR;
        }
    }
    PPC_NO_ERR
}
