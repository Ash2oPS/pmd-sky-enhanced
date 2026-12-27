//! Monomorphic ARM/Thumb translator. Code is immutable Rust data interpreted
//! by this module. Guest bytes never become native executable memory.
use super::*;

#[path = "translate/lower.rs"]
mod lower;
#[cfg(test)]
#[path = "translate/tests.rs"]
mod tests;

/// A stamp covers one aligned 4 KiB instruction page. It must change on
/// writes through *any* alias, remapping, or changes in fetch permissions.
/// Fetch is side-effect-free and uses the instruction mapping, never MMIO.
pub trait CodeBus: Bus {
    type Stamp: Copy;
    fn watch(&mut self, pc: u32) -> Option<Self::Stamp>;
    fn valid(&self, stamp: Self::Stamp) -> bool;
    fn fetch_code(&self, pc: u32, width: u8) -> Option<u32>;
    /// Poll synchronous bus events. External deadlines use the cycle budget.
    fn event_pending(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
    pub compiled: u64,
    pub invalidations: u64,
    pub specialized: u64,
    pub fallback: u64,
    pub blocks: u64,
    pub evictions: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Run {
    pub cycles: u32,
    pub instructions: u32,
}

/// Optional counters, independent of input values and code addresses.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct Fallbacks {
    /// Special ALU/PSR, register shift, multiply/DSP, extra transfer/SWP,
    /// single transfer, multiple transfer, branch, system.
    pub arm: [u64; 8],
    /// Top five bits of a Thumb instruction.
    pub thumb: [u64; 32],
}
impl Fallbacks {
    #[cold]
    fn record(&mut self, thumb: bool, w: u32) {
        if thumb {
            self.thumb[((w >> 11) & 31) as usize] += 1;
        } else {
            let category = match (w >> 25) & 7 {
                0 if (w & 0x0fc0_00f0 == 0x90)
                    || (w & 0x0f80_00f0 == 0x0080_0090)
                    || (w & 0x0f90_0090 == 0x0100_0080) =>
                {
                    2
                }
                0 if w & 0x90 == 0x90 => 3,
                0 if w & 0x0190_0000 != 0x0100_0000 && w & 0x10 != 0 => 1,
                0 | 1 => 0,
                2 | 3 => 4,
                4 => 5,
                5 => 6,
                _ => 7,
            };
            self.arm[category] += 1;
        }
    }
}

const SLOTS: usize = 2048;
const LIMIT: usize = 16;
const REG: u8 = 1;
const FLAGS: u8 = 2;
const ROTATED: u8 = 4;
const WRITEBACK: u8 = 8;
const POST: u8 = 16;
const SUBTRACT_REG: u8 = 32;
const VISIBLE_PC: u8 = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    And,
    Xor,
    Sub,
    Rsb,
    Add,
    Adc,
    Sbc,
    Rsc,
    Tst,
    Teq,
    Cmp,
    Cmn,
    Or,
    Mov,
    Bic,
    Mvn,
    Load,
    LoadByte,
    LoadHalf,
    LoadSignedByte,
    LoadSignedHalf,
    Store,
    StoreByte,
    StoreHalf,
    LoadPc,
    StoreMany,
    LoadMany,
    ReturnMany,
    Address,
    Jump,
    Call,
    Exchange,
    CallExchange,
    Fallback,
}
use Action::*;

/// A normalized register/immediate instruction. An immediate rotation and
/// a PC-relative branch are folded while lowering, not on each execution.
#[derive(Clone, Copy)]
struct Op {
    action: Action,
    rd: u8,
    rn: u8,
    cond: u8,
    arg: u32,
    flags: u8,
    shift: u8,
}

impl Op {
    const EMPTY: Self = Self {
        action: Fallback,
        rd: 0,
        rn: 0,
        cond: 14,
        arg: 0,
        flags: 0,
        shift: 0,
    };

    fn terminal(self) -> bool {
        matches!(
            self.action,
            Jump | Call | Exchange | CallExchange | LoadPc | ReturnMany | Fallback
        )
    }
}

#[derive(Clone, Copy)]
struct Block<S: Copy> {
    pc: u32,
    thumb: bool,
    stamp: S,
    len: u8,
    ops: [Op; LIMIT],
}

