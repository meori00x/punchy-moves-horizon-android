//! Camera math for Punchy! Moves: smoothing, shoulder offset, orbit camera,
//! dynamic framing modes, map overhead view, and spyglass scope cut.

use crate::game::punchymoves_state::{FramingMode, PunchyState};

/// Frame-rate-independent exponential smoothing factor in `0.0..=1.0`.
#[inline]
pub fn smooth_alpha(speed: f32, dt: f32) -> f32 {
    let clamped_dt = dt.clamp(0.0, 0.25);
    1.0 - (-speed.max(0.1) * clamped_dt).exp()
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Target `(offset_xyz, distance, fov_offset)` for the active framing mode.
pub fn target_framing(state: &PunchyState) -> ([f32; 3], f32, f32) {
    let cfg = &state.config;
    let base_x = cfg.offset_x * cfg.shoulder.sign();
    let base_y = cfg.offset_y;
    let base_z = cfg.offset_z;
    let base_d = cfg.distance;
    let base_fov = cfg.fov_offset;

    if !cfg.dynamic_framing {
        return ([base_x, base_y, base_z], base_d, base_fov);
    }

    match state.framing {
        FramingMode::Default => ([base_x, base_y, base_z], base_d, base_fov),
        FramingMode::Elytra => ([0.0, base_y + 0.45, base_z], base_d + 2.2, base_fov + 8.0),
        FramingMode::Climbing => ([base_x * 0.5, base_y + 0.65, base_z], base_d + 0.6, base_fov),
        FramingMode::CloseWork => ([base_x * 0.85, base_y + 0.15, base_z], (base_d - 0.8).max(1.6), base_fov - 2.0),
        FramingMode::Map => ([0.0, 0.95, 0.0], 1.65, base_fov - 6.0),
        FramingMode::Spyglass => ([0.0, 0.0, 0.0], 0.0, -45.0),
    }
}

/// Advances camera smoothing by `dt` seconds.
pub fn tick_camera(state: &mut PunchyState, dt: f32) {
    state.last_dt = dt.clamp(0.0, 0.25);
    let alpha = smooth_alpha(state.config.smoothing, state.last_dt);
    let (target_off, target_dist, target_fov) = target_framing(state);

    for i in 0..3 {
        state.current_offset[i] = lerp(state.current_offset[i], target_off[i], alpha);
    }
    state.current_distance = lerp(state.current_distance, target_dist, alpha);
    state.current_fov_offset = lerp(state.current_fov_offset, target_fov, alpha);
}

/// Applies shoulder offset, bias, and orbit rotation to the camera pose.
pub fn apply_pose(
    state: &PunchyState,
    position: &mut [f64; 3],
    yaw: &mut f32,
    pitch: &mut f32,
) {
    if !state.config.enabled {
        return;
    }

    if state.orbit_enabled {
        *yaw += state.orbit_yaw;
        *pitch = (*pitch + state.orbit_pitch).clamp(-89.0, 89.0);
    } else {
        *yaw += state.config.yaw_bias;
        *pitch = (*pitch + state.config.pitch_bias).clamp(-89.0, 89.0);
    }

    if state.framing == FramingMode::Spyglass && state.config.spyglass_view {
        return;
    }

    let rad = (*yaw).to_radians();
    // Minecraft yaw=0 faces +Z; right vector is (-cos(yaw), 0, -sin(yaw)).
    let right_x = -rad.cos() as f64;
    let right_z = -rad.sin() as f64;
    let fwd_x = -rad.sin() as f64;
    let fwd_z = rad.cos() as f64;

    let [ox, oy, oz] = state.current_offset;
    position[0] += right_x * ox as f64 + fwd_x * oz as f64;
    position[1] += oy as f64;
    position[2] += right_z * ox as f64 + fwd_z * oz as f64;

    if state.framing == FramingMode::Map && state.config.map_view {
        *pitch = (*pitch).max(48.0);
    }
}
