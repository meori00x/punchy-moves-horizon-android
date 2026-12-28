// HEAD hook: Game::native_mouse_button_post(button, pressed, modifiers)
// Tracks middle-mouse / drag state for free orbit rotation.
let _ = (game, modifiers);
if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
    if button == 2 {
        st.orbit_dragging = pressed;
    }
}
