//! Private comparison of five independently supplied ARM9 handoff readings.
//! There is no encoder, guest input or CPU state restoration facility.
use serde::Deserialize;

pub const MAX_BYTES: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Origin {
    Synthetic,
    Simulator,
    Hardware,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    kind: Origin,
    revision: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Reset,
    BeforeEntry,
    BeforeControl,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    EntryPc,
    Cpsr,
    SystemSp,
    Control,
    DataTcm,
}

const ORDER: [Field; 5] = [
    Field::EntryPc,
    Field::Cpsr,
    Field::SystemSp,
    Field::Control,
    Field::DataTcm,
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reading {
    index: usize,
    field: Field,
    value: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    version: u16,
    source: Source,
    phase: Phase,
    line: u16,
    readings: Vec<Reading>,
    complete: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reject {
    TooLarge,
    Truncated,
    Malformed,
    Version,
    Origin,
    Phase,
    Line,
    Count,
    OutOfOrder(usize),
    Missing(usize),
    Alignment,
    InvalidMode,
    Difference { index: usize, field: Field },
}

pub struct Witness {
    source: Source,
    line: u16,
    values: [u32; 5],
}

impl Witness {
    /// Explicit zero is a reading. Missing data, including JSON null, is not.
    pub fn import(raw: &[u8]) -> Result<Self, Reject> {
        if raw.len() > MAX_BYTES {
            return Err(Reject::TooLarge);
        }
        let input: Input = serde_json::from_slice(raw).map_err(|error| {
            if error.is_eof() {
                Reject::Truncated
            } else {
                Reject::Malformed
            }
        })?;
        if input.version != super::VERSION {
            return Err(Reject::Version);
        }
        let label = &input.source.revision;
        if label.is_empty()
            || label.len() > 64
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.+".contains(&b))
        {
            return Err(Reject::Origin);
        }
        if input.phase != Phase::BeforeEntry {
            return Err(Reject::Phase);
        }
        if input.line >= 263 {
            return Err(Reject::Line);
        }
        if !input.complete || input.readings.len() < ORDER.len() {
            return Err(Reject::Truncated);
        }
        if input.readings.len() != ORDER.len() {
            return Err(Reject::Count);
        }
        let mut values = [0; 5];
        for (index, (reading, field)) in input.readings.iter().zip(ORDER).enumerate() {
            if reading.index != index || reading.field != field {
                return Err(Reject::OutOfOrder(index));
            }
            values[index] = reading.value.ok_or(Reject::Missing(index))?;
        }
        if !matches!(values[1] & 31, 0x10..=0x13 | 0x17 | 0x1b | 0x1f) {
            return Err(Reject::InvalidMode);
        }
        if values[0] & if values[1] & 32 == 0 { 3 } else { 1 } != 0 {
            return Err(Reject::Alignment);
        }
        Ok(Self {
            source: input.source,
            line: input.line,
            values,
        })
    }

    /// Origins are deliberately allowed to differ. Report whether they do,
    /// without exposing any source label. This is not authentication.
    pub fn same_source(&self, other: &Self) -> bool {
        self.source.kind == other.source.kind && self.source.revision == other.source.revision
    }

    pub fn compare(&self, other: &Self) -> Result<(), Reject> {
        if self.line != other.line {
            return Err(Reject::Line);
        }
        for (index, field) in ORDER.into_iter().enumerate() {
            if self.values[index] != other.values[index] {
                return Err(Reject::Difference { index, field });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Fixed hand-written input. No values are inferred by a CPU implementation.
    const GOOD: &str = include_str!("witness/synthetic.json");
    const WRONG: &str = include_str!("witness/divergent.json");

    #[test]
    fn first_divergent_reading_is_a_field_not_a_private_value() {
        let a = Witness::import(GOOD.as_bytes()).unwrap();
        let same = Witness::import(GOOD.replace("fixture-1", "fixture-2").as_bytes()).unwrap();
        assert_eq!(a.compare(&same), Ok(()));
        assert!(!a.same_source(&same));
        let b = Witness::import(WRONG.as_bytes()).unwrap();
        assert_eq!(
            a.compare(&b),
            Err(Reject::Difference {
                index: 2,
                field: Field::SystemSp
            })
        );
        let later = Witness::import(GOOD.replace("\"line\":3", "\"line\":4").as_bytes()).unwrap();
        assert_eq!(a.compare(&later), Err(Reject::Line));
    }

    #[test]
    fn no_partial_unknown_or_reordered_input() {
        let bad = |raw: &str| Witness::import(raw.as_bytes()).err().unwrap();
        for boundary in 0..GOOD.trim_end().len() {
            assert!(Witness::import(&GOOD.as_bytes()[..boundary]).is_err());
        }
        assert_eq!(bad(&" ".repeat(MAX_BYTES + 1)), Reject::TooLarge);
        for (old, new, error) in [
            ("before_entry", "reset", Reject::Phase),
            ("before_entry", "before_control", Reject::Phase),
            ("fixture-1", "", Reject::Origin),
            ("fixture-1", "path/name", Reject::Origin),
            ("\"version\":1", "\"version\":2", Reject::Version),
            ("\"line\":3", "\"line\":263", Reject::Line),
            ("\"index\":2", "\"index\":3", Reject::OutOfOrder(2)),
            ("entry_pc", "control", Reject::OutOfOrder(0)),
            ("16384", "16385", Reject::Alignment),
            ("\"value\":31", "\"value\":0", Reject::InvalidMode),
            ("true", "false", Reject::Truncated),
            (",\"value\":0", "", Reject::Missing(3)),
            ("\"value\":0", "\"value\":null", Reject::Missing(3)),
            ("\"value\":0", "\"value\":0,\"value\":0", Reject::Malformed),
            ("65546", "4294967296", Reject::Malformed),
            ("65546", "-1", Reject::Malformed),
            ("65546", "65546,\"extra\":0", Reject::Malformed),
        ] {
            assert_eq!(bad(&GOOD.replace(old, new)), error);
        }
        assert_eq!(bad(&format!("{GOOD}{{}}")), Reject::Malformed);
    }
}