/// One instance per CPU and memory instance. Clear before replacing the
/// backing machine even if its freshly allocated stamps happen to compare equal.
pub struct Engine<const NINE: bool, S: Copy> {
    entries: Box<[Option<Block<S>>]>,
    // Round-robin replacement affects only a full set. Lookup is read-only.
    victims: Box<[u8]>,
    shift: u32,
    ways: usize,
    stop: (u32, u32),
    pub stats: Stats,
    pub profile: Option<Fallbacks>,
}

impl<const NINE: bool, S: Copy> Default for Engine<NINE, S> {
    fn default() -> Self {
        Self::with_capacity(SLOTS).expect("fixed translation cache must fit")
    }
}

impl<const NINE: bool, S: Copy> Engine<NINE, S> {
    pub fn with_capacity(entries: usize) -> Option<Self> {
        Self::with_layout(entries, 1)
    }

    /// Total slots, including all ways. Refuse invalid sizes rather than
    /// rounding the requested memory budget or allocating on the hot path.
    pub fn with_layout(entries: usize, ways: usize) -> Option<Self> {
        if !entries.is_power_of_two()
            || !(64..=131_072).contains(&entries)
            || !matches!(ways, 1 | 2 | 4)
        {
            return None;
        }
        let mut blocks = Vec::new();
        blocks.try_reserve_exact(entries).ok()?;
        blocks.resize(entries, None);
        let mut victims = Vec::new();
        let sets = if ways == 1 { 0 } else { entries / ways };
        victims.try_reserve_exact(sets).ok()?;
        victims.resize(sets, 0);
        Some(Self {
            entries: blocks.into_boxed_slice(),
            victims: victims.into_boxed_slice(),
            ways,
            shift: 32 - entries.ilog2(),
            stop: (0, 0),
            stats: Stats::default(),
            profile: None,
        })
    }

    pub fn capacity(&self) -> usize {
        self.entries.len()
    }
    pub fn ways(&self) -> usize {
        self.ways
    }
    pub fn cache_bytes(&self) -> usize {
        std::mem::size_of_val(&*self.entries) + self.victims.len()
    }

    /// Consult immediately after a fault or a synchronous bus event. The
    /// pair is the PC of the triggering instruction and the count completed
    /// *before* it in this run. A pending event at entry gives (entry, 0).
    /// For an ordinary successful event use the inclusive counts in Run.
    pub fn stop_point(&self) -> (u32, u32) {
        self.stop
    }

    pub fn clear(&mut self) {
        self.stop = (0, 0);
        self.entries.fill(None);
        self.victims.fill(0);
        self.stats = Stats::default();
        if self.profile.is_some() {
            self.profile = Some(Fallbacks::default());
        }
    }

    #[inline]
    fn base(&self, pc: u32, thumb: bool) -> usize {
        // Mix high address bits into the index to separate hot entry points
        // sharing the same page offset. Bit 0 separates instruction sets.
        let key = (pc | u32::from(thumb)) ^ (pc >> 16);
        ((key.wrapping_mul(0x9e37_79b9) >> self.shift) as usize) & !(self.ways - 1)
    }

    #[inline]
    fn locate<B: CodeBus<Stamp = S>>(
        &mut self,
        bus: &mut B,
        pc: u32,
        thumb: bool,
    ) -> Option<usize> {
        let start = self.base(pc, thumb);
        let mut free = None;
        for i in start..start + self.ways {
            match &self.entries[i] {
                Some(b) if b.pc == pc && b.thumb == thumb => {
                    if bus.valid(b.stamp) {
                        return Some(i);
                    }
                    self.stats.invalidations += 1;
                    self.entries[i] = None;
                    free = Some(i);
                    break;
                }
                None if free.is_none() => free = Some(i),
                _ => {}
            }
        }
        let block = Self::compile(bus, pc, thumb)?;
        let slot = if let Some(i) = free {
            i
        } else {
            self.stats.evictions += 1;
            if self.ways == 1 {
                start
            } else {
                let v = &mut self.victims[start / self.ways];
                let i = start + *v as usize;
                *v = (*v + 1) & (self.ways as u8 - 1);
                i
            }
        };
        self.entries[slot] = Some(block);
        self.stats.compiled += 1;
        Some(slot)
    }

