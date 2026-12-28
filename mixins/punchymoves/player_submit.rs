// HEAD hook: Game::native_player_submit(player, who, draw, drawn)
fn punchymoves_player_submit(
    player: &crate::game::native_hooks::NativeMobRender<'_>,
    who: &crate::game::native_hooks::NativePlayerRender<'_>,
    draw: &mut crate::game::native_hooks::BlockEntityDraw,
    drawn: &mut bool,
) {
    let _ = (player, who, draw, drawn);
}
