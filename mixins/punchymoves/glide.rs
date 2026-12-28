// HEAD hook: Game::native_entity_toggle_glide(player, name, gliding)
fn punchymoves_glide(
    game: &mut crate::game::Game<'_>,
    player: u128,
    name: &str,
    gliding: bool,
) {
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
}
