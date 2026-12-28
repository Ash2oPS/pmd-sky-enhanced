//! ARM7 serial peripherals. The firmware is a sparse, data-only DS Lite profile.

const USER_BASE: usize = 0x3fe00;
const SETTINGS_LEN: usize = 0x70;
const IMAGE_MASK: usize = 0x3ffff;
const JEDEC: [u8; 3] = [0x20, 0x50, 0x12];

enum Flash {
    Idle,
    Enable(bool),
    Write {
        mode: u8,
        addr: usize,
        received: usize,
    },
    Id(usize),
    Status,
    Address {
        fast: bool,
        bytes: u8,
        value: usize,
    },
    Dummy(usize),
    Read(usize),
    Ignore,
}

pub(super) struct Devices {
    selected: Option<u8>,
    flash: Flash,
    settings: [u8; SETTINGS_LEN],
    user_pages: Box<[u8]>,
    writable: bool,
    pending: [u8; 256],
    busy: u32,
    target: usize,
    power: [u8; 5],
    power_index: Option<u8>,
    touch: Option<(u8, u8)>,
    conversion: u16,
}

impl Devices {
    pub(super) fn new() -> Self {
        let settings = user_record();
        let mut user_pages = vec![0xff; 0x10000].into_boxed_slice();
        for i in [0, 1] {
            let base = 0xfe00 + i * 256;
            user_pages[base..base + 0x70].copy_from_slice(&settings);
            user_pages[base + 0x70..base + 0x72].copy_from_slice(&(i as u16).to_le_bytes());
            user_pages[base + 0x72..base + 0x74].copy_from_slice(&crc16(&settings).to_le_bytes());
        }
        Self {
            selected: None,
            flash: Flash::Idle,
            user_pages,
            writable: false,
            pending: [0; 256],
            busy: 0,
            target: 0,
            settings,
            power: [0x0d, 0, 0, 1, 0x43],
            power_index: None,
            touch: None,
            conversion: 0,
        }
    }

    pub(super) fn user_settings(&self) -> &[u8] {
        &self.settings
    }

    // Test only. Change the language in both fresh firmware records and
    // the direct boot copy. Preserve brightness, boot mode and calibration.
    #[cfg(test)]
    pub(super) fn select_eu_language(&mut self, language: u8) {
        assert!((1..=5).contains(&language));
        self.settings[0x64] = self.settings[0x64] & !7 | language;
        let checksum = crc16(&self.settings).to_le_bytes();
        for base in [0xfe00, 0xff00] {
            self.user_pages[base..base + SETTINGS_LEN].copy_from_slice(&self.settings);
            self.user_pages[base + 0x72..base + 0x74].copy_from_slice(&checksum);
        }
    }

    pub(super) fn set_touch(&mut self, point: Option<(u8, u8)>) {
        self.touch = point.filter(|&(_, y)| y < 192);
    }

    pub(super) fn deselect(&mut self) {
        match self.flash {
            Flash::Enable(x) => self.writable = x,
            Flash::Write {
                mode,
                addr,
                received,
            } if self.writable => {
                self.writable = false;
                if (0x30000..=IMAGE_MASK).contains(&addr) && (4..=259).contains(&received) {
                    self.target = addr & 0xff00;
                    self.busy = if mode == 0x0a { 368654 } else { 40217 };
                }
            }
            _ => {}
        }
        self.selected = None;
        self.power_index = None;
        self.flash = Flash::Idle;
        self.conversion = 0;
    }

    pub(super) fn advance(&mut self, n: u32) {
        if self.busy != 0 {
            self.busy = self.busy.saturating_sub(n);
            if self.busy == 0 {
                self.user_pages[self.target..self.target + 256].copy_from_slice(&self.pending);
            }
        }
    }

    pub(super) fn exchange(&mut self, chip: u8, data: u8) -> u8 {
        if self.selected != Some(chip) {
            self.deselect();
            self.selected = Some(chip);
        }
        match chip {
            0 => self.power_byte(data),
            1 => self.flash_byte(data),
            2 => self.touch_byte(data),
            _ => 0xff,
        }
    }

    fn power_byte(&mut self, data: u8) -> u8 {
        let Some(command) = self.power_index else {
            self.power_index = Some(data);
            return 0;
        };
        // DS Lite mirrors 5..=7 onto 4, then repeats the 8-register window.
        let index = usize::from((command & 7).min(4));
        if command & 0x80 != 0 {
            self.power[index]
        } else {
            // Fixed healthy battery on internal power. No host power operations.
            let mask = [0x7d, 0, 1, 3, 7][index];
            self.power[index] = (self.power[index] & !mask) | (data & mask);
            0
        }
    }

