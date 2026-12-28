// HEAD hook: Game::native_camera_pose(partial, position, yaw, pitch)
fn punchymoves_camera_pose(
    game: &crate::game::Game<'_>,
    partial: f32,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    let _ = (game, partial);
    if let Ok(st) = crate::game::punchymoves_state::state().lock() {
        crate::game::punchymoves_camera::apply_pose(&st, position, yaw, pitch);
    }
}
