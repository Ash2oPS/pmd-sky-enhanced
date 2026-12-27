//! Build-only translation of the original boundary fixtures. No user input.
use crate::isa::{Condition, Mode, Op, decode};
use crate::templates::BLOCKS;
use std::fmt::Write as _;

struct Effect {
    duration: u8,
    body: String,
    store: bool,
    branch: bool,
}

fn translate(mode: Mode, word: u32) -> Effect {
    let mut store = false;
    let mut branch = false;
    let mut duration = 1;
    let body = match (mode, word) {
        (Mode::Arm, 0xe12f_ff11) | (Mode::Thumb, 0x4710) => {
            branch = true;
            let index = if mode == Mode::Arm { 1 } else { 2 };
            format!("self.s.pc = Pc::exchange(self.s.regs[{index}])?;")
        }
        (Mode::Arm, 0xe280_0005 | 0xe280_0007) => {
            format!(
                "self.s.regs[0] = self.s.regs[0].wrapping_add({});",
                word & 255
            )
        }
        _ => {
            let ins = decode(mode, word).expect("unsupported boundary fixture");
            assert_eq!(ins.condition, Condition::Always);
            match (ins.op, ins.reg, ins.base, ins.imm) {
                (Op::Load, reg, 7, offset) => {
                    duration = 2;
                    let rhs = match (reg, offset) {
                        (0, 0) => "self.s.data",
                        (1, 4) => "self.case.indirect",
                        (2, 8) => "0x1200",
                        _ => panic!("unsupported read"),
                    };
                    format!("self.s.regs[{reg}] = {rhs};")
                }
                (Op::Store, 0, 7, 0) => {
                    duration = 2;
                    store = true;
                    "self.s.data = self.s.regs[0];".into()
                }
                (op @ (Op::AddFlags | Op::SubFlags), 0, 0, imm) if mode == Mode::Thumb => {
                    let (operation, carry) = if op == Op::AddFlags {
                        ("overflowing_add", "c")
                    } else {
                        ("overflowing_sub", "!c")
                    };
                    format!(
                        "let old = self.s.regs[0];\n\
                         let (v, c) = old.{operation}({imm});\n\
                         let overflow = (old as i32).{operation}({imm}).1;\n\
                         self.s.regs[0] = v;\n\
                         self.s.nzcv = [v >> 31 != 0, v == 0, {carry}, overflow];"
                    )
                }
                _ => panic!("unsupported boundary operation"),
            }
        }
    };
    Effect {
        duration,
        body,
        store,
        branch,
    }
}

pub fn render() -> String {
    let mut out = String::from(
        "impl<R: Recorder, const COUNT: bool, const FAULT: u8> Driver<'_, R, COUNT, FAULT> {\n\
         fn generated(&mut self, ticket: Ticket, deadline: u8) -> Result<Exit, Fault> {\n\
         if FAULT != STALE && !self.valid(ticket) { return Ok(Exit::Invalid); }\n\
         if COUNT { self.stats.blocks += 1; }\n\
         match ticket.id {\n",
    );
    for (id, block) in BLOCKS.iter().enumerate() {
        let mode = if block.thumb { Mode::Thumb } else { Mode::Arm };
        let stride = if block.thumb { 2 } else { 4 };
        writeln!(out, "{id} => {{").unwrap();
        for (index, &word) in block.words.iter().enumerate() {
            let op = translate(mode, word);
            assert!(!op.branch || index + 1 == block.words.len());
            // Only a prefix that ends no later than the next event may commit.
            writeln!(
                out,
                "if self.s.tick + {} > deadline {{ return Ok(Exit::Deadline); }}\n\
                 let at = self.s.pc;\n{}",
                op.duration, op.body
            )
            .unwrap();
            if !op.branch {
                let next = block.base + (index as u32 + 1) * stride;
                writeln!(out, "self.s.pc.address = {next};").unwrap();
            }
            writeln!(
                out,
                "self.s.tick += {};\n\
                 self.retire(at, ticket.source, {});\n\
                 if COUNT {{ self.stats.generated += 1; }}",
                op.duration, op.store
            )
            .unwrap();
        }
        out.push_str("}\n");
    }
    out.push_str("_ => return Ok(Exit::Invalid),\n}\nOk(Exit::Complete)\n}\n}\n");
    out
}
