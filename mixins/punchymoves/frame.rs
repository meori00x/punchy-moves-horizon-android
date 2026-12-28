// HEAD hook: Game::native_frame(elapsed)
fn punchymoves_frame(game: &mut crate::game::Game<'_>, elapsed: std::time::Duration) {
    let _ = game;
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        let dt = elapsed.as_secs_f32();
        if st.work_timer > 0.0 {
            st.work_timer = (st.work_timer - dt).max(0.0);
        }
        if st.map_timer > 0.0 {
            st.map_timer = (st.map_timer - dt).max(0.0);
        }
        if st.config.dynamic_framing && st.forced_framing.is_none() {
            st.framing = if st.map_timer > 0.0 && st.config.map_view {
                crate::game::punchymoves_state::FramingMode::Map
            } else if st.is_gliding {
                crate::game::punchymoves_state::FramingMode::Elytra
            } else if st.work_timer > 0.0 {
                crate::game::punchymoves_state::FramingMode::CloseWork
            } else {
                crate::game::punchymoves_state::FramingMode::Default
            };
        }
        crate::game::punchymoves_camera::tick_camera(&mut st, dt);
        let anims = st.config.animations_enabled;
        st.animations.tick(dt, anims);
    }
}
