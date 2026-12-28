//! Build-only translation of the original boundary fixtures. No user input.
use crate::ir::{Op, VERSION};
use crate::templates::BLOCKS;
use std::fmt::Write as _;

fn translate(op: Op) -> String {
    match op {
        Op::Bx(reg) => format!("self.s.pc = Pc::exchange(self.s.regs[{reg}])?;"),
        Op::Add(imm) => format!("self.s.regs[0] = self.s.regs[0].wrapping_add({imm});"),
        Op::Load => "self.s.regs[0] = self.s.data;".into(),
        Op::LoadEntry => "self.s.regs[1] = self.case.indirect;".into(),
        Op::LoadReturn => "self.s.regs[2] = 0x1200;".into(),
        Op::Store => "self.s.data = self.s.regs[0];".into(),
        Op::AddFlags(imm) | Op::SubFlags(imm) => {
            let (operation, carry) = if matches!(op, Op::AddFlags(_)) {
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
    }
}

pub fn render() -> String {
    let mut out = format!("const _: () = assert!(crate::ir::VERSION == {VERSION});\n");
    out.push_str(
        "impl<R: Recorder, const COUNT: bool, const FAULT: u8> Driver<'_, R, COUNT, FAULT> {\n\
         fn generated(&mut self, ticket: Ticket, deadline: u8) -> Result<Exit, Fault> {\n\
         if FAULT != STALE && !self.valid(ticket) { return Ok(Exit::Invalid); }\n\
         if COUNT { self.stats.blocks += 1; }\n\
         match ticket.id {\n",
    );
    for (id, block) in BLOCKS.iter().enumerate() {
        let stride = if block.thumb { 2 } else { 4 };
        writeln!(out, "{id} => {{").unwrap();
        for (index, &word) in block.words.iter().enumerate() {
            let op = Op::decode(block.thumb, word).expect("unsupported boundary fixture");
            assert!(!op.ends_block() || index + 1 == block.words.len());
            // Only a prefix that ends no later than the next event may commit.
            writeln!(
                out,
                "if self.s.tick + {} > deadline {{ return Ok(Exit::Deadline); }}\n\
                 let at = self.s.pc;\n{}",
                op.duration(),
                translate(op)
            )
            .unwrap();
            if !op.ends_block() {
                let next = block.base + (index as u32 + 1) * stride;
                writeln!(out, "self.s.pc.address = {next};").unwrap();
            }
            writeln!(
                out,
                "self.s.tick += {};\n\
                 self.retire(at, ticket.source, Bus::{:?});\n\
                 if COUNT {{ self.stats.generated += 1; }}",
                op.duration(),
                op.bus()
            )
            .unwrap();
        }
        out.push_str("}\n");
    }
    out.push_str("_ => return Ok(Exit::Invalid),\n}\nOk(Exit::Complete)\n}\n}\n");
    out
}
