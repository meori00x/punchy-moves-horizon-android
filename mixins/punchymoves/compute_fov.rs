// HEAD hook: Game::native_compute_fov(partial, camera, degrees)
let _ = (game, partial);
if let Ok(st) = crate::game::punchymoves_state::state().lock() {
    if st.config.enabled {
        let next = (*degrees + st.current_fov_offset).clamp(10.0, 140.0);
        if next.is_finite() {
            *degrees = next;
        }
    }
}
