// HEAD hook: Game::native_mods(mods)
fn punchymoves_listed(mods: &mut Vec<crate::game::native_hooks::NativeMod>) {
    mods.push(crate::game::native_hooks::NativeMod {
        id: "punchymoves".into(),
        title: "Punchy! Moves 1.0.0".into(),
        description: "Custom third-person camera, orbit mode, dynamic framing, and emotes.".into(),
        keys: Vec::new(),
    });
}
