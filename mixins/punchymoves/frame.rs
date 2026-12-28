// HEAD hook: Game::native_frame(elapsed)
if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
    let dt = elapsed.as_secs_f32();
    crate::game::punchymoves_camera::tick_camera(&mut st, dt);
    let anims = st.config.animations_enabled;
    st.animations.tick(dt, anims);
}
