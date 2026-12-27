//! Lower common integer, memory and branch forms. Everything else ends
//! the block at a precise interpreter boundary without speculative effects.
use super::*;

const ALU: [Action; 16] = [
    And, Xor, Sub, Rsb, Add, Adc, Sbc, Rsc, Tst, Teq, Cmp, Cmn, Or, Mov, Bic, Mvn,
];

fn slow(word: u32) -> Op {
    Op {
        arg: word,
        ..Op::EMPTY
    }
}

pub(super) fn arm<const NINE: bool>(pc: u32, w: u32) -> Op {
    let cond = (w >> 28) as u8;
    let group = (w >> 25) & 7;
    let rn = ((w >> 16) & 15) as u8;
    let rd = ((w >> 12) & 15) as u8;
    let rm = w & 15;
    let mut op = Op {
        rd,
        rn,
        cond,
        ..Op::EMPTY
    };
    let visible = pc.wrapping_add(8);
    if group == 5 && (cond != 15 || NINE) {
        let disp = ((w << 8) as i32 >> 6) as u32;
        op.arg = visible.wrapping_add(disp);
        op.action = if cond == 15 {
            op.cond = 14;
            op.arg |= 1 | ((w >> 23) & 2);
            CallExchange
        } else if w & (1 << 24) != 0 {
            Call
        } else {
            Jump
        };
        return op;
    }
    if cond == 15 {
        return slow(w);
    }
    if w & 0x0fff_ffd0 == 0x012f_ff10 {
        if w & 32 != 0 && !NINE {
            return slow(w);
        }
        op.action = if w & 32 == 0 { Exchange } else { CallExchange };
        if rm == 15 {
            op.arg = visible;
        } else {
            op.flags = REG;
            op.arg = rm;
        }
        return op;
    }
    if group == 0 && w & 0x90 == 0x90 && w & 0x60 != 0 {
        return single(w, op, true);
    }
    if group <= 1 {
        let kind = ((w >> 21) & 15) as usize;
        let set = w & (1 << 20) != 0;
        if rd == 15 || rn == 15 || ((8..12).contains(&kind) && !set) {
            return slow(w);
        }
        op.action = ALU[kind];
        op.flags = if set { FLAGS } else { 0 };
        if group == 1 {
            let rotate = (w >> 7) & 30;
            op.arg = (w & 255).rotate_right(rotate);
            if rotate != 0 {
                op.flags |= ROTATED;
            }
        } else {
            if w & 16 != 0 || rm == 15 {
                return slow(w);
            }
            op.flags |= REG;
            op.arg = rm;
            op.shift = ((w >> 5) & 127) as u8;
        }
        return op;
    }
    match group {
        2 | 3 => single(w, op, false),
        4 => multiple(w, w, cond),
        _ => slow(w),
    }
}

fn single(w: u32, mut op: Op, extra: bool) -> Op {
    let load = w & (1 << 20) != 0;
    let high = w & (1 << 22) != 0;
    let post = w & (1 << 24) == 0;
    let writeback = post || w & (1 << 21) != 0;
    if writeback && op.rn == 15 {
        return slow(w);
    }
    if post {
        op.flags |= POST;
    }
    if writeback && (!load || op.rn != op.rd) {
        op.flags |= WRITEBACK;
    }
    op.action = if extra {
        match (load, (w >> 5) & 3) {
            (false, 1) => StoreHalf,
            (true, 1) => LoadHalf,
            (true, 2) => LoadSignedByte,
            (true, 3) => LoadSignedHalf,
            _ => return slow(w), // Doubleword and special forms.
        }
    } else {
        match (load, high) {
            (false, false) => Store,
            (false, true) => StoreByte,
            (true, false) => Load,
            (true, true) => LoadByte,
        }
    };
    if op.rd == 15 {
        if op.action != Load {
            return slow(w);
        }
        op.action = LoadPc;
    }
    let down = w & (1 << 23) == 0;
    let register = if extra { !high } else { w & (1 << 25) != 0 };
    if register {
        if w & 15 == 15 || (extra && w & 0xf00 != 0) || (!extra && w & 16 != 0) {
            return slow(w);
        }
        op.flags |= REG;
        if down {
            op.flags |= SUBTRACT_REG;
        }
        if op.rn == 15 {
            op.flags |= VISIBLE_PC;
        }
        op.arg = w & 15;
        if !extra {
            op.shift = ((w >> 5) & 127) as u8;
        }
    } else {
        op.arg = if extra {
            (w & 15) | ((w >> 4) & 0xf0)
        } else {
            w & 0xfff
        };
        if down {
            op.arg = op.arg.wrapping_neg();
        }
        if op.rn == 15 {
            // The sequential PC is one word behind the operand PC.
            op.arg = op.arg.wrapping_add(4);
        }
    }
    op
}

