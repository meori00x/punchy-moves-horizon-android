# Punchy! Moves for Horizon-Android

A clean-room Rust native mod (`.hnmod` / `horizon-mixins` bundle) rewriting **Punchy! Moves** for [**Horizon-Android**](https://github.com/GoyDevv/Horizon-Android) (Minecraft: Java Edition 26.3 in Rust).

> **Note:** Original Punchy! Moves is licensed ARR, so this repository is an independent clean-room implementation inspired by its public feature set. No copyrighted code, textures, or animation packs are included.

## Features

- **Custom Third-Person Camera**: Adjustable X/Y/Z offset, distance, FOV offset, pitch/yaw bias, and shoulder alignment (`Right` / `Center` / `Left`).
- **Orbit Camera**: Toggle orbit mode (`O` or in-game settings) and rotate around your character (`[` / `]`) without turning their body.
- **Dynamic Framing**: Exponential frame-rate-independent smoothing with framing profiles for `Elytra`, `Climbing`, `Close Work`, `Map View`, and `Spyglass`.
- **Camera Shake Damping**: Configurable intensity damping in third person.
- **Emotes & Animation Runtime**: Procedural emote slots (`Wave`, `Dance`, `Sit`, `Salute`, `Clap`) ready for resource-pack animation manifests.
- **In-Game Settings Menu**: Appears under **Options → Mods → Punchy! Moves** with persistent config saved to `config/punchymoves.cfg`.

## Controls

| Key | Action |
|-----|--------|
| `O` | Toggle Orbit Camera |
| `[` / `]` | Rotate Orbit Yaw -15° / +15° |
| `J` | Cycle Shoulder Alignment (`Right` → `Center` → `Left`) |
| `B` | Cycle Active Emote |

## Compatibility

- Target game: **Minecraft: Java Edition 26.3** (`Horizon-Android`)
- Mod format: **Horizon Native Mod** (`horizon-native.json` schema `1`, `horizon-mixins`)
- Hook API: **`NATIVE_HOOKS_API` 415** (uses only stable `native_hooks.rs` hook points)

## Package as `.hnmod`

```bash
chmod +x tools/pack_hnmod.sh
./tools/pack_hnmod.sh
```

This creates `punchymoves.hnmod` containing `horizon-native.json` and `mixins/punchymoves/`.

## Resource Packs (Fluid & Foolish)

This mod does **not** bundle copyrighted animation packs. To use **Fluid & Foolish** (or your own custom packs):

1. Download **Fluid & Foolish** from [Modrinth](https://modrinth.com/resourcepack/fluid-foolish).
2. Copy the pack (`.zip` or extracted folder) into your Horizon-Android `resourcepacks/` folder (or drop custom `*.json` manifests into `config/punchymoves/animations/`).
3. In-game, open **Options → Mods → Punchy! Moves** and tap **Rescan Packs** to detect the manifests.

## Install on Horizon-Android

1. Copy `punchymoves.hnmod` to your Android device.
2. Open it with **Horizon-Android** (imports into `horizon-native-mods/`).
3. In the launcher's **Mods** page, tap **Compile** to build it through Horizon's native mod build service.
4. Restart Horizon when the download completes.
5. Configure everything under **Options → Mods → Punchy! Moves**.

## Project Layout

```text
horizon-native.json                  # Horizon native mod manifest
mixins/punchymoves/
├── horizon-mixin.toml               # horizon-mixins module & hook declarations
├── config.rs                        # Persistent config & shoulder presets
├── state.rs                         # Global runtime state & framing modes
├── camera.rs                        # Smoothing, offset, orbit & framing math
├── animation.rs                     # Emote slots & playback state
├── frame.rs                         # native_frame hook
├── key.rs                           # native_key hook
├── camera_pose.rs                   # native_camera_pose hook
├── camera_distance.rs               # native_camera_distance hook
├── compute_fov.rs                   # native_compute_fov hook
├── camera_shake.rs                  # native_camera_shake hook
├── mods_list.rs                     # native_mods hook
├── settings.rs                      # native_settings hook
└── settings_click.rs                # native_settings_click hook
tools/pack_hnmod.sh                  # Builds punchymoves.hnmod archive
```