    fn flash_byte(&mut self, data: u8) -> u8 {
        match &mut self.flash {
            Flash::Idle => {
                self.flash = match data {
                    0x05 => Flash::Status,
                    _ if self.busy != 0 => Flash::Ignore,
                    0x9f => Flash::Id(0),
                    0x06 | 0x04 => Flash::Enable(data == 6),
                    0x02 | 0x0a if self.writable => Flash::Write {
                        mode: data,
                        addr: 0,
                        received: 0,
                    },
                    0x03 | 0x0b => Flash::Address {
                        fast: data == 0x0b,
                        bytes: 0,
                        value: 0,
                    },
                    _ => Flash::Ignore,
                };
            }
            Flash::Id(index) => {
                let Some(&byte) = JEDEC.get(*index) else {
                    return 0xff;
                };
                *index += 1;
                return byte;
            }
            Flash::Enable(_) => self.flash = Flash::Ignore,
            Flash::Status => return (u8::from(self.writable) << 1) | u8::from(self.busy != 0),
            Flash::Write {
                mode,
                addr,
                received,
            } => {
                if *received < 3 {
                    *addr = (*addr << 8) | usize::from(data);
                    if *received == 2 {
                        let at = *addr & 0xff00;
                        self.pending.copy_from_slice(&self.user_pages[at..at + 256]);
                    }
                } else if *received < 259 {
                    let at = (*addr + *received - 3) & 0xff;
                    if *mode == 2 {
                        self.pending[at] &= data;
                    } else {
                        self.pending[at] = data;
                    }
                }
                *received = received.saturating_add(1);
            }
            Flash::Address { fast, bytes, value } => {
                *value = (*value << 8) | usize::from(data);
                *bytes += 1;
                if *bytes == 3 {
                    let address = *value & IMAGE_MASK;
                    self.flash = if *fast {
                        Flash::Dummy(address)
                    } else {
                        Flash::Read(address)
                    };
                }
            }
            Flash::Dummy(address) => self.flash = Flash::Read(*address),
            Flash::Read(cursor) => {
                let address = *cursor;
                *cursor = (address + 1) & IMAGE_MASK;
                return self.firmware_at(address);
            }
            Flash::Ignore => {}
        }
        0xff
    }

    fn firmware_at(&self, address: usize) -> u8 {
        match address {
            0x14 => 0,
            0x15 => 0x20, // 256 KiB
            0x1d => 0x20, // DS Lite
            0x20 => (USER_BASE / 8) as u8,
            0x21 => ((USER_BASE / 8) >> 8) as u8,
            0x30000.. => self.user_pages[address & 0xffff],
            _ => 0xff,
        }
    }

    fn touch_byte(&mut self, data: u8) -> u8 {
        // A new conversion can start while the previous sample's low bits leave DOUT.
        let reply = (self.conversion >> 8) as u8;
        self.conversion <<= 8;
        if data & 0x80 != 0 {
            let adc = match (data >> 4) & 7 {
                0 => 0x2f0, // Reference temperature
                1 => self.touch.map_or(0xfff, |(_, y)| adc_y(y)),
                2 => 0, // Ground
                3 => self.touch.map_or(0, |_| 0x500),
                4 => self.touch.map_or(0xfff, |_| 0x900),
                5 => self.touch.map_or(0, |(x, _)| adc_x(x)),
                6 => 0x800, // Silent microphone
                _ => 0x360,
            };
            let mask = if data & 8 == 0 { 0xfff } else { 0xff0 };
            // One dummy bit, 12 (or 8) data bits MSB first, then padding.
            self.conversion = (adc & mask) << 3;
        }
        reply
    }
}

fn adc_x(x: u8) -> u16 {
    256 + 14 * u16::from(x)
}

fn adc_y(y: u8) -> u16 {
    176 + 19 * u16::from(y)
}

fn user_record() -> [u8; SETTINGS_LEN] {
    let mut bytes = [0; SETTINGS_LEN];
    bytes[0] = 5;
    bytes[2..5].copy_from_slice(&[1, 1, 1]);
    let name = "Joueur";
    for (index, unit) in name.encode_utf16().enumerate() {
        let offset = 6 + 2 * index;
        bytes[offset..offset + 2].copy_from_slice(&unit.to_le_bytes());
    }
    bytes[0x1a] = name.encode_utf16().count() as u8;
    // Firmware pixel coordinates are one-based. ADC inputs are zero-based.
    for (offset, x, y) in [(0x58, 32, 32), (0x5e, 224, 160)] {
        bytes[offset..offset + 2].copy_from_slice(&adc_x(x - 1).to_le_bytes());
        bytes[offset + 2..offset + 4].copy_from_slice(&adc_y(y - 1).to_le_bytes());
        bytes[offset + 4] = x;
        bytes[offset + 5] = y;
    }
    // Initialized settings, direct boot, full brightness, French.
    bytes[0x64..0x66].copy_from_slice(&0xec72_u16.to_le_bytes());
    bytes
}

// Non-cryptographic NTR settings checksum, initial value 0xffff.
fn crc16(data: &[u8]) -> u16 {
    let mut value = 0xffff;
    for &byte in data {
        value ^= u16::from(byte);
        for _ in 0..8 {
            value = (value >> 1) ^ if value & 1 != 0 { 0xa001 } else { 0 };
        }
    }
    value
}
