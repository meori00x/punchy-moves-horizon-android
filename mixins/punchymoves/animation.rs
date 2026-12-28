//! Clean-room animation & emote runtime for Punchy! Moves on Horizon-Android.
//!
//! Ships with no bundled copyrighted animations: packs supply JSON manifests
//! under `assets/<namespace>/punchymoves/animations/`. Built-in procedural
//! emote slots provide timing & playback state out of the box.

/// Built-in emote slots that resource packs can override.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmoteSlot {
    None,
    Wave,
    Dance,
    Sit,
    Salute,
    Clap,
}

impl EmoteSlot {
    pub const ALL: [EmoteSlot; 6] = [
        Self::None,
        Self::Wave,
        Self::Dance,
        Self::Sit,
        Self::Salute,
        Self::Clap,
    ];

    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Wave,
            Self::Wave => Self::Dance,
            Self::Dance => Self::Sit,
            Self::Sit => Self::Salute,
            Self::Salute => Self::Clap,
            Self::Clap => Self::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Wave => "Wave",
            Self::Dance => "Dance",
            Self::Sit => "Sit",
            Self::Salute => "Salute",
            Self::Clap => "Clap",
        }
    }
}

/// Tracks the currently playing emote and its elapsed playback time.
#[derive(Debug, Clone)]
pub struct AnimationPlayer {
    pub active_emote: EmoteSlot,
    pub emote_time: f32,
}

impl AnimationPlayer {
    pub fn new() -> Self {
        Self {
            active_emote: EmoteSlot::None,
            emote_time: 0.0,
        }
    }

    pub fn play(&mut self, emote: EmoteSlot) {
        self.active_emote = emote;
        self.emote_time = 0.0;
    }

    pub fn cycle_emote(&mut self) -> EmoteSlot {
        let next = self.active_emote.next();
        self.play(next);
        next
    }

    pub fn tick(&mut self, dt: f32, enabled: bool) {
        if !enabled || self.active_emote == EmoteSlot::None {
            return;
        }
        self.emote_time += dt.clamp(0.0, 0.25);
    }

    /// Returns a normalized procedural bob/swing weight for the active emote.
    pub fn procedural_weight(&self) -> f32 {
        match self.active_emote {
            EmoteSlot::None => 0.0,
            EmoteSlot::Wave => (self.emote_time * 6.0).sin() * 0.65,
            EmoteSlot::Dance => (self.emote_time * 5.2).sin().abs(),
            EmoteSlot::Sit => 1.0,
            EmoteSlot::Salute => (self.emote_time * 4.0).min(1.0),
            EmoteSlot::Clap => (self.emote_time * 8.0).sin().abs(),
        }
    }
}
