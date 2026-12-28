// HEAD hook: Game::native_player_submit(player, who, draw, drawn)
// Clean-room hook point for custom character animation / emote submission.
// Leaves `*drawn = false` so Horizon keeps drawing the vanilla player model
// until a pack-backed 3D mesh/rig renderer is supplied.
let _ = (player, who, draw, drawn);
