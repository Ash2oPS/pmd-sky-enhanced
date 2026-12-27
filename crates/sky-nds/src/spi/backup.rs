//! 1-Mbit serial EEPROM profile. Address bytes arrive most significant first.
//! No file, slot, container or game-save semantics live in this device.

use super::BUS_HZ;

const SIZE: usize = 128 * 1024;
const PAGE: usize = 256;
// Conservative M95M01 model, not a measured cartridge latency.
const WRITE_CYCLES: u32 = BUS_HZ.div_ceil(200);
const WIP: u8 = 1;
const WEL: u8 = 2;
const PROTECTION: u8 = 0x8c;

#[derive(Default)]
enum Frame {
    #[default]
    Idle,
    Enable(bool),
    Status,
    SetProtection(Option<u8>),
    Address {
        write: bool,
        bytes: u8,
        value: usize,
    },
    Read(usize),
    Write {
        start: usize,
        len: usize,
    },
    InvalidWrite,
    Ignore,
}

#[derive(Default)]
enum Pending {
    #[default]
    None,
    Protection(u8),
    Page {
        start: usize,
        len: usize,
    },
}

pub(super) struct Eeprom {
    bytes: Box<[u8]>,
    revision: u64,
    status: u8,
    frame: Frame,
    buffer: [u8; PAGE],
    pending: Pending,
    cycles_left: u32,
    last_write: Option<(usize, usize)>,
}

impl Eeprom {
    pub(super) fn new() -> Self {
        Self {
            bytes: vec![0xff; SIZE].into_boxed_slice(),
            revision: 0,
            status: 0,
            frame: Frame::Idle,
            buffer: [0; PAGE],
            pending: Pending::None,
            cycles_left: 0,
            last_write: None,
        }
    }

    pub(super) fn image(&self) -> &[u8] {
        &self.bytes
    }

    pub(super) fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn last_write(&self) -> Option<(usize, usize)> {
        self.last_write
    }

    pub(super) fn idle(&self) -> bool {
        self.cycles_left == 0 && self.status & (WIP | WEL) == 0 && matches!(self.frame, Frame::Idle)
    }

    pub(super) fn load(&mut self, data: &[u8]) -> bool {
        if data.len() != SIZE
            || !matches!(self.frame, Frame::Idle)
            || self.status & (WIP | WEL) != 0
        {
            return false;
        }
        if data != self.image() {
            self.bytes.copy_from_slice(data);
            self.revision = self.revision.wrapping_add(1);
        }
        self.status = 0;
        self.last_write = None;
        true
    }

    pub(super) fn exchange(&mut self, data: u8) -> u8 {
        match &mut self.frame {
            Frame::Idle => {
                self.frame = match data {
                    0x05 => Frame::Status,
                    _ if self.cycles_left != 0 => Frame::Ignore,
                    0x06 => Frame::Enable(true),
                    0x04 => Frame::Enable(false),
                    0x01 if self.status & WEL != 0 => Frame::SetProtection(None),
                    0x02 if self.status & WEL == 0 => Frame::Ignore,
                    0x02 | 0x03 => Frame::Address {
                        write: data == 0x02,
                        bytes: 0,
                        value: 0,
                    },
                    // Includes RDID. This EEPROM has no JEDEC ID.
                    _ => Frame::Ignore,
                };
            }
            Frame::Enable(_) => self.frame = Frame::Ignore,
            Frame::Status => return self.status,
            Frame::SetProtection(value) => {
                if value.is_some() {
                    self.frame = Frame::InvalidWrite;
                } else {
                    *value = Some(data & PROTECTION);
                }
            }
            Frame::Address {
                write,
                bytes,
                value,
            } => {
                *value = (*value << 8) | usize::from(data);
                *bytes += 1;
                if *bytes == 3 {
                    let start = *value;
                    // Unlike real parts with don't-care high bits, never alias an
                    // unknown address into a valid image on the user's behalf.
                    self.frame = if *write {
                        if start < self.writable_end() {
                            Frame::Write { start, len: 0 }
                        } else {
                            Frame::InvalidWrite
                        }
                    } else if start < SIZE {
                        Frame::Read(start)
                    } else {
                        Frame::Ignore
                    };
                }
            }
            Frame::Read(cursor) => {
                let value = self.bytes[*cursor];
                *cursor = (*cursor + 1) & (SIZE - 1);
                return value;
            }
            Frame::Write { len, .. } => {
                if *len < PAGE {
                    self.buffer[*len] = data;
                    *len += 1;
                } else {
                    // Reject the whole frame rather than recycling an oversized payload.
                    self.frame = Frame::InvalidWrite;
                }
            }
            Frame::Ignore | Frame::InvalidWrite => {}
        }
        0xff
    }

    fn writable_end(&self) -> usize {
        match (self.status >> 2) & 3 {
            0 => SIZE,
            1 => 3 * SIZE / 4,
            2 => SIZE / 2,
            _ => 0,
        }
    }

    pub(super) fn deselect(&mut self) {
        match std::mem::take(&mut self.frame) {
            Frame::Enable(true) => self.status |= WEL,
            Frame::Enable(false)
            | Frame::SetProtection(None)
            | Frame::Address { write: true, .. }
            | Frame::Write { len: 0, .. }
            | Frame::InvalidWrite => self.status &= !WEL,
            Frame::SetProtection(Some(value)) => self.program(Pending::Protection(value)),
            Frame::Write { start, len } => self.program(Pending::Page { start, len }),
            _ => {}
        }
    }

    fn program(&mut self, pending: Pending) {
        self.pending = pending;
        self.status = (self.status & !WEL) | WIP;
        self.cycles_left = WRITE_CYCLES;
    }

    #[inline]
    pub(super) fn advance(&mut self, cycles: u32) {
        if self.cycles_left != 0 {
            self.cycles_left = self.cycles_left.saturating_sub(cycles);
            if self.cycles_left == 0 {
                self.complete();
            }
        }
    }

    fn complete(&mut self) {
        self.status &= !WIP;
        match std::mem::take(&mut self.pending) {
            Pending::Protection(value) => self.status = value,
            Pending::Page { start, len } => {
                self.last_write = Some((start, len));
                let page = start & !(PAGE - 1);
                let mut changed = false;
                for (offset, &value) in self.buffer[..len].iter().enumerate() {
                    // The internal counter wraps within this page, never into its neighbor.
                    let slot = page | ((start + offset) & (PAGE - 1));
                    changed |= self.bytes[slot] != value;
                    self.bytes[slot] = value;
                }
                if changed {
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            Pending::None => {}
        }
    }
}
