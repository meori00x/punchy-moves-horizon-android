// HEAD hook: Game::native_key(key, pressed)
fn punchymoves_key(game: &mut crate::game::Game<'_>, key: &str, pressed: bool) {
    let _ = game;
    if pressed {
        if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
            match key {
                "key.punchymoves.orbit" | "o" | "O" => {
                    st.orbit_enabled = !st.orbit_enabled;
                    if !st.orbit_enabled {
                        st.orbit_yaw = 0.0;
                        st.orbit_pitch = 0.0;
                    }
                }
                "key.punchymoves.shoulder" | "j" | "J" => {
                    st.config.shoulder = st.config.shoulder.next();
                    st.config.save();
                }
                "key.punchymoves.emote" | "b" | "B" => {
                    st.animations.cycle_emote();
                }
                "[" if st.orbit_enabled => {
                    st.orbit_yaw -= 15.0;
                }
                "]" if st.orbit_enabled => {
                    st.orbit_yaw += 15.0;
                }
                "key.punchymoves.reset" | "r" | "R" => {
                    st.orbit_enabled = false;
                    st.orbit_dragging = false;
                    st.orbit_yaw = 0.0;
                    st.orbit_pitch = 0.0;
                    st.forced_framing = None;
                    st.framing = crate::game::punchymoves_state::FramingMode::Default;
                }
                _ => {}
            }
        }
    }
}
