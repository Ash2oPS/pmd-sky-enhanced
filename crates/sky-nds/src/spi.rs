//! Byte-level serial devices for the NTR bus.
//!
//! The bus owns access rights, shift timing, register latches and interrupts.
//! Memory programming and calendar time advance on the shared bus clock.

#[path = "spi/backup.rs"]
mod backup;
#[path = "spi/devices.rs"]
mod devices;
#[path = "spi/rtc.rs"]
mod rtc;

const BUS_HZ: u32 = 33_513_982;
const ENABLE: u16 = 1 << 15;
const SERIAL_SLOT: u16 = 1 << 13;
const HOLD_MAIN: u16 = 1 << 11;
const HOLD_SLOT: u16 = 1 << 6;

/// State belongs to a single machine and a single cartridge.
pub struct Spi {
    devices: devices::Devices,
    backup: backup::Eeprom,
    rtc: rtc::Rtc,
}

impl Default for Spi {
    fn default() -> Self {
        Self::new()
    }
}

impl Spi {
    /// Start with an erased 1-Mbit cartridge, synthetic French settings and a fixed RTC.
    pub fn new() -> Self {
        Self {
            devices: devices::Devices::new(),
            backup: backup::Eeprom::new(),
            rtc: rtc::Rtc::new(),
        }
    }

    /// Accept only a raw image while the cartridge is idle. No format inference.
    /// Use the post-load revision as the baseline for subsequent dirty checks.
    pub fn load_save(&mut self, data: &[u8]) -> bool {
        self.backup.load(data)
    }

    /// Return the completed memory image, excluding any in-flight programming cycle.
    pub fn save(&self) -> &[u8] {
        self.backup.image()
    }

    /// Count image changes, including imports. This is not a game-level save marker.
    pub fn revision(&self) -> u64 {
        self.backup.revision()
    }

    pub fn backup_idle(&self) -> bool {
        self.backup.idle()
    }

    /// Last completed write, including a write which left the bytes unchanged.
    pub fn last_write(&self) -> Option<(usize, usize)> {
        self.backup.last_write()
    }

    /// The 112 user bytes to place at 0x027FFC80 during direct boot.
    pub fn user_settings(&self) -> &[u8] {
        self.devices.user_settings()
    }

    #[cfg(test)]
    pub(crate) fn select_eu_language(&mut self, language: u8) {
        self.devices.select_eu_language(language);
    }

    /// Native lower-screen coordinates, zero-based. The bus also updates EXTKEYIN.
    pub fn set_touch(&mut self, point: Option<(u8, u8)>) {
        self.devices.set_touch(point);
    }

    /// Clock one ARM7 SPIDATA byte. Sample HOLD on the byte, not on SPICNT writes.
    pub fn transfer(&mut self, control: u16, data: u8) -> u8 {
        if control & ENABLE == 0 {
            self.deselect(false);
            return 0;
        }
        let reply = self.devices.exchange(((control >> 8) & 3) as u8, data);
        if control & HOLD_MAIN == 0 {
            self.deselect(false);
        }
        reply
    }

    /// Clock one cartridge AUXSPIDATA byte in serial mode.
    pub fn backup(&mut self, control: u16, data: u8) -> u8 {
        if control & (ENABLE | SERIAL_SLOT) != ENABLE | SERIAL_SLOT {
            self.deselect(true);
            return 0;
        }
        let reply = self.backup.exchange(data);
        if control & HOLD_SLOT == 0 {
            self.deselect(true);
        }
        reply
    }

    /// Raise the physical chip-select line on a disable or device switch.
    /// A complete EEPROM write starts programming on this edge.
    pub fn deselect(&mut self, backup: bool) {
        if backup {
            self.backup.deselect();
        } else {
            self.devices.deselect();
        }
    }

    pub fn rtc_read(&self) -> u16 {
        self.rtc.read()
    }

    pub fn rtc_write(&mut self, value: u16) {
        self.rtc.write(value);
    }

    /// Call once per elapsed interval of the shared 33,513,982 Hz bus clock.
    #[inline]
    pub fn advance(&mut self, bus_cycles: u32) {
        self.backup.advance(bus_cycles);
        self.devices.advance(bus_cycles);
        self.rtc.advance(bus_cycles);
    }
}

#[cfg(test)]
#[path = "spi/tests.rs"]
mod tests;
