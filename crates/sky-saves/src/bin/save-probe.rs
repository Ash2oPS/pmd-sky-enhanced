//! Offline smoke probe. Deliberately accepts no path or external save data.
#![forbid(unsafe_code)]

use sky_saves::{EEPROM_BYTES, SaveImage, Slot, StoreError};
use std::env;
use std::time::Instant;

const CONTEXT: [u8; 32] = [0x42; 32];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if env::args_os().len() != 1 {
        return Err("save-probe accepts no arguments".into());
    }
    let temp = tempfile::Builder::new()
        .prefix("sky-saves-")
        .tempdir()
        .map_err(StoreError::from)?;
    let first = SaveImage::parse(&vec![0x51; EEPROM_BYTES])?;
    let second = SaveImage::parse(&vec![0x52; EEPROM_BYTES])?;
    let mut slot = Slot::open(temp.path(), "a", "demo", CONTEXT)?;
    if !matches!(
        Slot::open(temp.path(), "a", "demo", CONTEXT),
        Err(StoreError::Busy)
    ) {
        return Err("second writer was not excluded".into());
    }
    let start = Instant::now();
    let generation = slot.commit(&first)?;
    let initial_us = start.elapsed().as_micros();
    let start = Instant::now();
    slot.commit(&second)?;
    let update_us = start.elapsed().as_micros();
    if slot.latest()?.raw() != second.raw() || slot.load(generation)?.raw() != first.raw() {
        return Err("synthetic update damaged prior generation".into());
    }
    let mut other = Slot::open(temp.path(), "b", "demo", CONTEXT)?;
    other.commit(&second)?;
    let start = Instant::now();
    slot.restore(generation)?;
    let restore_us = start.elapsed().as_micros();
    drop(slot);
    let reopened = Slot::open(temp.path(), "a", "demo", CONTEXT)?;
    if reopened.latest()?.original() != first.original()
        || reopened.history()? != [3, 2, 1]
        || other.latest()?.original() != second.original()
    {
        return Err("synthetic restore or profile isolation failed".into());
    }
    drop((other, reopened));
    temp.close().map_err(StoreError::from)?;
    println!(
        "synthetic_raw_bytes={EEPROM_BYTES} generations=3 profiles=2 lock=ok restore=ok \
         initial_us={initial_us} update_us={update_us} restore_us={restore_us}"
    );
    Ok(())
}
