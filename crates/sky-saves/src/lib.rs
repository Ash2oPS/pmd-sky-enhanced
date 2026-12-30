//! Byte-preserving EEPROM transport. A recognized container does not establish
//! the game, region, progress, or validity of any internal game record.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

mod integrity;
mod store;
#[cfg(test)]
mod test_support;
pub use integrity::{ChecksumProfile, ChecksumReport, RegionChecksum};
pub use store::automatic::Automatic;
pub use store::directory::{Branch, Directory, DirectoryLock, Inspection, SlotDetails};
pub use store::{Slot, StoreError};

pub const EEPROM_BYTES: usize = 128 * 1024;
const DSV_TEXT: &[u8; 82] =
    b"|<--Snip above here to create a raw sav by excluding this DeSmuME savedata footer:";
const DSV_COOKIE: &[u8; 16] = b"|-DESMUME SAVE-|";
const FOOTER_BYTES: usize = DSV_TEXT.len() + 6 * 4 + DSV_COOKIE.len();

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Raw,
    DsvV0,
    DsvV0Padded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatError {
    UnsupportedLength,
    UnsupportedContainer,
    InvalidFooter,
    AmbiguousPadding,
    Uninitialized,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "save format error: {self:?}")
    }
}

impl std::error::Error for FormatError {}

/// An immutable original container and its non-destructive raw view.
pub struct SaveImage {
    bytes: Vec<u8>,
    format: Format,
    origin_context: Option<[u8; 32]>,
}

impl SaveImage {
    /// Accept only bounded raw images or the supported subset of DSV v0.
    /// Never read a file in full before enforcing an input size limit.
    pub fn parse(bytes: &[u8]) -> Result<Self, FormatError> {
        let format = Self::detect(bytes)?;
        Ok(Self {
            bytes: bytes.to_owned(),
            format,
            origin_context: None,
        })
    }

    fn detect(bytes: &[u8]) -> Result<Format, FormatError> {
        if bytes.starts_with(b"#RZIPv")
            || bytes.starts_with(b"NocashGbaBackupMediaSavDataFile")
            || bytes.starts_with(b"MELN")
            || bytes.starts_with(b"DeSmuME SState")
            || (bytes.len() == EEPROM_BYTES && bytes.ends_with(DSV_COOKIE))
        {
            return Err(FormatError::UnsupportedContainer);
        }
        let format = match bytes.len() {
            EEPROM_BYTES => Format::Raw,
            n if n == EEPROM_BYTES + FOOTER_BYTES => Format::DsvV0,
            n if n == 2 * EEPROM_BYTES + FOOTER_BYTES => Format::DsvV0Padded,
            _ => return Err(FormatError::UnsupportedLength),
        };
        if format != Format::Raw {
            validate_footer(bytes)?;
        }
        let raw = &bytes[..EEPROM_BYTES];
        if (raw[0] == 0 || raw[0] == 0xff) && raw.iter().all(|&b| b == raw[0]) {
            return Err(FormatError::Uninitialized);
        }
        Ok(format)
    }

    pub fn format(&self) -> Format {
        self.format
    }

    /// Exactly 128 KiB for the base European cartridge profile.
    pub fn raw(&self) -> &[u8] {
        &self.bytes[..EEPROM_BYTES]
    }

    /// Identical to the input, including all recognized container metadata.
    pub fn original(&self) -> &[u8] {
        &self.bytes
    }
}

fn validate_footer(bytes: &[u8]) -> Result<(), FormatError> {
    let payload_len = bytes.len() - FOOTER_BYTES;
    let footer = &bytes[payload_len..];
    if !footer.starts_with(DSV_TEXT) || !footer.ends_with(DSV_COOKIE) {
        return Err(FormatError::InvalidFooter);
    }
    let mut fields = [0_u32; 6];
    for (field, &word) in fields
        .iter_mut()
        .zip(footer[DSV_TEXT.len()..].as_chunks::<4>().0)
    {
        *field = u32::from_le_bytes(word);
    }
    let [written, padded, chip, address_bytes, capacity, version] = fields;
    if version != 0
        || padded as usize != payload_len
        || written == 0
        || written > padded
        || chip > 13
        || address_bytes != 3
        || capacity != padded
    {
        return Err(FormatError::InvalidFooter);
    }
    if bytes[EEPROM_BYTES..payload_len].iter().any(|&b| b != 0xff) {
        return Err(FormatError::AmbiguousPadding);
    }
    Ok(())
}