// ARM and Thumb share the list walker. Preserve the interpreter's precise
// rules for banked transfers, base overlaps, empty lists and stored PC.
fn multiple(w: u32, fields: u32, cond: u8) -> Op {
    let rn = ((fields >> 16) & 15) as u8;
    let mask = fields & 0xffff;
    let load = fields & (1 << 20) != 0;
    let pc = mask & (1 << PC) != 0;
    if mask == 0 || rn == 15 || mask & (1 << rn) != 0 || fields & (1 << 22) != 0 || (pc && !load) {
        return slow(w);
    }
    let up = fields & (1 << 23) != 0;
    let pre = fields & (1 << 24) != 0;
    let count = mask.count_ones();
    let delta = count as i8 * if up { 4 } else { -4 };
    let start = delta.min(0) + if pre == up { 4 } else { 0 };
    let cost = 1 + count + u32::from(load) + 2 * u32::from(pc);
    Op {
        action: if pc {
            ReturnMany
        } else if load {
            LoadMany
        } else {
            StoreMany
        },
        rn,
        cond,
        rd: delta as u8,
        flags: if fields & (1 << 21) != 0 {
            WRITEBACK
        } else {
            0
        },
        shift: start as u8,
        arg: mask | (cost << 16),
    }
}

pub(super) fn thumb<const NINE: bool>(pc: u32, w: u32) -> Op {
    if w > 0xffff {
        return slow(w);
    }
    let rd = (w & 7) as u8;
    let rs = ((w >> 3) & 7) as u8;
    let high = ((w >> 8) & 7) as u8;
    let imm = w & 255;
    let visible = pc.wrapping_add(4);
    let mut op = Op {
        rd,
        rn: rs,
        ..Op::EMPTY
    };
    match w >> 11 {
        0..=2 => {
            op.action = Mov;
            op.flags = REG | FLAGS;
            op.arg = rs as u32;
            op.shift = (((w >> 6) & 31) * 4 + (w >> 11)) as u8;
        }
        3 => {
            op.action = if w & 512 == 0 { Add } else { Sub };
            op.arg = (w >> 6) & 7;
            op.flags = FLAGS | if w & 1024 == 0 { REG } else { 0 };
        }
        4..=7 => {
            op.rd = high;
            op.rn = high;
            op.arg = imm;
            op.action = [Mov, Cmp, Add, Sub][((w >> 11) & 3) as usize];
            op.flags = FLAGS;
        }
        8 if w & 1024 == 0 => {
            let kind = (w >> 6) & 15;
            if matches!(kind, 2..=4 | 7 | 9 | 13) {
                return slow(w);
            }
            op.rn = rd;
            op.arg = rs as u32;
            op.flags = REG | FLAGS;
            op.action = ALU[kind as usize];
        }
        8 => {
            let kind = (w >> 8) & 3;
            op.rd = rd | (((w >> 4) & 8) as u8);
            op.rn = op.rd;
            let source = (w >> 3) & 15;
            if source == 15 || op.rd == 15 {
                return slow(w);
            }
            op.flags = REG;
            op.arg = source;
            op.action = match kind {
                0 => Add,
                1 => Cmp,
                2 => Mov,
                _ if w & 128 == 0 => Exchange,
                _ if NINE => CallExchange,
                _ => return slow(w),
            };
        }
        9 => {
            op.action = Load;
            op.rd = high;
            op.rn = 15;
            op.arg = imm * 4 + if pc & 2 == 0 { 2 } else { 0 };
        }
        10 | 11 => {
            op.flags = REG;
            op.arg = (w >> 6) & 7;
            op.action = [
                Store,
                StoreHalf,
                StoreByte,
                LoadSignedByte,
                Load,
                LoadHalf,
                LoadByte,
                LoadSignedHalf,
            ][((w >> 9) & 7) as usize];
        }
        12..=17 => {
            let kind = (w >> 11) - 12;
            op.action = [Store, Load, StoreByte, LoadByte, StoreHalf, LoadHalf][kind as usize];
            let unit = [4, 1, 2][(kind >> 1) as usize];
            op.arg = ((w >> 6) & 31) * unit;
        }
        18 | 19 => {
            op.action = if w & 2048 == 0 { Store } else { Load };
            op.rd = high;
            op.rn = 13;
            op.arg = imm * 4;
        }
        20 | 21 => {
            op.rd = high;
            if w & 2048 == 0 {
                op.action = Mov;
                op.arg = (visible & !3).wrapping_add(imm * 4);
            } else {
                op.action = Address;
                op.rn = 13;
                op.arg = imm * 4;
            }
        }
        22 if w & 0xff00 == 0xb000 => {
            op.action = Address;
            op.rd = 13;
            op.rn = 13;
            op.arg = (imm & 127) * 4;
            if imm & 128 != 0 {
                op.arg = op.arg.wrapping_neg();
            }
        }
        22 | 23 if w & 0xf600 == 0xb400 => {
            let pop = w & 2048 != 0;
            let mut fields = if pop { 0x00bd_0000 } else { 0x012d_0000 };
            if w & 256 != 0 {
                fields |= 1 << if pop { PC } else { LR };
            }
            return multiple(w, fields | imm, 14);
        }
        24 | 25 => {
            let fields = 0x00a0_0000 | ((high as u32) << 16) | ((w & 2048) << 9);
            return multiple(w, fields | imm, 14);
        }
        26 | 27 if ((w >> 8) & 15) < 14 => {
            op.action = Jump;
            op.cond = ((w >> 8) & 15) as u8;
            op.arg = visible.wrapping_add_signed((imm as i8 as i32) * 2);
        }
        28 => {
            op.action = Jump;
            op.arg = visible.wrapping_add(((w << 21) as i32 >> 20) as u32);
        }
        _ => return slow(w),
    }
    op
}
