//! Three-wire NTR RTC. No host clock reads, file access or alarm IRQ generation.

use super::BUS_HZ;

const DATA: u16 = 1;
const CLOCK: u16 = 2;
const SELECT: u16 = 4;
const DATA_OUT: u16 = DATA << 4;
const CLOCK_OUT: u16 = CLOCK << 4;
const SELECT_OUT: u16 = SELECT << 4;
const DAY: u32 = 86_400;
const MODE_24: u8 = 2;

// Register numbers in the LSB-first command convention.
const STATUS_1: u8 = 0;
const ALARM_1: u8 = 1;
const DATE_TIME: u8 = 2;
const ADJUST: u8 = 3;
const STATUS_2: u8 = 4;
const ALARM_2: u8 = 5;
const TIME: u8 = 6;
const FREE: u8 = 7;

enum Frame {
    Command,
    Read { len: u8 },
    Write { register: u8, len: u8 },
    Ignore,
}

pub(super) struct Rtc {
    pins: u16,
    output: u16,
    frame: Frame,
    bits: u8,
    buffer: [u8; 7],
    status: [u8; 2],
    alarms: [[u8; 3]; 2],
    adjustment: u8,
    free: u8,
    calendar: Calendar,
    fraction: u32,
}

impl Rtc {
    pub(super) fn new() -> Self {
        Self {
            pins: 0,
            output: 0,
            frame: Frame::Ignore,
            bits: 0,
            buffer: [0; 7],
            status: [MODE_24, 0],
            alarms: [[0; 3]; 2],
            adjustment: 0,
            free: 0,
            calendar: Calendar::epoch(),
            fraction: 0,
        }
    }

    #[inline]
    pub(super) fn advance(&mut self, cycles: u32) {
        let total = u64::from(self.fraction) + u64::from(cycles);
        let hz = u64::from(BUS_HZ);
        if total < hz {
            self.fraction = total as u32;
        } else {
            self.fraction = (total % hz) as u32;
            self.calendar.advance((total / hz) as u32);
        }
    }

    pub(super) fn read(&self) -> u16 {
        if self.pins & DATA_OUT != 0 {
            self.pins
        } else {
            (self.pins & !DATA) | self.output
        }
    }

    pub(super) fn write(&mut self, value: u16) {
        let previous = std::mem::replace(&mut self.pins, value);
        let was_selected = previous & (SELECT | SELECT_OUT) == SELECT | SELECT_OUT;
        let selected = value & (SELECT | SELECT_OUT) == SELECT | SELECT_OUT;
        if !selected {
            if was_selected {
                self.finish();
            }
            self.output = 0;
            return;
        }
        if !was_selected {
            self.frame = Frame::Command;
            self.bits = 0;
            self.buffer = [0; 7];
            return;
        }
        if value & CLOCK_OUT == 0 || (previous ^ value) & CLOCK == 0 {
            return;
        }
        if value & CLOCK == 0 {
            self.falling_edge(value & DATA_OUT == 0);
        } else if value & DATA_OUT != 0 {
            self.input_bit((value & DATA) as u8);
        }
    }

    // Data appears after the falling edge and stays stable through the next high phase.
    fn falling_edge(&mut self, reading: bool) {
        self.output = 0;
        if !reading {
            return;
        }
        if let Frame::Read { len } = self.frame {
            if self.bits < len * 8 {
                let byte = self.buffer[usize::from(self.bits / 8)];
                self.output = u16::from((byte >> (self.bits % 8)) & 1);
                self.bits += 1;
            }
        } else {
            self.frame = Frame::Ignore;
        }
    }

    fn input_bit(&mut self, bit: u8) {
        let allowed = match self.frame {
            Frame::Command => 8,
            Frame::Write { len, .. } => len * 8,
            _ => 0,
        };
        if self.bits >= allowed {
            self.frame = Frame::Ignore;
            return;
        }
        self.buffer[usize::from(self.bits / 8)] |= bit << (self.bits % 8);
        self.bits += 1;
        if self.bits == 8 && matches!(self.frame, Frame::Command) {
            self.command(self.buffer[0]);
        }
    }

