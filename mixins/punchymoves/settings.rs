// HEAD hook: Game::native_settings(mod_id, buttons)
fn punchymoves_settings(
    game: &mut crate::game::Game<'_>,
    mod_id: &str,
    buttons: &mut Vec<String>,
) {
    let _ = game;
    if mod_id == "punchymoves" {
        if let Ok(st) = crate::game::punchymoves_state::state().lock() {
            let on_off = |v: bool| if v { "ON" } else { "OFF" };
            buttons.push(format!("Punchy! Moves: {}", on_off(st.config.enabled)));
            buttons.push(format!("Orbit Camera: {}", on_off(st.orbit_enabled)));
            buttons.push(format!("Shoulder: {}", st.config.shoulder.label()));
            buttons.push(format!("Distance: {:.1}m", st.config.distance));
            buttons.push(format!("Offset X: {:.2}m", st.config.offset_x));
            buttons.push(format!("Offset Y: {:.2}m", st.config.offset_y));
            buttons.push(format!("FOV Offset: {:+.0}°", st.config.fov_offset));
            buttons.push(format!("Smoothing: {:.0}", st.config.smoothing));
            buttons.push(format!("Dynamic Framing: {}", on_off(st.config.dynamic_framing)));
            buttons.push(format!("Framing Mode: {}", st.framing_label()));
            buttons.push(format!("Map View: {}", on_off(st.config.map_view)));
            buttons.push(format!("Spyglass View: {}", on_off(st.config.spyglass_view)));
            buttons.push(format!("Animations: {}", on_off(st.config.animations_enabled)));
            buttons.push(format!("Emote: {}", st.animations.active_emote.label()));
            buttons.push(format!("Rescan Packs ({})", st.loaded_packs.len()));
        }
    }
}
