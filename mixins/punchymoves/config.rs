//! Punchy! Moves configuration for Horizon-Android.
//!
//! Pure std implementation with zero external crate dependencies so the mixin
//! compiles cleanly regardless of Horizon's Cargo feature set.

use std::fs;
use std::path::PathBuf;

/// Camera shoulder alignment in third person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShoulderSide {
    Right,
    Center,
    Left,
}

impl ShoulderSide {
    pub fn next(self) -> Self {
        match self {
            Self::Right => Self::Center,
            Self::Center => Self::Left,
            Self::Left => Self::Right,
        }
    }

    pub fn sign(self) -> f32 {
        match self {
            Self::Right => 1.0,
            Self::Center => 0.0,
            Self::Left => -1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Center => "Center",
            Self::Left => "Left",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Center => "center",
            Self::Left => "left",
        }
    }

    fn from_str(s: &str) -> Self {
        match s {
            "center" => Self::Center,
            "left" => Self::Left,
            _ => Self::Right,
        }
    }
}

/// Complete user-tunable settings for Punchy! Moves.
#[derive(Debug, Clone)]
pub struct Config {
    pub enabled: bool,
    /// Horizontal camera offset in blocks (applied along the camera's right vector).
    pub offset_x: f32,
    /// Vertical camera offset in blocks.
    pub offset_y: f32,
    /// Forward/backward camera offset in blocks.
    pub offset_z: f32,
    /// Base third-person camera distance in blocks.
    pub distance: f32,
    /// Additive FOV adjustment in degrees when in third person.
    pub fov_offset: f32,
    /// Additional pitch bias in degrees.
    pub pitch_bias: f32,
    /// Additional yaw bias in degrees.
    pub yaw_bias: f32,
    /// Over-the-shoulder alignment.
    pub shoulder: ShoulderSide,
    /// Exponential smoothing speed (higher = snappier).
    pub smoothing: f32,
    /// Smoothly adjust camera framing while climbing, flying with Elytra, or working close.
    pub dynamic_framing: bool,
    /// Dedicated overhead camera angle when holding/viewing a map.
    pub map_view: bool,
    /// Smooth cut to scope view when raising a spyglass.
    pub spyglass_view: bool,
    /// Dampen camera shake during third-person movement.
    pub shake_damping: f32,
    /// Allow resource-pack-driven character animations & emotes.
    pub animations_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            offset_x: 0.65,
            offset_y: 0.35,
            offset_z: 0.0,
            distance: 3.6,
            fov_offset: 0.0,
            pitch_bias: 0.0,
            yaw_bias: 0.0,
            shoulder: ShoulderSide::Right,
            smoothing: 10.0,
            dynamic_framing: true,
            map_view: true,
            spyglass_view: true,
            shake_damping: 0.5,
            animations_enabled: true,
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        PathBuf::from("config").join("punchymoves.cfg")
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(text) = fs::read_to_string(Self::config_path()) else {
            return cfg;
        };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "enabled" => cfg.enabled = val == "true",
                "offset_x" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.offset_x = n.clamp(-2.5, 2.5);
                    }
                }
                "offset_y" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.offset_y = n.clamp(-1.5, 2.5);
                    }
                }
                "offset_z" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.offset_z = n.clamp(-2.0, 2.0);
                    }
                }
                "distance" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.distance = n.clamp(1.0, 12.0);
                    }
                }
                "fov_offset" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.fov_offset = n.clamp(-25.0, 35.0);
                    }
                }
                "pitch_bias" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.pitch_bias = n.clamp(-25.0, 25.0);
                    }
                }
                "yaw_bias" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.yaw_bias = n.clamp(-25.0, 25.0);
                    }
                }
                "shoulder" => cfg.shoulder = ShoulderSide::from_str(val),
                "smoothing" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.smoothing = n.clamp(1.0, 30.0);
                    }
                }
                "dynamic_framing" => cfg.dynamic_framing = val == "true",
                "map_view" => cfg.map_view = val == "true",
                "spyglass_view" => cfg.spyglass_view = val == "true",
                "shake_damping" => {
                    if let Ok(n) = val.parse::<f32>() {
                        cfg.shake_damping = n.clamp(0.0, 1.0);
                    }
                }
                "animations_enabled" => cfg.animations_enabled = val == "true",
                _ => {}
            }
        }
        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = format!(
            "# Punchy! Moves configuration for Horizon-Android\n\
enabled={}\n\
offset_x={:.2}\n\
offset_y={:.2}\n\
offset_z={:.2}\n\
distance={:.2}\n\
fov_offset={:.1}\n\
pitch_bias={:.1}\n\
yaw_bias={:.1}\n\
shoulder={}\n\
smoothing={:.1}\n\
dynamic_framing={}\n\
map_view={}\n\
spyglass_view={}\n\
shake_damping={:.2}\n\
animations_enabled={}\n",
            self.enabled,
            self.offset_x,
            self.offset_y,
            self.offset_z,
            self.distance,
            self.fov_offset,
            self.pitch_bias,
            self.yaw_bias,
            self.shoulder.as_str(),
            self.smoothing,
            self.dynamic_framing,
            self.map_view,
            self.spyglass_view,
            self.shake_damping,
            self.animations_enabled,
        );
        let _ = fs::write(path, content);
    }

    pub fn cycle_distance(&mut self) {
        self.distance = match self.distance {
            d if d < 2.2 => 2.5,
            d if d < 3.4 => 3.6,
            d if d < 4.8 => 5.0,
            d if d < 6.8 => 7.0,
            _ => 2.0,
        };
    }

    pub fn cycle_fov_offset(&mut self) {
        self.fov_offset = match self.fov_offset {
            f if f < -4.0 => 0.0,
            f if f < 4.0 => 5.0,
            f if f < 9.0 => 10.0,
            f if f < 14.0 => 15.0,
            _ => -5.0,
        };
    }

    pub fn cycle_smoothing(&mut self) {
        self.smoothing = match self.smoothing {
            s if s < 5.0 => 6.0,
            s if s < 9.0 => 10.0,
            s if s < 15.0 => 16.0,
            s if s < 22.0 => 24.0,
            _ => 4.0,
        };
    }

    pub fn cycle_offset_x(&mut self) {
        self.offset_x = if self.offset_x < 0.25 {
            0.35
        } else if self.offset_x < 0.60 {
            0.65
        } else if self.offset_x < 0.95 {
            1.0
        } else if self.offset_x < 1.35 {
            1.4
        } else {
            0.0
        };
    }

    pub fn cycle_offset_y(&mut self) {
        self.offset_y = if self.offset_y < 0.0 {
            0.0
        } else if self.offset_y < 0.30 {
            0.35
        } else if self.offset_y < 0.65 {
            0.70
        } else if self.offset_y < 1.05 {
            1.10
        } else {
            -0.2
        };
    }
}
