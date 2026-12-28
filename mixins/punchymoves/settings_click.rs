// HEAD hook: Game::native_settings_click(mod_id, button)
fn punchymoves_settings_click(game: &mut crate::game::Game<'_>, mod_id: &str, button: usize) {
    let _ = game;
    if mod_id == "punchymoves" {
        if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
            match button {
                0 => st.config.enabled = !st.config.enabled,
                1 => {
                    st.orbit_enabled = !st.orbit_enabled;
                    if !st.orbit_enabled {
                        st.orbit_yaw = 0.0;
                        st.orbit_pitch = 0.0;
                    }
                }
                2 => st.config.shoulder = st.config.shoulder.next(),
                3 => st.config.cycle_distance(),
                4 => st.config.cycle_offset_x(),
                5 => st.config.cycle_offset_y(),
                6 => st.config.cycle_fov_offset(),
                7 => st.config.cycle_smoothing(),
                8 => st.config.dynamic_framing = !st.config.dynamic_framing,
                9 => st.cycle_framing_mode(),
                10 => st.config.map_view = !st.config.map_view,
                11 => st.config.spyglass_view = !st.config.spyglass_view,
                12 => st.config.animations_enabled = !st.config.animations_enabled,
                13 => {
                    st.animations.cycle_emote();
                }
                14 => st.rescan_packs(),
                _ => {}
            }
            st.config.save();
        }
    }
}
