// HEAD hook: Game::native_player_render_listened(listened)
// Opt in to third-person player render notifications when animations are enabled.
if let Ok(st) = crate::game::punchymoves_state::state().lock() {
    if st.config.enabled && st.config.animations_enabled {
        *listened = true;
    }
}
