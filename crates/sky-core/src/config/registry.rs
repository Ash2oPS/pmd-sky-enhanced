//! Planned options. The existence of an ID does not imply a working game feature.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Boundary {
    Now,
    Scene,
    Reload,
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impact {
    View,
    Assist,
    Pace,
    Observe,
    Dev,
    Content,
    Rules,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Low,
    Medium,
    High,
}

#[derive(Debug)]
pub struct Descriptor {
    pub feature: Feature,
    pub id: &'static str,
    pub enhanced: bool,
    pub earliest: Boundary,
    pub impact: Impact,
    pub cost: Cost,
    pub requires: &'static [Feature],
    pub conflicts: &'static [Feature],
}

macro_rules! options {
    ($($name:ident $id:literal $default:literal $when:ident $kind:ident $cost:ident [$($needs:ident),*] [$($conflicts:ident),*];)*) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
        #[repr(u8)]
        pub enum Feature {
            $(#[serde(rename=$id)] $name,)*
        }
        pub const REGISTRY:&[Descriptor]=&[
            $(Descriptor {
                feature:Feature::$name,id:$id,enhanced:$default,earliest:Boundary::$when,
                impact:Impact::$kind,cost:Cost::$cost,
                requires:&[$(Feature::$needs),*], conflicts:&[$(Feature::$conflicts),*],
            },)*
        ];
        const _: () = assert!(REGISTRY.len()<=u64::BITS as usize);
    };
}

// The mask is process-local. Only stable string identifiers are serialized.
options! {
    Dual "displays.dual" true Scene View Medium [] [];
    Swap "displays.swap" false Scene View Low [Dual] [];
    OriginalLayout "displays.original" false Scene View Low [] [Modern];
    HighRate "displays.120hz" false Scene View High [] [];
    Adaptive "displays.adaptive" true Now View Low [] [];
    Native "graphics.native_size" true Scene View Medium [] [];
    Widescreen "graphics.widescreen" false Scene View High [Native] [];
    PixelArt "graphics.pixel_perfect" true Now View Low [] [];
    Camera "graphics.camera" false Scene View Low [] [];
    Movement "graphics.smooth_motion" false Scene View Low [] [];
    Animation "graphics.smooth_animation" false Scene View Medium [] [];
    Transitions "graphics.transitions" true Scene View Low [] [];
    Lights "graphics.lights" false Scene View High [] [];
    Shadows "graphics.shadows" false Scene View High [Lights] [];
    ContactShadows "graphics.contact_shadows" false Scene View Medium [] [];
    Weather "graphics.weather" false Scene View Medium [] [];
    Particles "graphics.particles" false Scene View Medium [] [];
    Parallax "graphics.parallax" false Scene View Medium [] [];
    Depth "graphics.depth" false Scene View Medium [] [];
    Post "graphics.post" false Scene View High [] [];
    Textures "graphics.packs" false Reload View High [] [];
    Font "ui.font" true Reload View Medium [] [];
    Modern "ui.modern" true Scene Assist Medium [] [OriginalLayout];
    Inventory "ui.inventory" true Scene Assist Medium [Modern] [];
    Map "ui.map" true Scene Assist Medium [Modern] [];
    Moves "controls.moves" true Now Assist Low [] [];
    Rumble "controls.rumble" false Now Assist Low [] [];
    Remap "controls.remap" true Now Assist Low [] [];
    TextSpeed "qol.text_speed" true Now Assist Low [] [];
    Skip "qol.skip" false Scene Assist Medium [] [];
    FastForward "time.fast_forward" true Now Assist High [] [];
    Pitch "audio.preserve_pitch" false Scene Assist High [FastForward] [MuteFast];
    MuteFast "audio.mute_fast" false Now Assist Low [FastForward] [Pitch];
    Achievements "progress.achievements" true Reload Observe Low [] [];
    Notifications "progress.notifications" true Now Observe Low [Achievements] [];
    Completion "progress.completion" true Reload Observe Medium [] [];
    Statistics "progress.statistics" true Reload Observe Low [] [];
    Challenges "progress.challenges" false Reload Observe Low [Statistics] [];
    Replay "progress.replay" false Reload Observe Medium [] [];
    Resume "storage.smart_resume" true Now Assist Low [] [];
    Preload "cache.preload" false Scene View Medium [] [];
    WarmShaders "cache.warm_shaders" false Scene View Medium [] [];
    Meter "debug.metrics" false Now Dev Low [] [];
    Inspector "debug.inspector" false Restart Dev Medium [] [];
    Mods "mods.profiles" false Reload Content Medium [] [];
    Themes "mods.themes" false Reload View Low [Modern,Mods] [];
    Shaders "mods.shaders" false Reload View High [Mods] [];
    Balance "rules.balance" false Reload Rules Low [Mods] [];
    Difficulty "rules.difficulty" false Reload Rules Low [] [];
    Experience "rules.experience" false Reload Rules Low [] [];
    Randomizer "rules.randomizer" false Reload Rules Medium [] [];
    Nuzlocke "rules.nuzlocke" false Reload Rules Low [] [];
    CustomRules "rules.custom" false Reload Rules Medium [] [];
    Realtime "dungeon.realtime" false Now Pace Low [] [];
    Portraits "graphics.portraits" false Now View Medium [] [FillPortraits];
    FillPortraits "graphics.fill_portraits" false Now View Medium [] [Portraits];
    Sprites "graphics.sprites" false Now View High [] [];
}

impl Feature {
    pub fn descriptor(self) -> &'static Descriptor {
        &REGISTRY[self as usize]
    }
    pub(super) const fn bit(self) -> u64 {
        1u64 << self as u8
    }
}
