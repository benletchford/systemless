use systemless::systems::macintosh::loader::ppc::PpcLoadedApp;

fn read_public_qd3d_fields(app: &PpcLoadedApp) -> usize {
    app.q3_objects.len()
        + app.q3_object_refs.len()
        + (app.next_q3_object as usize)
        + (app.q3_error_state.last_error as usize)
        + (app.q3_lifecycle.initialized_depth as usize)
        + app.q3_memory_storages.len()
        + std::mem::size_of_val(&app.q3_gpu_texture_cache)
        + app.q3_files.len()
        + app.q3_group_memberships.len()
        + app.q3_file_groups.len()
        + app.q3_views.len()
        + app.q3_submissions.len()
        + app.q3_view_transforms.len()
        + app.q3_submission_transforms.len()
        + app.q3_view_materials.len()
        + app.q3_submission_materials.len()
        + app.q3_submission_lights.len()
        + app.q3_view_state_stack.len()
        + app.q3_completed_frames.len()
        + app.q3_retained_frames.len()
        + app.q3_state_only_completed_frame_batches.len()
        + app.q3_fog_styles.len()
        + std::mem::size_of_val(&app.q3_immediate_trimeshes)
        + app.q3_attributes.len()
        + app.q3_shader_uv_transforms.len()
        + app.q3_shader_boundaries.len()
        + app.q3_mipmap_textures.len()
        + app.q3_texture_shaders.len()
        + app.q3_renderer_preferences.len()
        + app.q3_draw_contexts.len()
        + app.q3_trimeshes.len()
        + app.q3_styles.len()
        + app.q3_cameras.len()
        + app.q3_lights.len()
        + usize::from(app.q3_present_pacing.enabled)
}

#[test]
fn ppc_loaded_app_keeps_public_qd3d_fields() {
    let probe: fn(&PpcLoadedApp) -> usize = read_public_qd3d_fields;
    assert_ne!(probe as usize, 0);
}
