//! Typed QuickTime dispatch for PowerPC imports.

use super::*;

pub(super) struct PpcQuickTimeDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) vfs_volumes: &'a [PpcVfsVolumeRecord],
    pub(super) vfs_directories: &'a [PpcVfsDirectory],
    pub(super) vfs_files: &'a [PpcVfsFileRecord],
    pub(super) vfs_resource_files: &'a [PpcVfsResourceFileRecord],
    pub(super) vfs_resources: &'a [PpcVfsResourceRecord],
    pub(super) current_resource_refnum: i16,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) current_gworld: u32,
    pub(super) current_gdevice: u32,
    pub(super) quicktime: &'a mut PpcQuickTimeState,
    pub(super) sound: &'a mut PpcSoundState,
}

pub(super) fn resume_quicktime_delivery_continuation(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    quicktime: &mut PpcQuickTimeState,
    sound: &mut PpcSoundState,
) -> Option<PpcImportAction> {
    // Native continuations return to the import with LR equal to its PC.
    // A nested guest import has its ordinary caller LR and starts a new frame.
    if quicktime.callback_frames.last().is_some_and(|frame| {
        matches!(frame,
            quicktime::callbacks::ContinuationFrame::Delivery(frame)
                if frame.import_pc == cpu.pc && cpu.lr == cpu.pc)
    }) {
        let Some(quicktime::callbacks::ContinuationFrame::Delivery(frame)) =
            quicktime.callback_frames.pop()
        else {
            unreachable!("checked movie callback continuation");
        };
        return Some(deliver_quicktime_callbacks(
            cpu, memory, quicktime, sound, frame,
        ));
    }
    None
}

