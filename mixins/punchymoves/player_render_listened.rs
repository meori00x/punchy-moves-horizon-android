// HEAD hook: Game::native_player_render_listened(listened)
fn punchymoves_player_render_listened(listened: &mut bool) {
    if let Ok(st) = crate::game::punchymoves_state::state().lock() {
        if st.config.enabled && st.config.animations_enabled {
            *listened = true;
        }
    }
}
