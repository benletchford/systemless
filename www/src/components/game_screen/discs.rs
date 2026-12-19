use super::*;

#[derive(Default, Clone)]
pub(super) struct DiscPanelState {
    // The game owns this state. Switching tabs replaces the file input,
    // while booting a new game replaces the entire state.
    session: Arc<()>,
    pub mounted: Vec<(i16, String)>,
    pub pending: bool,
    pub error: String,
}

#[component]
pub(super) fn DiscPanel(
    machine: Rc<RefCell<Option<RuntimeHandle>>>,
    ready: RwSignal<bool>,
    state: RwSignal<DiscPanelState>,
) -> impl IntoView {
    let insert_machine = machine.clone();
    let disabled = move || !ready.get() || state.with(|s| s.pending);
    view! {
        <div class="save-panel">
            <label>"Insert a read-only disc image "
                <input type="file" disabled=disabled
                    on:change=move |event| insert_disc(event, &insert_machine, state)/>
            </label>
            <div role="status">{move || state.with(|s| {
                if s.pending { "Updating discs…".into() } else { s.error.clone() }
            })}</div>
            <div on:click=move |event| remove_disc(event, &machine, state)>
                {move || state.with(|s| s.mounted.clone()).into_iter().map(|(reference, name)| {
                    view! {
                        <div class="save-file">
                            <span class="save-file__name">{name.clone()}</span>
                            <button type="button" class="save-file__action" disabled=disabled
                                data-disc-reference=reference.to_string()
                                aria-label=format!("Remove {name}")>"Remove"</button>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

fn insert_disc(
    event: Event,
    machine: &RefCell<Option<RuntimeHandle>>,
    state: RwSignal<DiscPanelState>,
) {
    let Some(input) = event
        .target()
        .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
    else {
        return;
    };
    let Some(file) = input.files().and_then(|files| files.item(0)) else {
        return;
    };
    let Some(runtime) = machine.borrow().clone() else {
        return;
    };
    input.set_value("");
    if let Err(error) = crate::discs::check_image_size(file.size()) {
        disc_error(state, error);
        return;
    }
    begin_disc_change(state);
    let session = state.with_untracked(|s| s.session.clone());
    spawn_local(async move {
        let buffer = JsFuture::from(file.array_buffer()).await;
        if !current_disc_session(state, &session) {
            return;
        }
        let result = buffer
            .map_err(js_value_string)
            .and_then(|buffer| match runtime {
                RuntimeHandle::Local(machine) => {
                    let mut machine = machine.borrow_mut();
                    machine.insert_disc(crate::discs::copy_image(&Uint8Array::new(&buffer))?)?;
                    update_discs(&mut machine, state, true);
                    Ok(())
                }
                RuntimeHandle::Worker(worker) => worker.insert_disc(buffer),
            });
        if let Err(error) = result {
            disc_error(state, error);
        }
    });
}

fn current_disc_session(state: RwSignal<DiscPanelState>, session: &Arc<()>) -> bool {
    state.try_with_untracked(|s| Arc::ptr_eq(&s.session, session)) == Some(true)
}

fn remove_disc(
    event: MouseEvent,
    machine: &RefCell<Option<RuntimeHandle>>,
    state: RwSignal<DiscPanelState>,
) {
    let reference = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .and_then(|button| button.get_attribute("data-disc-reference"))
        .and_then(|id| id.parse().ok());
    let Some(reference) = reference else { return };
    let Some(runtime) = machine.borrow().clone() else {
        return;
    };
    begin_disc_change(state);
    let result = match runtime {
        RuntimeHandle::Local(machine) => {
            let mut machine = machine.borrow_mut();
            let result = machine.remove_disc(reference);
            update_discs(&mut machine, state, true);
            result
        }
        RuntimeHandle::Worker(worker) => worker.remove_disc(reference),
    };
    if let Err(error) = result {
        disc_error(state, error);
    }
}

fn begin_disc_change(state: RwSignal<DiscPanelState>) {
    state.update(|s| {
        s.pending = true;
        s.error.clear();
    });
}

pub(super) fn update_discs(
    machine: &mut Machine,
    state: RwSignal<DiscPanelState>,
    completed: bool,
) {
    let changes = machine.take_disc_changes();
    if changes.is_some() || completed {
        state.try_update(|s| {
            if let Some(discs) = changes {
                s.mounted = discs.to_vec();
            }
            if completed {
                s.pending = false;
            }
        });
    }
}

pub(super) fn disc_error(state: RwSignal<DiscPanelState>, error: String) {
    state.try_update(|s| {
        s.pending = false;
        s.error = error;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disc_read_survives_panel_cleanup_but_not_game_replacement_or_disposal() {
        let game = Owner::new();
        let state = game.with(|| RwSignal::new(DiscPanelState::default()));
        let panel = game.with(Owner::new);
        let session = panel.with(|| {
            begin_disc_change(state);
            state.with_untracked(|s| s.session.clone())
        });
        panel.cleanup();
        assert!(current_disc_session(state, &session));
        disc_error(state, "read failed".into());
        assert!(!state.get_untracked().pending);

        state.set(DiscPanelState::default());
        begin_disc_change(state);
        assert!(!current_disc_session(state, &session));
        let replacement = state.with_untracked(|s| s.session.clone());
        assert!(current_disc_session(state, &replacement));
        game.cleanup();
        assert!(!current_disc_session(state, &replacement));
    }
}