pub(super) fn dispatch_quicktime_import(
    context: PpcQuickTimeDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcQuickTimeDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        last_mem_error,
        handles,
        vfs_volumes,
        vfs_directories,
        vfs_files,
        vfs_resource_files,
        vfs_resources,
        current_resource_refnum,
        gworlds,
        current_gworld,
        current_gdevice,
        quicktime,
        sound,
    } = context;

    if let Some(action) = resume_quicktime_delivery_continuation(cpu, memory, quicktime, sound) {
        return Some(action);
    }

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::QtAlignScreenRect => {
            Some(ppc_qt_align_screen_rect(cpu, memory))
        }
        PpcImportDispatcherTarget::QtEnterMovies => Some(PpcImportAction::Return(ppc_i16_result(
            ppc_qt_enter_movies(quicktime),
        ))),
        PpcImportDispatcherTarget::QtExitMovies => {
            ppc_qt_exit_movies(quicktime);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QtGetMoviesError => Some(PpcImportAction::Return(
            ppc_i16_result(ppc_qt_get_movies_error(quicktime)),
        )),
        PpcImportDispatcherTarget::QtGetMoviesStickyError => Some(PpcImportAction::Return(
            ppc_i16_result(ppc_qt_get_movies_sticky_error(quicktime)),
        )),
        PpcImportDispatcherTarget::QtClearMoviesStickyError => {
            ppc_qt_clear_movies_sticky_error(quicktime);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QtGetGraphicsImporterForFile => {
            let error = ppc_qt_get_graphics_importer_for_file(
                cpu,
                memory,
                vfs_directories,
                vfs_files,
                quicktime,
                vfs_volumes,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtOpenADefaultComponent => {
            let error = ppc_qt_open_default_component(cpu, memory, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGraphicsImportSetDataHandle => {
            let error = ppc_qt_graphics_import_set_data_handle(cpu, memory, handles, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGetImageDescriptionCTable => Some(PpcImportAction::Return(
            ppc_i16_result(quicktime::decompression::get_color_table(
                cpu,
                memory,
                process_memory_manager,
                heap_cursor,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
            )),
        )),
        PpcImportDispatcherTarget::QtDecompressSequenceBegin => {
            let result = quicktime::decompression::begin(
                cpu,
                memory,
                handles,
                gworlds,
                current_gworld,
                &mut quicktime.decompression_sequences,
                vfs_resources,
                current_resource_refnum,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                result.err().unwrap_or(PPC_NO_ERR),
            )))
        }
        PpcImportDispatcherTarget::QtCDSequenceEnd => {
            let result = quicktime.decompression_sequences.end(cpu.gpr[3]);
            Some(PpcImportAction::Return(ppc_i16_result(
                result.err().unwrap_or(PPC_NO_ERR),
            )))
        }
        PpcImportDispatcherTarget::QtDecompressSequenceFrame => {
            let callback = cpu.gpr[7];
            let restore_rtoc = cpu.gpr[2];
            let final_pc = cpu.lr;
            let completion = if callback == 0 || callback == u32::MAX {
                None
            } else {
                let target = memory.read_u32_be(callback).and_then(|procedure| {
                    ppc_resolve_callback_target(memory, procedure, restore_rtoc, None)
                });
                let refcon = callback
                    .checked_add(4)
                    .and_then(|address| memory.read_u32_be(address));
                match (target, refcon) {
                    (Some(target), Some(refcon)) => Some((target, refcon)),
                    _ => return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR))),
                }
            };
            let result = quicktime::decompression::frame(
                cpu,
                memory,
                gworlds,
                &mut quicktime.decompression_sequences,
            );
            let (error, completion_flags) = match result {
                Ok(flags) => (PPC_NO_ERR, flags),
                Err(error) => (error, 3),
            };
            let result = ppc_i16_result(error);
            if let Some((target, refcon)) = completion {
                if install_powerpc_call_arguments(
                    cpu,
                    memory,
                    &[result, u32::from(completion_flags), refcon],
                )
                .is_none()
                {
                    return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
                }
                return GuestCallEffect::call_guest(
                    GuestCallRequest::new(GuestCallTarget {
                        isa: GuestIsa::PowerPc,
                        entry: target.entry,
                        rtoc: target.rtoc,
                    }),
                    GuestCallContinuation::to_powerpc(
                        PPC_GUEST_CALL_RETURN_PC,
                        final_pc,
                        restore_rtoc,
                        PpcNativeReturnGpr3::Set(result),
                    ),
                )
                .into_ppc_import_action();
            }
            Some(PpcImportAction::Return(result))
        }
        PpcImportDispatcherTarget::QtDecompressImage => Some(PpcImportAction::Return(
            ppc_i16_result(super::quicktime::decompression::decompress_image(
                cpu,
                memory,
                handles,
                current_gworld,
                vfs_resources,
                current_resource_refnum,
            )),
        )),
        PpcImportDispatcherTarget::QtGraphicsImportGetImageDescription => {
            let error = ppc_qt_graphics_import_get_image_description(
                cpu,
                memory,
                process_memory_manager,
                heap_cursor,
                last_mem_error,
                handles,
                quicktime,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGraphicsImportGetBoundsRect => {
            let error = ppc_qt_graphics_import_get_bounds_rect(cpu, memory, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGraphicsImportSetGWorld => {
            let error = ppc_qt_graphics_import_set_gworld(cpu, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGraphicsImportDraw => {
            let error =
                ppc_qt_graphics_import_draw(cpu, memory, gworlds, current_gworld, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtOpenMovieFile => {
            let error = ppc_qt_open_movie_file(
                cpu,
                memory,
                vfs_directories,
                vfs_files,
                vfs_resource_files,
                quicktime,
                vfs_volumes,
            );
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtNewMovieFromFile => {
            let error = ppc_qt_new_movie_from_file(
                cpu,
                memory,
                vfs_files,
                vfs_resource_files,
                vfs_resources,
                quicktime,
                sound,
            );
            if error == PPC_NO_ERR {
                quicktime.movie_gworld = current_gworld;
                quicktime.movie_gdevice = current_gdevice;
            }
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtGetMovieBox => {
            let error = ppc_qt_get_movie_box(cpu, memory, quicktime);
            let _ = ppc_qt_record_error(quicktime, error);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QtSetMovieBox => {
            let error = ppc_qt_set_movie_box(cpu, memory, quicktime);
            let _ = ppc_qt_record_error(quicktime, error);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QtSetMovieGWorld => {
            let error = ppc_qt_set_movie_gworld(cpu, quicktime, current_gworld);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtStartMovie => {
            let valid = quicktime.select_movie(cpu.gpr[3]);
            let before = if valid {
                quicktime_callback_rate(quicktime)
            } else {
                0
            };
            let error = ppc_qt_start_movie(cpu, memory, gworlds, current_gworld, quicktime, sound);
            if error == PPC_NO_ERR {
                let after = quicktime_callback_rate(quicktime);
                let time_base = quicktime.active_time_base();
                quicktime.callbacks.mark_event(
                    time_base,
                    quicktime::callbacks::Event::Rate { before, after },
                );
            }
            Some(finish_quicktime_callbacks(
                cpu, memory, quicktime, sound, error, false, None,
            ))
        }
        PpcImportDispatcherTarget::QtStopMovie => {
            let valid = quicktime.select_movie(cpu.gpr[3]);
            let before = if valid {
                quicktime_callback_rate(quicktime)
            } else {
                0
            };
            let error = ppc_qt_stop_movie(cpu, quicktime, sound);
            if error == PPC_NO_ERR {
                let time_base = quicktime.active_time_base();
                quicktime.callbacks.mark_event(
                    time_base,
                    quicktime::callbacks::Event::Rate { before, after: 0 },
                );
            }
            Some(finish_quicktime_callbacks(
                cpu, memory, quicktime, sound, error, false, None,
            ))
        }
        PpcImportDispatcherTarget::QtMoviesTask => {
            let handles = if cpu.gpr[3] == 0 {
                quicktime.live_movie_handles()
            } else {
                vec![cpu.gpr[3]]
            };
            let mut any_drew = false;
            let mut result_error = PPC_NO_ERR;
            let saved_r3 = cpu.gpr[3];
            for handle in handles {
                cpu.gpr[3] = handle;
                let valid = quicktime.select_movie(handle);
                let before = if valid {
                    quicktime_callback_time(quicktime)
                } else {
                    0
                };
                let playing = valid && quicktime.movie_started;
                let rate_before = if valid {
                    quicktime_callback_rate(quicktime)
                } else {
                    0
                };
                let (error, drew) =
                    ppc_qt_movies_task(cpu, memory, gworlds, current_gworld, quicktime, sound);
                if error != PPC_NO_ERR {
                    if saved_r3 != 0 {
                        result_error = error;
                    }
                    continue;
                }
                any_drew |= drew;
                ppc_qt_mark_drawing_complete(quicktime, drew);
                if playing {
                    let time_base = quicktime.active_time_base();
                    let after = quicktime_callback_time(quicktime);
                    quicktime.callbacks.mark_time_due(
                        time_base,
                        before,
                        after,
                        quicktime.movie_time_scale,
                    );
                    let rate_after = quicktime_callback_rate(quicktime);
                    quicktime.callbacks.mark_event(
                        time_base,
                        quicktime::callbacks::Event::Rate {
                            before: rate_before,
                            after: rate_after,
                        },
                    );
                    if !quicktime.movie_started {
                        quicktime.callbacks.mark_event(
                            time_base,
                            quicktime::callbacks::Event::Extremes {
                                start: false,
                                stop: true,
                            },
                        );
                    }
                }
            }
            cpu.gpr[3] = saved_r3;
            let action = finish_quicktime_callbacks(
                cpu,
                memory,
                quicktime,
                sound,
                result_error,
                false,
                None,
            );
            if any_drew || !matches!(action, PpcImportAction::Return(_)) {
                quicktime.movies_task_work_epoch =
                    quicktime.movies_task_work_epoch.wrapping_add(1);
            }
            Some(action)
        }
        PpcImportDispatcherTarget::QtDisposeMovie => {
            let movie = cpu.gpr[3];
            let valid = quicktime.select_movie(movie);
            let error = if valid {
                PPC_NO_ERR
            } else if movie == quicktime.active_movie_handle() {
                PPC_NO_ERR
            } else {
                PPC_PARAM_ERR
            };
            if valid {
                let time_base = quicktime.active_time_base();
                quicktime
                    .callbacks
                    .mark_event(time_base, quicktime::callbacks::Event::Disposed);
            }
            Some(finish_quicktime_callbacks(
                cpu,
                memory,
                quicktime,
                sound,
                error,
                false,
                (error == PPC_NO_ERR).then_some(movie),
            ))
        }
        PpcImportDispatcherTarget::QtIsMovieDone => {
            let (error, done) = ppc_qt_is_movie_done(cpu, quicktime);
            let _ = ppc_qt_record_error(quicktime, error);
            Some(PpcImportAction::Return(u32::from(done)))
        }
        PpcImportDispatcherTarget::QtGoToBeginningOfMovie => {
            let valid = quicktime.select_movie(cpu.gpr[3]);
            let before = if valid {
                quicktime_callback_time(quicktime)
            } else {
                0
            };
            let error = ppc_qt_go_to_beginning_of_movie(cpu, quicktime, sound);
            if error == PPC_NO_ERR && before != quicktime_callback_time(quicktime) {
                let time_base = quicktime.active_time_base();
                quicktime
                    .callbacks
                    .mark_event(time_base, quicktime::callbacks::Event::Jump);
                quicktime.callbacks.mark_event(
                    time_base,
                    quicktime::callbacks::Event::Extremes {
                        start: true,
                        stop: false,
                    },
                );
            }
            Some(finish_quicktime_callbacks(
                cpu, memory, quicktime, sound, error, true, None,
            ))
        }
        PpcImportDispatcherTarget::QtGoToEndOfMovie => {
            let valid = quicktime.select_movie(cpu.gpr[3]);
            let before = if valid {
                quicktime_callback_time(quicktime)
            } else {
                0
            };
            let error = ppc_qt_go_to_end_of_movie(cpu, quicktime, sound);
            if error == PPC_NO_ERR && before != quicktime_callback_time(quicktime) {
                let time_base = quicktime.active_time_base();
                quicktime
                    .callbacks
                    .mark_event(time_base, quicktime::callbacks::Event::Jump);
                quicktime.callbacks.mark_event(
                    time_base,
                    quicktime::callbacks::Event::Extremes {
                        start: false,
                        stop: true,
                    },
                );
            }
            Some(finish_quicktime_callbacks(
                cpu, memory, quicktime, sound, error, true, None,
            ))
        }
        PpcImportDispatcherTarget::QtGetMovieDuration => {
            let (error, duration) = ppc_qt_get_movie_duration(cpu, quicktime);
            let _ = ppc_qt_record_error(quicktime, error);
            Some(PpcImportAction::Return(duration))
        }
        PpcImportDispatcherTarget::QtLoadMovieIntoRam => {
            let error = ppc_qt_load_movie_into_ram(cpu, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        PpcImportDispatcherTarget::QtCloseMovieFile => {
            let error = ppc_qt_close_movie_file(cpu, quicktime);
            Some(PpcImportAction::Return(ppc_i16_result(
                ppc_qt_record_error(quicktime, error),
            )))
        }
        _ => None,
    }
}

pub(super) fn quicktime_callback_time(quicktime: &PpcQuickTimeState) -> i64 {
    let duration = ppc_qt_movie_duration_value(quicktime);
    i64::try_from(ppc_qt_movie_position_in_scale(quicktime, duration)).unwrap_or(i64::MAX)
}

fn quicktime_callback_rate(quicktime: &PpcQuickTimeState) -> i32 {
    if quicktime.movie_started {
        quicktime.movie_playback_rate
    } else {
        0
    }
}

pub(super) fn quicktime_callback_progress(quicktime: &PpcQuickTimeState) -> (i64, i32, bool) {
    (
        quicktime_callback_time(quicktime),
        quicktime_callback_rate(quicktime),
        quicktime.movie_started,
    )
}

pub(super) fn finish_controller_callbacks(
    action: PpcImportAction,
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    quicktime: &mut PpcQuickTimeState,
    sound: &mut PpcSoundState,
    before: (i64, i32, bool),
    service_drawing: bool,
) -> PpcImportAction {
    if !matches!(action, PpcImportAction::Return(0)) {
        return action;
    }
    let (before_time, before_rate, was_playing) = before;
    let (after_time, after_rate, is_playing) = quicktime_callback_progress(quicktime);
    if service_drawing {
        ppc_qt_mark_drawing_complete(quicktime, was_playing && quicktime.movie_active);
    }
    let time_base = quicktime.active_time_base();
    if was_playing {
        quicktime.callbacks.mark_time_due(
            time_base,
            before_time,
            after_time,
            quicktime.movie_time_scale,
        );
        if !is_playing {
            quicktime.callbacks.mark_event(
                time_base,
                quicktime::callbacks::Event::Extremes {
                    start: false,
                    stop: true,
                },
            );
        }
    }
    quicktime.callbacks.mark_event(
        time_base,
        quicktime::callbacks::Event::Rate {
            before: before_rate,
            after: after_rate,
        },
    );
    finish_quicktime_callbacks(cpu, memory, quicktime, sound, PPC_NO_ERR, false, None)
}

fn finish_quicktime_callbacks(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    quicktime: &mut PpcQuickTimeState,
    sound: &mut PpcSoundState,
    error: i16,
    preserve: bool,
    dispose_movie: Option<u32>,
) -> PpcImportAction {
    ppc_qt_record_error(quicktime, error);
    let result = if preserve {
        cpu.gpr[3]
    } else {
        ppc_i16_result(error)
    };
    let frame = quicktime::callbacks::DeliveryFrame {
        import_pc: cpu.pc,
        final_pc: cpu.lr,
        restore_rtoc: cpu.gpr[2],
        result,
        dispose_movie,
    };
    if error != PPC_NO_ERR {
        return PpcImportAction::Return(result);
    }
    deliver_quicktime_callbacks(cpu, memory, quicktime, sound, frame)
}

/// Completes an import that returns `result`, first entering any QTCallBack
/// procedures that became due (for application-created time bases).
pub(super) fn deliver_ready_callbacks(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    quicktime: &mut PpcQuickTimeState,
    sound: &mut PpcSoundState,
    result: u32,
) -> PpcImportAction {
    let frame = quicktime::callbacks::DeliveryFrame {
        import_pc: cpu.pc,
        final_pc: cpu.lr,
        restore_rtoc: cpu.gpr[2],
        result,
        dispose_movie: None,
    };
    deliver_quicktime_callbacks(cpu, memory, quicktime, sound, frame)
}

fn deliver_quicktime_callbacks(
    cpu: &mut PpcCpu,
    memory: &mut PpcSectionMem,
    quicktime: &mut PpcQuickTimeState,
    sound: &mut PpcSoundState,
    frame: quicktime::callbacks::DeliveryFrame,
) -> PpcImportAction {
    while let Some((address, registration)) = quicktime.callbacks.take_ready() {
        let Some(target) =
            ppc_resolve_callback_target(memory, registration.procedure, registration.rtoc, None)
        else {
            continue;
        };
        if install_powerpc_call_arguments(cpu, memory, &[address, registration.refcon]).is_none() {
            break;
        }
        quicktime
            .callback_frames
            .push(quicktime::callbacks::ContinuationFrame::Delivery(frame));
        return GuestCallEffect::call_guest(
            GuestCallRequest::new(GuestCallTarget {
                isa: GuestIsa::PowerPc,
                entry: target.entry,
                rtoc: target.rtoc,
            }),
            GuestCallContinuation::to_powerpc(
                PPC_GUEST_CALL_RETURN_PC,
                frame.import_pc,
                frame.restore_rtoc,
                PpcNativeReturnGpr3::Set(frame.result),
            ),
        )
        .into_ppc_import_action()
        .unwrap();
    }
    cpu.lr = frame.final_pc;
    cpu.gpr[2] = frame.restore_rtoc;
    if let Some(movie) = frame.dispose_movie {
        quicktime.callbacks.retire_time_base(movie.wrapping_add(0x10));
        let saved = cpu.gpr[3];
        cpu.gpr[3] = movie;
        ppc_qt_dispose_movie(cpu, quicktime, sound);
        cpu.gpr[3] = saved;
    }
    PpcImportAction::Return(frame.result)
}

fn ppc_qt_align_screen_rect(cpu: &mut PpcCpu, memory: &mut PpcSectionMem) -> PpcImportAction {
    // IM:QuickTime (1993), pp. 3-142, 3-146 and 3-155: global rectangle,
    // depth-specific standard alignment, then an optional application callback.
    let rect = cpu.gpr[3];
    let record = cpu.gpr[4];
    if rect == 0 {
        return PpcImportAction::ReturnPreserve;
    }
    if !ppc_memory_can_write_bytes(memory, rect, 8) {
        return PpcImportAction::Halt;
    }
    let callback = if record == 0 {
        None
    } else {
        let Some(callback) = memory
            .read_u32_be(record)
            .and_then(|procedure| ppc_resolve_callback_target(memory, procedure, cpu.gpr[2], None))
        else {
            return PpcImportAction::Halt;
        };
        let Some(refcon) = record
            .checked_add(4)
            .and_then(|address| memory.read_u32_be(address))
        else {
            return PpcImportAction::Halt;
        };
        if memory.read_u32_be(callback.entry).is_none() {
            return PpcImportAction::Halt;
        }
        Some((callback, refcon))
    };
    let Some((top, left, bottom, right)) = ppc_read_rect(memory, rect) else {
        return PpcImportAction::Halt;
    };
    let Some((top, left, bottom, right)) = standard_screen_alignment(memory, (top, left, bottom, right)) else {
        return PpcImportAction::Halt;
    };
    if ppc_write_rect(memory, rect, top, left, bottom, right).is_none() {
        return PpcImportAction::Halt;
    }
    let Some((callback, refcon)) = callback else {
        return PpcImportAction::ReturnPreserve;
    };
    let final_pc = cpu.lr;
    let restore_rtoc = cpu.gpr[2];
    if install_powerpc_call_arguments(cpu, memory, &[rect, refcon]).is_none() {
        return PpcImportAction::Halt;
    }
    GuestCallEffect::call_guest(
        GuestCallRequest::new(GuestCallTarget {
            isa: GuestIsa::PowerPc,
            entry: callback.entry,
            rtoc: callback.rtoc,
        }),
        GuestCallContinuation::to_powerpc(
            PPC_GUEST_CALL_RETURN_PC,
            final_pc,
            restore_rtoc,
            PpcNativeReturnGpr3::Set(rect),
        ),
    )
    .into_ppc_import_action()
    .unwrap_or(PpcImportAction::Halt)
}

pub(super) fn standard_screen_alignment(
    memory: &mut PpcSectionMem,
    (top, left, bottom, right): (i16, i16, i16, i16),
) -> Option<(i16, i16, i16, i16)> {
    // There is one display in the current machine profile. Offscreen worlds
    // are not screens; use the main device's live PixMap, not the current port.
    if top < bottom
        && left < right
        && bottom > 0
        && right > 0
        && i32::from(top) < ppc_main_screen_height() as i32
        && i32::from(left) < ppc_main_screen_width() as i32
    {
        let step: i32 = match memory.read_u16_be(PPC_MAIN_PIXMAP + 32) {
            Some(1 | 2) => 16,
            Some(4) => 8,
            Some(8 | 32) => 4, // The PowerPC profile is of 68040-or-later class.
            Some(16) => 2,
            _ => return None,
        };
        let aligned = (i32::from(left) + step / 2) & !(step - 1);
        let delta = (aligned - i32::from(left)) as i16;
        return Some((top, aligned as i16, bottom, right.wrapping_add(delta)));
    }
    Some((top, left, bottom, right))
}
