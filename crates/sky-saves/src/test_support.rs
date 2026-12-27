use crate::{DSV_COOKIE, DSV_TEXT, EEPROM_BYTES};

pub(crate) fn dsv(fill: u8, padded: usize) -> Vec<u8> {
    let mut bytes = vec![fill; EEPROM_BYTES];
    bytes.resize(padded, 0xff);
    bytes.extend_from_slice(DSV_TEXT);
    for field in [131_072_u32, padded as u32, 5, 3, padded as u32, 0] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(DSV_COOKIE);
    bytes
}
