//! Byte-packed GXFIFO words and the equivalent individual command ports.

#[derive(Default)]
pub(super) struct Decoder {
    remaining: u32,
    opcode: u8,
    needed: usize,
    used: usize,
    fifo: bool,
    args: [u32; 32],
}

fn arity(opcode: u8) -> Option<usize> {
    match opcode {
        0x11 | 0x15 | 0x41 => Some(0),
        0x10
        | 0x12..=0x14
        | 0x20..=0x22
        | 0x24..=0x2b
        | 0x30..=0x33
        | 0x40
        | 0x50
        | 0x60
        | 0x72 => Some(1),
        0x23 | 0x71 => Some(2),
        0x1b | 0x1c | 0x70 => Some(3),
        0x1a => Some(9),
        0x17 | 0x19 => Some(12),
        0x16 | 0x18 => Some(16),
        0x34 => Some(32),
        _ => None,
    }
}

impl Decoder {
    pub fn write(&mut self, offset: usize, value: u32, mut emit: impl FnMut(u8, &[u32])) {
        if !(0x400..=0x5fc).contains(&offset) || offset & 3 != 0 {
            return;
        }
        let fifo = offset < 0x440;
        let port = ((offset - 0x400) / 4) as u8;
        if self.fifo != fifo || (!fifo && port != self.opcode) {
            // A port switch cannot finish an unrelated half-written command.
            self.needed = 0;
            self.used = 0;
            self.remaining = 0;
            self.fifo = fifo;
        }
        if self.needed != 0 {
            self.parameter(value, &mut emit);
        } else if fifo {
            self.remaining = value;
        } else if let Some(size) = arity(port) {
            if size == 0 {
                emit(port, &[]);
            } else {
                self.opcode = port;
                self.needed = size;
                self.parameter(value, &mut emit);
            }
        }

        // Consume padding and zero-argument opcodes immediately. Stop at
        // the first command which needs a parameter from a subsequent word.
        while self.needed == 0 && self.remaining != 0 {
            let cmd = self.remaining as u8;
            self.remaining >>= 8;
            if let Some(size) = arity(cmd) {
                if size == 0 {
                    emit(cmd, &[]);
                } else {
                    self.opcode = cmd;
                    self.needed = size;
                }
            }
        }
    }

    fn parameter(&mut self, value: u32, emit: &mut impl FnMut(u8, &[u32])) {
        self.args[self.used] = value;
        self.used += 1;
        if self.used == self.needed {
            emit(self.opcode, &self.args[..self.used]);
            self.needed = 0;
            self.used = 0;
        }
    }
}
