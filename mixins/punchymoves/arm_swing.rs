// HEAD hook: Game::native_player_arm_swing(player, name, hand)
fn punchymoves_arm_swing(
    game: &mut crate::game::Game<'_>,
    player: u128,
    name: &str,
    hand: &str,
) {
    let _ = (game, player, name, hand);
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        st.work_timer = 1.5;
        if st.config.dynamic_framing && st.forced_framing.is_none() && !st.is_gliding {
            st.framing = crate::game::punchymoves_state::FramingMode::CloseWork;
        }
    }
}
