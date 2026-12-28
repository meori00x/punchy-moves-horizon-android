// HEAD hook: Game::native_mouse_button_post(button, pressed, modifiers)
fn punchymoves_mouse(
    game: &mut crate::game::Game<'_>,
    button: i32,
    pressed: bool,
    modifiers: u32,
) {
    let _ = (game, modifiers);
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        if button == 2 {
            st.orbit_dragging = pressed;
        }
    }
}