    #[inline(never)]
    fn compile<B: CodeBus<Stamp = S>>(bus: &mut B, pc: u32, thumb: bool) -> Option<Block<S>> {
        let stamp = bus.watch(pc)?;
        let mut block = Block {
            pc,
            thumb,
            stamp,
            len: 0,
            ops: [Op::EMPTY; LIMIT],
        };
        let stride = if thumb { 2 } else { 4 };
        let count = ((4096 - (pc & 4095)) / stride).min(LIMIT as u32);
        for n in 0..count {
            let at = pc.wrapping_add(n * stride);
            let Some(word) = bus.fetch_code(at, stride as u8) else {
                break;
            };
            let op = if thumb {
                lower::thumb::<NINE>(at, word)
            } else {
                lower::arm::<NINE>(at, word)
            };
            block.ops[n as usize] = op;
            block.len += 1;
            if op.terminal() {
                break;
            }
        }
        (block.len != 0 && bus.valid(stamp)).then_some(block)
    }

    /// Retire complete instructions until the budget, an event, a halt or an
    /// unmapped fetch. Debit the final instruction's full cost at the caller.
    /// On error prior effects remain committed, and the faulting PC is retained.
    pub fn run<B: CodeBus<Stamp = S>>(
        &mut self,
        cpu: &mut Cpu<NINE>,
        bus: &mut B,
        budget: u32,
    ) -> Result<Run, Fault> {
        let mut out = Run::default();
        let budget = budget.min(u32::MAX - 32);
        if budget == 0 || cpu.halted || bus.event_pending() {
            self.stop = (cpu.r[PC], 0);
            return Ok(out);
        }
        while out.cycles < budget {
            let pc = cpu.r[PC];
            let thumb = cpu.thumb();
            if pc & if thumb { 1 } else { 3 } != 0 {
                self.stop = (pc, out.instructions);
                return Err(Fault {
                    pc,
                    opcode: 0,
                    reason: Reason::MisalignedPc,
                });
            }
            let Some(index) = self.locate(bus, pc, thumb) else {
                break;
            };
            let slot = &mut self.entries[index];
            let Some(b) = slot.as_ref() else { break };
            let stride = if thumb { 2 } else { 4 };
            loop {
                self.stats.blocks += 1;
                let mut expired = false;
                let mut remaining = b.ops[..b.len as usize].iter();
                while let Some(op) = remaining.next() {
                    let (cycles, check) = if op.action == Fallback {
                        let cost = cpu.step_decoded(bus, op.arg).inspect_err(|fault| {
                            self.stop = (fault.pc, out.instructions);
                        })?;
                        self.stats.fallback += 1;
                        if let Some(profile) = &mut self.profile {
                            profile.record(thumb, op.arg);
                        }
                        (cost, true)
                    } else {
                        self.stats.specialized += 1;
                        cpu.r[PC] = cpu.r[PC].wrapping_add(stride);
                        if op.cond != 14 && !cpu.passes(op.cond as u32) {
                            (1, false)
                        } else {
                            execute(cpu, bus, *op, stride)
                        }
                    };
                    out.cycles += cycles;
                    out.instructions += 1;
                    if check {
                        expired = !bus.valid(b.stamp);
                        if cpu.halted || bus.event_pending() {
                            // Recover the source only on exit. A load or firmware
                            // operation may already have changed PC and mode.
                            let index = b.len as u32 - remaining.len() as u32 - 1;
                            self.stop = (pc.wrapping_add(index * stride), out.instructions - 1);
                            if expired {
                                self.stats.invalidations += 1;
                                *slot = None;
                            }
                            return Ok(out);
                        }
                    }
                    if expired || out.cycles >= budget {
                        break;
                    }
                }
                if expired {
                    self.stats.invalidations += 1;
                    *slot = None;
                    break;
                }
                // A taken back-edge to this same block can skip a second lookup.
                // Every memory or system operation has revalidated the stamp.
                if out.cycles >= budget || cpu.r[PC] != pc || cpu.thumb() != thumb {
                    break;
                }
            }
        }
        Ok(out)
    }
}

