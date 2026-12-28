// HEAD hook: Game::native_entity_toggle_glide(player, name, gliding)
// Automatically enters/exits Elytra framing when the player starts/stops gliding.
let _ = (game, player, name);
if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
    st.is_gliding = gliding;
    if st.config.dynamic_framing && st.forced_framing.is_none() {
        st.framing = if gliding {
            crate::game::punchymoves_state::FramingMode::Elytra
        } else {
            crate::game::punchymoves_state::FramingMode::Default
        };
    }
}
