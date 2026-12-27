//! Versioned, side-effect-free settings. Planning and application are separate.
//! A consumer must first prepare the required resources, content and slot context.
mod registry;
use crate::clock::Speed;
pub use registry::{Boundary, Cost, Descriptor, Feature, Impact, REGISTRY};
use serde::{Deserialize, Serialize};

const MAX_JSON: usize = 16 * 1024;
const SCHEMA: u8 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    #[default]
    Vanilla,
    Enhanced,
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextPace {
    #[default]
    Original,
    Slow,
    Normal,
    Fast,
    VeryFast,
    Instant,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    #[default]
    Hold,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    pub text: TextPace,
    pub fast: Speed,
    pub cap: Speed,
    pub trigger: Trigger,
    pub vibration_percent: u8,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            text: TextPace::Original,
            fast: Speed::Double,
            cap: Speed::Double,
            trigger: Trigger::Hold,
            vibration_percent: 50,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    pub feature: Feature,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    preset: Preset,
    #[serde(default)]
    switches: Vec<Switch>,
    #[serde(default)]
    options: Options,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    BadDocument,
    UnsupportedVersion,
    TooLarge,
    PresetOverride,
    Duplicate(Feature),
    Missing(Feature, Feature),
    Conflict(Feature, Feature),
    PrivateTool(Feature),
    BadParameter,
    SlotLocked,
    TooEarly(Boundary),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Player,
    Developer,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Config {
    preset: Preset,
    mask: u64,
    options: Options,
}

impl Config {
    pub fn preset(preset: Preset) -> Self {
        let mut result = Self {
            preset,
            ..Self::default()
        };
        if preset == Preset::Enhanced {
            for d in REGISTRY.iter().filter(|d| d.enhanced) {
                result.mask |= d.feature.bit();
            }
        }
        result
    }
    pub fn enabled(self, feature: Feature) -> bool {
        self.mask & feature.bit() != 0
    }
    pub fn profile(self) -> Preset {
        self.preset
    }
    pub fn options(self) -> Options {
        self.options
    }
    pub fn speed(self, active: bool) -> Speed {
        if active && self.enabled(Feature::FastForward) {
            self.options.fast
        } else {
            Speed::Normal
        }
    }
    pub fn text(self) -> TextPace {
        if self.enabled(Feature::TextSpeed) {
            self.options.text
        } else {
            TextPace::Original
        }
    }
    pub fn parse(bytes: &[u8], audience: Audience) -> Result<Self, ConfigError> {
        if bytes.len() > MAX_JSON {
            return Err(ConfigError::TooLarge);
        }
        let doc: Document = serde_json::from_slice(bytes).map_err(|_| ConfigError::BadDocument)?;
        if doc.version != SCHEMA {
            return Err(ConfigError::UnsupportedVersion);
        }
        if doc.preset != Preset::Custom
            && (!doc.switches.is_empty() || doc.options != Options::default())
        {
            return Err(ConfigError::PresetOverride);
        }
        if doc.options.fast.halves() > doc.options.cap.halves()
            || doc.options.vibration_percent > 100
        {
            return Err(ConfigError::BadParameter);
        }
        let mut result = Self::preset(doc.preset);
        result.options = doc.options;
        let mut seen = 0;
        for change in doc.switches {
            let flag = change.feature.bit();
            if seen & flag != 0 {
                return Err(ConfigError::Duplicate(change.feature));
            }
            seen |= flag;
            if change.enabled {
                result.mask |= flag;
            } else {
                result.mask &= !flag;
            }
        }
        result.validate(audience)?;
        Ok(result)
    }

    fn validate(self, audience: Audience) -> Result<(), ConfigError> {
        for d in REGISTRY.iter().filter(|d| self.enabled(d.feature)) {
            if d.impact == Impact::Dev && audience == Audience::Player {
                return Err(ConfigError::PrivateTool(d.feature));
            }
            for &need in d.requires {
                if !self.enabled(need) {
                    return Err(ConfigError::Missing(d.feature, need));
                }
            }
            for &other in d.conflicts {
                if self.enabled(other) {
                    return Err(ConfigError::Conflict(d.feature, other));
                }
            }
        }
        Ok(())
    }

    pub fn export(self) -> Result<Vec<u8>, ConfigError> {
        let switches = REGISTRY
            .iter()
            .filter(|d| self.preset == Preset::Custom && self.enabled(d.feature))
            .map(|d| Switch {
                feature: d.feature,
                enabled: true,
            })
            .collect();
        let data = serde_json::to_vec(&Document {
            version: SCHEMA,
            preset: self.preset,
            switches,
            options: self.options,
        })
        .map_err(|_| ConfigError::BadDocument)?;
        if data.len() > MAX_JSON {
            return Err(ConfigError::TooLarge);
        }
        Ok(data)
    }

    pub fn boundary(self, next: Self, slot_bound: bool) -> Result<Boundary, ConfigError> {
        let changed = self.mask ^ next.mask;
        let mut required = Boundary::Now;
        for d in REGISTRY.iter().filter(|d| changed & d.feature.bit() != 0) {
            if slot_bound && matches!(d.impact, Impact::Content | Impact::Rules) {
                return Err(ConfigError::SlotLocked);
            }
            required = required.max(d.earliest);
        }
        Ok(required)
    }

    /// The caller owns the safe point. No partial feature set is ever published.
    pub fn apply(
        &mut self,
        next: Self,
        slot_bound: bool,
        at: Boundary,
        audience: Audience,
    ) -> Result<(), ConfigError> {
        next.validate(audience)?;
        let need = self.boundary(next, slot_bound)?;
        if at < need {
            return Err(ConfigError::TooEarly(need));
        }
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
