#[path = "src/bin/boundary/translation/emit.rs"]
mod boundary;
#[path = "src/bin/boundary/ir.rs"]
mod ir;
#[path = "src/isa.rs"]
mod isa;
#[path = "src/bin/boundary/translation/templates.rs"]
mod templates;

use isa::{C, Condition, IMAGES, Instruction, MAX_BATCH, N, Op, RAM_WORDS, V, Z};
use std::fmt::Write as _;
use std::{env, fs, path::PathBuf};

fn emit(rust: &mut String, c: &mut String, instruction: Instruction) {
    let Instruction {
        condition,
        op,
        reg,
        base,
        imm,
    } = instruction;
    let guard = match condition {
        Condition::Always => None,
        Condition::Carry => Some(("C", "!=")),
        Condition::NoCarry => Some(("C", "==")),
        Condition::Overflow => Some(("V", "!=")),
        Condition::NonZero => Some(("Z", "==")),
    };
    if let Some((flag, comparison)) = guard {
        writeln!(rust, "if s.flags & {flag} {comparison} 0 {{").unwrap();
        writeln!(c, "if ((s->flags & FLAG_{flag}) {comparison} 0u) {{").unwrap();
    }
    let name = match op {
        Op::AddFlags => "add",
        Op::SubFlags => "sub",
        Op::Load => "load",
        Op::Store => "store",
    };
    let call = format!("{name}(s, {reg}, {base}, {imm})");
    if matches!(op, Op::Load | Op::Store) {
        writeln!(rust, "{call}?;").unwrap();
        writeln!(
            c,
            "if (!{call}) {{ *bad_address = s->regs[{base}] + {imm}u; return 1u; }}"
        )
        .unwrap();
    } else {
        writeln!(rust, "{call};").unwrap();
        writeln!(c, "{call};").unwrap();
    }
    if guard.is_some() {
        rust.push_str("}\n");
        c.push_str("}\n");
    }
}

fn main() {
    for input in [
        "build.rs",
        "src/isa.rs",
        "src/native.c",
        "src/bin/boundary/translation/emit.rs",
        "src/bin/boundary/ir.rs",
        "src/bin/boundary/translation/templates.rs",
    ] {
        println!("cargo::rerun-if-changed={input}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    fs::write(out.join("boundary.rs"), boundary::render()).expect("write boundary experiment");
    let mut rust = String::from(
        "pub fn run(s: &mut State, bank: usize, count: u32) -> Result<(), Fault> {\nmatch bank {\n",
    );
    let mut c = format!(
        "#define RAM_WORDS {RAM_WORDS}u\n#define MAX_BATCH {MAX_BATCH}u\n\
         #define FLAG_N {N}u\n#define FLAG_Z {Z}u\n#define FLAG_C {C}u\n#define FLAG_V {V}u\n"
    );
    c.push_str(include_str!("src/native.c"));
    c.push_str(
        "\nuint32_t probe_run(State *s, uint32_t bank, uint32_t count, uint32_t *bad_address) {\n\
         if (!s || !bad_address || count == 0 || count > MAX_BATCH) return 2u;\n\
         switch (bank) {\n",
    );
    for (index, image) in IMAGES.iter().enumerate() {
        writeln!(rust, "{index} => for _ in 0..count {{").unwrap();
        writeln!(c, "case {index}u: for (uint32_t i = 0; i < count; ++i) {{").unwrap();
        for instruction in image.decode().expect("invalid synthetic sequence") {
            emit(&mut rust, &mut c, instruction);
        }
        rust.push_str("},\n");
        c.push_str("} return 0u;\n");
    }
    rust.push_str("_ => return Err(Fault::InvalidBank),\n}\nOk(())\n}\n");
    c.push_str("default: return 3u;\n}\n}\n");
    fs::write(out.join("blocks.rs"), rust).expect("write generated Rust");
    fs::write(out.join("blocks.c"), c).expect("write generated C");
    cc::Build::new()
        .std("c11")
        .file(out.join("blocks.c"))
        .compile("exec_probe");
}
