//! Shared runtime state for Punchy! Moves.

use std::sync::{Mutex, OnceLock};

use crate::game::punchymoves_animation::AnimationPlayer;
use crate::game::punchymoves_config::Config;
use crate::game::punchymoves_pack_loader::{scan_animation_manifests, LoadedAnimation};

/// Current dynamic framing context inferred from player movement or held item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramingMode {
    Default,
    Elytra,
    Climbing,
    CloseWork,
    Map,
    Spyglass,
}

impl FramingMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Elytra => "Elytra",
            Self::Climbing => "Climbing",
            Self::CloseWork => "Close Work",
            Self::Map => "Map View",
            Self::Spyglass => "Spyglass",
        }
    }
}

/// Mutable runtime state guarded by a process-wide mutex.
pub struct PunchyState {
    pub config: Config,
    pub orbit_enabled: bool,
    pub orbit_dragging: bool,
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    pub framing: FramingMode,
    pub forced_framing: Option<FramingMode>,
    pub is_gliding: bool,
    pub work_timer: f32,
    pub map_timer: f32,
    pub current_offset: [f32; 3],
    pub current_distance: f32,
    pub current_fov_offset: f32,
    pub last_dt: f32,
    pub animations: AnimationPlayer,
    pub loaded_packs: Vec<LoadedAnimation>,
}

impl PunchyState {
    fn new() -> Self {
        let config = Config::load();
        let current_distance = config.distance;
        let current_offset = [
            config.offset_x * config.shoulder.sign(),
            config.offset_y,
            config.offset_z,
        ];
        Self {
            config,
            orbit_enabled: false,
            orbit_dragging: false,
            orbit_yaw: 0.0,
            orbit_pitch: 0.0,
            framing: FramingMode::Default,
            forced_framing: None,
            is_gliding: false,
            work_timer: 0.0,
            map_timer: 0.0,
            current_offset,
            current_distance,
            current_fov_offset: 0.0,
            last_dt: 1.0 / 60.0,
            animations: AnimationPlayer::new(),
            loaded_packs: scan_animation_manifests(),
        }
    }

    pub fn rescan_packs(&mut self) {
        self.loaded_packs = scan_animation_manifests();
    }

    pub fn cycle_framing_mode(&mut self) {
        self.forced_framing = match self.forced_framing {
            None => Some(FramingMode::Elytra),
            Some(FramingMode::Elytra) => Some(FramingMode::Climbing),
            Some(FramingMode::Climbing) => Some(FramingMode::CloseWork),
            Some(FramingMode::CloseWork) => Some(FramingMode::Map),
            Some(FramingMode::Map) => Some(FramingMode::Spyglass),
            Some(FramingMode::Spyglass) | Some(FramingMode::Default) => None,
        };
        self.framing = self.forced_framing.unwrap_or(FramingMode::Default);
    }

    pub fn framing_label(&self) -> &'static str {
        match self.forced_framing {
            None => "Auto",
            Some(mode) => mode.label(),
        }
    }
}

pub fn state() -> &'static Mutex<PunchyState> {
    static STATE: OnceLock<Mutex<PunchyState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(PunchyState::new()))
}
