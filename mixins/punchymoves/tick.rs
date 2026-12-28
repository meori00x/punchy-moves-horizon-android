// HEAD hook: Game::native_client_tick_pre()
fn punchymoves_tick(game: &mut crate::game::Game<'_>) {
    let _ = game;
    if let Ok(mut st) = crate::game::punchymoves_state::state().lock() {
        if !st.config.dynamic_framing {
            st.framing = crate::game::punchymoves_state::FramingMode::Default;
        } else if let Some(forced) = st.forced_framing {
            st.framing = forced;
        }
    }
}
