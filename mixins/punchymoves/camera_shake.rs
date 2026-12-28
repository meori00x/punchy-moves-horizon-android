// HEAD hook: Game::native_camera_shake(partial, shake)
fn punchymoves_camera_shake(shake: &mut crate::game::native_hooks::NativeShake) {
    if let Ok(st) = crate::game::punchymoves_state::state().lock() {
        if st.config.enabled && st.config.shake_damping > 0.0 {
            let scale = (1.0 - st.config.shake_damping).clamp(0.0, 1.0);
            shake.pitch *= scale;
            shake.yaw *= scale;
            shake.roll *= scale;
            for axis in &mut shake.offset {
                *axis *= scale;
            }
        }
    }
}
