// HEAD hook: Game::native_player_map_filled(player, name, map_id)
fn punchymoves_map_filled(
    game: &mut crate::game::Game<'_>,
    player: u128,
    name: &str,
    map_id: i32,
) {
    let _ = (game, player, name, map_id);
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        if st.config.map_view {
            st.map_timer = 3.0;
            if st.config.dynamic_framing && st.forced_framing.is_none() {
                st.framing = crate::game::punchymoves_state::FramingMode::Map;
            }
        }
    }
}
