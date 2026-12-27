use crate::backends::{Fault, State, generated, interpret, native, validate_count};
use crate::isa::{IMAGES, Image, Instruction, Mode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Engine {
    Interpreter,
    Rust,
    C,
}

pub const ENGINES: [Engine; 3] = [Engine::Interpreter, Engine::Rust, Engine::C];

pub struct Program {
    bank: Option<usize>,
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn compiled_bank(&self) -> Option<usize> {
        self.bank
    }

    pub fn load(image: Image) -> Result<Self, Fault> {
        let instructions = image.decode().map_err(Fault::Unsupported)?;
        // Compare the entire fixture, including the mode and overlay ID.
        let bank = IMAGES.iter().position(|known| *known == image);
        Ok(Self { bank, instructions })
    }

    pub fn run(&self, engine: Engine, state: &mut State, count: u32) -> Result<(), Fault> {
        validate_count(count)?;
        match (engine, self.bank) {
            (Engine::Rust, Some(bank)) => generated::run(state, bank, count),
            (Engine::C, Some(bank)) => native::run(state, bank, count),
            _ => interpret(state, &self.instructions, count),
        }
    }
}

pub const ENTRY_PC: u32 = 0x1000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Entry {
    generation: u64,
    mode: Mode,
    overlay: u8,
    pub pc: u32,
}

#[derive(Default)]
pub struct Slot {
    generation: u64,
    active: Option<(Entry, Program)>,
}

impl Slot {
    pub fn activate(&mut self, image: Image) -> Result<Entry, Fault> {
        // A failed activation must also invalidate the old code.
        self.active = None;
        self.generation = self.generation.checked_add(1).ok_or(Fault::StaleEntry)?;
        let entry = Entry {
            generation: self.generation,
            mode: image.mode,
            overlay: image.overlay,
            pc: ENTRY_PC,
        };
        self.active = Some((entry, Program::load(image)?));
        Ok(entry)
    }

    pub fn call(&self, entry: Entry, engine: Engine, state: &mut State) -> Result<(), Fault> {
        match &self.active {
            Some((current, program)) if entry == *current => program.run(engine, state, 1),
            _ => Err(Fault::StaleEntry),
        }
    }
}
