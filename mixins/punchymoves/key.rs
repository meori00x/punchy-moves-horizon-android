// HEAD hook: Game::native_key(key, pressed)
if pressed {
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        match key {
            // Toggle orbit camera (Alt+O / O)
            "key.punchymoves.orbit" | "o" | "O" => {
                st.orbit_enabled = !st.orbit_enabled;
                if !st.orbit_enabled {
                    st.orbit_yaw = 0.0;
                    st.orbit_pitch = 0.0;
                }
            }
            // Swap shoulder alignment (Right -> Center -> Left)
            "key.punchymoves.shoulder" | "j" | "J" => {
                st.config.shoulder = st.config.shoulder.next();
                st.config.save();
            }
            // Cycle emote slot
            "key.punchymoves.emote" | "b" | "B" => {
                st.animations.cycle_emote();
            }
            // Quick orbit rotation steps when orbit camera is active
            "[" if st.orbit_enabled => {
                st.orbit_yaw -= 15.0;
            }
            "]" if st.orbit_enabled => {
                st.orbit_yaw += 15.0;
            }
            // Reset orbit & framing back to defaults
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