#[inline]
fn execute<const NINE: bool, B: Bus>(
    p: &mut Cpu<NINE>,
    bus: &mut B,
    op: Op,
    stride: u32,
) -> (u32, bool) {
    let rd = op.rd as usize;
    let a = p.r[op.rn as usize];
    let set = op.flags & FLAGS != 0;
    let mut carry = p.carry();
    let b = if op.flags & REG != 0 {
        let v = p.r[op.arg as usize];
        if op.shift != 0 {
            let result = alu::shift(
                v,
                (op.shift & 3) as u32,
                (op.shift >> 2) as u32,
                false,
                carry,
            );
            carry = result.1;
            result.0
        } else {
            v
        }
    } else {
        if op.flags & ROTATED != 0 {
            carry = op.arg & N != 0;
        }
        op.arg
    };
    let value = match op.action {
        Mov => b,
        Mvn => !b,
        And => a & b,
        Xor => a ^ b,
        Or => a | b,
        Bic => a & !b,
        Add => p.sum(a, b, false, set),
        Sub => p.sum(a, !b, true, set),
        Rsb => p.sum(b, !a, true, set),
        Adc => p.sum(a, b, p.carry(), set),
        Sbc => p.sum(a, !b, p.carry(), set),
        Rsc => p.sum(b, !a, p.carry(), set),
        Tst | Teq => {
            p.logical(if op.action == Tst { a & b } else { a ^ b }, carry);
            return (1, false);
        }
        Cmp | Cmn => {
            let sub = op.action == Cmp;
            p.sum(a, if sub { !b } else { b }, sub, true);
            return (1, false);
        }
        Address => a.wrapping_add(b),
        Jump | Call | Exchange | CallExchange => {
            if matches!(op.action, Call | CallExchange) {
                p.r[LR] = p.r[PC] | u32::from(stride == 2);
            }
            if matches!(op.action, Exchange | CallExchange) {
                p.exchange(b);
            } else {
                p.r[PC] = b;
            }
            return (3, false);
        }
        Load | LoadByte | LoadHalf | LoadSignedByte | LoadSignedHalf | Store | StoreByte
        | StoreHalf | LoadPc => {
            let base = if op.flags & VISIBLE_PC != 0 {
                a.wrapping_add(4)
            } else {
                a
            };
            let end = if op.flags & SUBTRACT_REG != 0 {
                base.wrapping_sub(b)
            } else {
                base.wrapping_add(b)
            };
            let addr = if op.flags & POST != 0 { base } else { end };
            match op.action {
                Load => p.r[rd] = Cpu::<NINE>::word(bus, addr),
                LoadByte => p.r[rd] = bus.read8(addr) as u32,
                LoadHalf => p.r[rd] = Cpu::<NINE>::half(bus, addr, false),
                LoadSignedByte => p.r[rd] = bus.read8(addr) as i8 as i32 as u32,
                LoadSignedHalf => p.r[rd] = Cpu::<NINE>::half(bus, addr, true),
                LoadPc => p.load_pc(Cpu::<NINE>::word(bus, addr)),
                Store => bus.write32(addr & !3, p.r[rd]),
                StoreByte => bus.write8(addr, p.r[rd] as u8),
                _ => bus.write16(addr & !1, p.r[rd] as u16),
            }
            if op.flags & WRITEBACK != 0 {
                p.r[op.rn as usize] = end;
            }
            let cost = match op.action {
                Store | StoreByte | StoreHalf => 2,
                LoadPc => 5,
                _ => 3,
            };
            return (cost, true);
        }
        StoreMany | LoadMany | ReturnMany => {
            return (transfer_list(p, bus, op, a), true);
        }
        Fallback => unreachable!(),
    };
    if set && matches!(op.action, Mov | Mvn | And | Xor | Or | Bic) {
        p.logical(value, carry);
    }
    p.r[rd] = value;
    (1, false)
}

// In list transfers the two small fields hold signed start and end offsets.
// Bit 15 is a possible load of PC and always transfers last.
#[inline]
fn transfer_list<const NINE: bool, B: Bus>(
    p: &mut Cpu<NINE>,
    bus: &mut B,
    op: Op,
    base: u32,
) -> u32 {
    let mut addr = base.wrapping_add_signed(op.shift as i8 as i32) & !3;
    let mut list = op.arg & 0x7fff;
    while list != 0 {
        let reg = list.trailing_zeros() as usize;
        list &= list - 1;
        if op.action == StoreMany {
            bus.write32(addr, p.r[reg]);
        } else {
            p.r[reg] = bus.read32(addr);
        }
        addr = addr.wrapping_add(4);
    }
    if op.flags & WRITEBACK != 0 {
        p.r[op.rn as usize] = base.wrapping_add_signed(op.rd as i8 as i32);
    }
    if op.action == ReturnMany {
        p.load_pc(bus.read32(addr));
    }
    op.arg >> 16
}