    fn command(&mut self, mut command: u8) {
        if command & 0x0f != 6 {
            command = command.reverse_bits();
            if command & 0x0f != 6 {
                self.frame = Frame::Ignore;
                return;
            }
        }
        let register = (command >> 4) & 7;
        let len = match register {
            DATE_TIME => 7,
            TIME | ALARM_2 => 3,
            ALARM_1 if self.status[1] & 0x0f == 4 => 3,
            _ => 1,
        };
        self.bits = 0;
        self.buffer = [0; 7];
        if command & 0x80 == 0 {
            self.frame = Frame::Write { register, len };
            return;
        }
        self.frame = Frame::Read { len };
        match register {
            STATUS_1 => self.buffer[0] = self.status[0],
            STATUS_2 => self.buffer[0] = self.status[1],
            TIME | DATE_TIME => {
                let date = self.calendar.snapshot(self.status[0] & MODE_24 != 0);
                if register == TIME {
                    self.buffer[..3].copy_from_slice(&date[4..]);
                } else {
                    self.buffer = date;
                }
            }
            ALARM_1 => self.buffer[..3].copy_from_slice(&self.alarms[0]),
            ALARM_2 => self.buffer[..3].copy_from_slice(&self.alarms[1]),
            ADJUST => self.buffer[0] = self.adjustment,
            FREE => self.buffer[0] = self.free,
            _ => {}
        }
    }

    fn finish(&mut self) {
        let Frame::Write { register, len } = std::mem::replace(&mut self.frame, Frame::Ignore)
        else {
            return;
        };
        if self.bits != len * 8 {
            return;
        }
        let data = self.buffer[0];
        match register {
            STATUS_1 => {
                if data & 1 != 0 {
                    self.status[1] = 0;
                    self.alarms = [[0; 3]; 2];
                    self.adjustment = 0;
                    self.free = 0;
                }
                self.status[0] = data & 0x0e;
            }
            STATUS_2 => self.status[1] = data,
            TIME | DATE_TIME => {
                let mode_24 = self.status[0] & MODE_24 != 0;
                let mut date = self.buffer;
                if register == TIME {
                    date = self.calendar.snapshot(mode_24);
                    date[4..].copy_from_slice(&self.buffer[..3]);
                }
                if let Some(calendar) = Calendar::decode(date, mode_24) {
                    self.calendar = calendar;
                    self.fraction = 0;
                }
            }
            ALARM_1 => {
                let n = usize::from(len);
                self.alarms[0][..n].copy_from_slice(&self.buffer[..n]);
            }
            ALARM_2 => self.alarms[1].copy_from_slice(&self.buffer[..3]),
            ADJUST => self.adjustment = data,
            FREE => self.free = data,
            _ => {}
        }
    }
}

struct Calendar {
    year: u8,
    month: u8,
    day: u8,
    weekday: u8,
    seconds: u32,
}

impl Calendar {
    fn epoch() -> Self {
        Self {
            year: 0,
            month: 1,
            day: 1,
            weekday: 6,
            seconds: 0,
        }
    }

    fn snapshot(&self, mode_24: bool) -> [u8; 7] {
        let hour = (self.seconds / 3600) as u8;
        let pm = if hour >= 12 { 0x40 } else { 0 };
        [
            bcd(self.year),
            bcd(self.month),
            bcd(self.day),
            self.weekday,
            bcd(if mode_24 { hour } else { hour % 12 }) | pm,
            bcd((self.seconds / 60 % 60) as u8),
            bcd((self.seconds % 60) as u8),
        ]
    }

    fn decode(bytes: [u8; 7], mode_24: bool) -> Option<Self> {
        let year = decode_bcd(bytes[0], 99)?;
        let month = decode_bcd(bytes[1], 12)?;
        let day = decode_bcd(bytes[2], days_in_month(year, month))?;
        let weekday = bytes[3];
        if day == 0 || month == 0 || weekday > 6 {
            return None;
        }
        let mut hour = decode_bcd(bytes[4] & !0x40, if mode_24 { 23 } else { 11 })?;
        if !mode_24 && bytes[4] & 0x40 != 0 {
            hour += 12;
        }
        let minutes = decode_bcd(bytes[5], 59)?;
        let seconds = decode_bcd(bytes[6], 59)?;
        let seconds = u32::from(hour) * 3600 + u32::from(minutes) * 60 + u32::from(seconds);
        Some(Self {
            year,
            month,
            day,
            weekday,
            seconds,
        })
    }

    fn advance(&mut self, seconds: u32) {
        // A single call adds at most 129 seconds (u32 bus ticks plus remainder).
        self.seconds += seconds;
        if self.seconds >= DAY {
            self.seconds -= DAY;
            self.weekday = (self.weekday + 1) % 7;
            self.day += 1;
            if self.day > days_in_month(self.year, self.month) {
                self.day = 1;
                self.month += 1;
                if self.month == 13 {
                    self.month = 1;
                    self.year = (self.year + 1) % 100;
                }
            }
        }
    }
}

fn days_in_month(year: u8, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn bcd(n: u8) -> u8 {
    ((n / 10) << 4) | (n % 10)
}

fn decode_bcd(byte: u8, max: u8) -> Option<u8> {
    let n = (byte >> 4) * 10 + (byte & 15);
    (byte & 15 <= 9 && n <= max).then_some(n)
}
