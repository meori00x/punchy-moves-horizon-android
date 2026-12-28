// HEAD hook: Game::native_camera_distance(partial, mirrored, entity, distance)
fn punchymoves_camera_distance(
    game: &crate::game::Game<'_>,
    partial: f32,
    mirrored: bool,
    distance: &mut f32,
) {
    let _ = (game, partial, mirrored);
    if let Ok(st) = crate::game::punchymoves_state::state().lock() {
        if st.config.enabled {
            let d = st.current_distance;
            if d.is_finite() && (0.0..=1024.0).contains(&d) {
                *distance = d;
            }
        }
    }
}
