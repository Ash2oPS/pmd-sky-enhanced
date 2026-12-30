//! Dual-clock scheduler. Both CPUs, peripherals and scanout share one timeline.
//! A host frame never changes the number of cycles scheduled here.
#[cfg(test)]
use crate::hardware::cost::Part;
pub use crate::hardware::{DeviceFault, IoEvent};
pub use crate::world::portrait::Identity as ArtIdentity;
use crate::{
    LINE_CYCLES, LINES,
    boot::Cartridge,
    cpu::{Cpu, Reason},
    hardware::{Hardware, Port},
};
use crate::{
    cpu::translate::{Engine, Stats},
    memory::Stamp,
};
use std::collections::VecDeque;
pub(crate) mod autosave;
mod realtime;
mod resume;
pub mod shortcuts;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use tests::families as family_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Device(DeviceFault),
    Processor(Reason),
    ExecuteOutsideMemory,
    MissingHandler,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    pub nine: bool,
    pub pc: u32,
    pub cycle: u64,
    pub cause: Cause,
}
impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ARM{} pc={:08x} cycle={} {:?}",
            if self.nine { 9 } else { 7 },
            self.pc,
            self.cycle,
            self.cause
        )
    }
}
impl std::error::Error for Stop {}

#[derive(Debug, Clone, Copy)]
pub struct CoreState {
    pub regs: [u32; 16],
    pub cpsr: u32,
    pub sleep: bool,
    pub mask: u32,
    pub flags: u32,
    pub master: bool,
    pub instructions: u64,
    pub interrupts: u64,
    pub calls: [u32; 32],
}

struct Core<const NINE: bool> {
    cpu: Cpu<NINE>,
    credit: i64,
    instructions: u64,
    engine: Engine<NINE, Stamp>,
    translate: bool,
    // Installed on ARM9 only for the duration of a controlled player step.
    clock: Option<Box<realtime::Clock>>,
    // A native animation can outlive a controller or a mode change.
    pending_turn: realtime::PendingTurn,
}
const IRQ_REG: [usize; 6] = [0, 1, 2, 3, 12, 14];
impl<const NINE: bool> Core<NINE> {
    const P: usize = if NINE { 0 } else { 1 };
    const RETURN: u32 = if NINE { 0xffff0100 } else { 0x100 };
    fn new(entry: u32) -> Self {
        let mut cpu = if NINE {
            Cpu::new(entry, 0x03002f7c, 0x03003f80, 0x03003fc0)
        } else {
            Cpu::new(entry, 0x0380fd80, 0x0380ff80, 0x0380ffc0)
        };
        cpu.r[12] = entry;
        cpu.r[14] = entry;
        let engine = Engine::with_layout(if NINE { 16384 } else { 8192 }, 2).expect("fixed layout");
        Self {
            cpu,
            credit: 0,
            instructions: 0,
            engine,
            translate: true,
            clock: None,
            pending_turn: realtime::PendingTurn::default(),
        }
    }
    fn state(&self, h: &Hardware) -> CoreState {
        let p = Self::P;
        CoreState {
            regs: self.cpu.r,
            cpsr: self.cpu.cpsr,
            sleep: self.cpu.halted || h.sleep[p],
            mask: h.irq_mask[p],
            flags: h.irq_flags[p],
            master: h.master[p],
            instructions: self.instructions,
            interrupts: h.irq_count[p],
            calls: h.bios_calls[p],
        }
    }
    #[cold]
    fn stop(h: &Hardware, pc: u32, cause: Cause) -> Stop {
        Stop {
            nine: NINE,
            pc,
            cycle: h.cycle,
            cause,
        }
    }
    fn irq(&mut self, h: &mut Hardware) -> Result<(), Stop> {
        let c = &mut self.cpu;
        let addr = h.irq_base::<NINE>().wrapping_add(4);
        let handler = h.read::<NINE, 4>(addr, false);
        if handler == 0 {
            return Err(Self::stop(h, c.r[15], Cause::MissingHandler));
        }
        c.irq();
        c.r[13] = c.r[13].wrapping_sub(24);
        for (i, k) in IRQ_REG.into_iter().enumerate() {
            h.write::<NINE, 4>(c.r[13].wrapping_add(i as u32 * 4), c.r[k], false);
        }
        c.r[14] = Self::RETURN;
        c.r[15] = handler & !3;
        self.credit -= 12;
        h.irq_count[Self::P] += 1;
        Ok(())
    }

    fn irq_return(&mut self, h: &mut Hardware) -> Result<(), Stop> {
        let c = &mut self.cpu;
        for (i, k) in IRQ_REG.into_iter().enumerate() {
            c.r[k] = h.read::<NINE, 4>(c.r[13].wrapping_add(i as u32 * 4), false);
        }
        c.r[13] = c.r[13].wrapping_add(24);
        // Exception return, including SPSR and the inactive register bank.
        c.step_decoded(&mut Port::<NINE>(h), 0xe25ef004)
            .map_err(|e| Self::stop(h, e.pc, Cause::Processor(e.reason)))?;
        self.credit -= 10;
        if h.wait_mask[Self::P] != 0 {
            h.check_wait::<NINE>(false);
        }
        Ok(())
    }

    #[inline]
    fn wake_pending(h: &Hardware) -> bool {
        let p = Self::P;
        h.irq_flags[p] & h.irq_mask[p] != 0 && (h.master[p] || !NINE)
    }

    #[inline]
    fn idle(&self, h: &Hardware) -> bool {
        self.credit == 0 && (self.cpu.halted || h.sleep[Self::P]) && !Self::wake_pending(h)
    }

    #[inline]
    fn run(&mut self, h: &mut Hardware, n: u32) -> Result<(), Stop> {
        let p = Self::P;
        self.credit += i64::from(n) * if NINE { 2 } else { 1 };
        while self.credit > 0 {
            if Self::wake_pending(h) {
                h.sleep[p] = false;
                self.cpu.halted = false;
                if h.master[p] && self.cpu.cpsr & 0x80 == 0 {
                    self.irq(h)?;
                    continue;
                }
            }
            if self.cpu.halted || h.sleep[p] {
                self.credit = 0;
                break;
            }
            let pc = self.cpu.r[15];
            if pc == Self::RETURN && self.cpu.cpsr & 31 == 0x12 {
                self.irq_return(h)?;
                continue;
            }
            h.pc[p] = pc;
            if self.translate && h.diag_limit == 0 {
                let result =
                    self.engine
                        .run(&mut self.cpu, &mut Port::<NINE>(h), self.credit as u32);
                if h.fault.is_some() || result.is_err() {
                    let (_, prefix) = self.engine.stop_point();
                    self.instructions += u64::from(prefix);
                }
                if let Some(reason) = h.fault {
                    return Err(Self::stop(
                        h,
                        self.engine.stop_point().0,
                        Cause::Device(reason),
                    ));
                }
                let retired =
                    result.map_err(|e| Self::stop(h, e.pc, Cause::Processor(e.reason)))?;
                if retired.instructions != 0 {
                    self.credit -=
                        i64::from(retired.cycles) + i64::from(std::mem::take(&mut h.delay[p]));
                    self.instructions += u64::from(retired.instructions);
                    continue;
                }
            }
            if NINE
                && let Some(game) = h.families.as_mut()
                && !self.cpu.thumb()
                && crate::families::boundary(pc)
            {
                game.dispatch(&mut h.mem, &mut self.cpu.r);
                if self.cpu.r[15] != pc {
                    continue;
                }
            }
            if NINE && h.arm9_boundary.is_some() && !self.cpu.thumb() && realtime::boundary(pc) {
                if !self.pending_turn.complete(h, &mut self.cpu.r)
                    && let Some(clock) = self.clock.as_mut()
                {
                    clock.dispatch(h, &mut self.cpu.r, &mut self.pending_turn);
                }
                if self.cpu.r[15] != pc {
                    // A completed callback resumes through normal dispatch,
                    // including interrupt and physical mapping checks.
                    continue;
                }
            }
            let Some(i) = h.mem.offset::<NINE>(pc, true, false) else {
                return Err(Self::stop(h, pc, Cause::ExecuteOutsideMemory));
            };
            let op = if self.cpu.thumb() {
                h.mem.load::<2>(i)
            } else {
                h.mem.load::<4>(i)
            };
            let result = self.cpu.step_decoded(&mut Port::<NINE>(h), op);
            if let Some(reason) = h.fault {
                return Err(Self::stop(h, pc, Cause::Device(reason)));
            }
            let cycles = result.map_err(|e| Self::stop(h, e.pc, Cause::Processor(e.reason)))?;
            self.credit -= i64::from(cycles) + i64::from(std::mem::take(&mut h.delay[p]));
            self.instructions += 1;
        }
        Ok(())
    }
}

pub struct Machine {
    a: Core<true>,
    b: Core<false>,
    hw: Hardware,
    failed: Option<Stop>,
    bus_quantum: u32,
    resume: Option<resume::Requested>,
}

impl Machine {
    pub fn new(cart: Cartridge) -> Self {
        Self::with_audio_profile(cart, Default::default())
    }
    pub fn with_audio_profile(cart: Cartridge, profile: crate::sound::AudioProfile) -> Self {
        Self {
            a: Core::new(cart.arm9.entry),
            b: Core::new(cart.arm7.entry),
            hw: Hardware::new(cart, profile),
            failed: None,
            bus_quantum: 32,
            resume: None,
        }
    }
    pub fn fingerprint(&self) -> [u8; 32] {
        self.hw.cart.fingerprint
    }

    pub fn has_families(&self) -> bool {
        self.hw.cart.has_families()
    }

    pub(crate) fn restore_effects(&mut self, details: &crate::summary::SaveDetails) {
        if let (Some(game), Some(effects), Some(dungeon), Some(floor)) = (
            &mut self.hw.families,
            details.effects,
            details.dungeon,
            details.floor,
        ) && let Ok(number) = u8::try_from(floor.unsigned_abs())
        {
            game.pending = Some((u16::from_le_bytes([dungeon, number]), effects));
        }
    }

    /// The launcher borrows only named files in the already checked cartridge.
    pub(crate) fn menu_file(&self, directory: &[u8], name: &[u8]) -> Option<&[u8]> {
        crate::world::portrait::nitro::file(&self.hw.cart.bytes, directory, name)
    }

    /// Discard the entire guest session when returning to the launcher. No
    /// live memory or pending button state survives into the new machine.
    pub fn into_cartridge(self) -> Cartridge {
        self.hw.cart
    }
    pub fn overlay_catalogue(&self) -> &[crate::boot::Overlay] {
        &self.hw.cart.overlays
    }
    pub fn frames(&self) -> u64 {
        self.hw.frame
    }
    pub fn translation_stats(&self) -> [Stats; 2] {
        [self.a.engine.stats, self.b.engine.stats]
    }
    pub fn configure_cache(
        &mut self,
        capacity: usize,
        ways: usize,
        profile: bool,
    ) -> Option<usize> {
        let mut a = Engine::with_layout(capacity, ways)?;
        let mut b = Engine::with_layout(capacity, ways)?;
        let total = a.cache_bytes() + b.cache_bytes();
        if profile {
            a.profile = Some(Default::default());
            b.profile = Some(Default::default());
        }
        self.a.engine = a;
        self.b.engine = b;
        Some(total)
    }
    pub fn fallback_profiles(&self) -> [Option<&crate::cpu::translate::Fallbacks>; 2] {
        [
            self.a.engine.profile.as_ref(),
            self.b.engine.profile.as_ref(),
        ]
    }
    pub fn set_translation(&mut self, enabled: bool) {
        self.a.translate = enabled;
        self.b.translate = enabled;
    }
    pub fn cycles(&self) -> u64 {
        self.hw.cycle
    }
    pub fn words_read(&self) -> u64 {
        self.hw.reads
    }
    pub fn geometry_writes(&self) -> &[u64; 128] {
        &self.hw.geometry
    }
    pub fn register9(&self, off: usize) -> Option<u32> {
        (off <= 0x1ffc && off.is_multiple_of(4)).then(|| self.hw.io[0].w(off))
    }
    pub fn cores(&self) -> [CoreState; 2] {
        [self.a.state(&self.hw), self.b.state(&self.hw)]
    }
    pub fn peek<const NINE: bool>(&self, addr: u32, width: u8) -> Option<u32> {
        self.hw.mem.peek::<NINE>(addr, width)
    }
    /// Read the selected party only at an already identified save boundary.
    pub(crate) fn party_table(&self) -> Option<&[u8]> {
        let ram = &self.hw.mem.bytes;
        if crate::boot::word(ram, 0xb138c) != 0x022a_c720 {
            return None;
        }
        ram.get(0x2ac720..0x2ac720 + 0x99a8)
    }
    /// Read only the ARM9 graphics apertures, without causing a bus transfer.
    pub fn peek_video(&self, addr: u32) -> Option<u8> {
        matches!(addr >> 24, 5..=7).then(|| self.hw.video.read8(true, addr))
    }
    pub fn display_control(&self) -> [u32; 3] {
        [
            self.hw.io[0].w(0),
            self.hw.io[0].w(0x1000),
            self.hw.io[0].w(0x304),
        ]
    }
    /// Resolve an apparent monster record without exposing cartridge bytes.
    pub fn art_identity(&self, kind: u16) -> Option<ArtIdentity> {
        crate::world::portrait::identity(&self.hw.cart.bytes, kind)
    }

    /// The additional species use stand-ins from the supplied cartridge.
    /// An actual portrait of the selected form is preferable in fill mode.
    pub fn uses_portrait_standin(&self, kind: u16) -> bool {
        self.hw.cart.has_families() && matches!(kind, 537..=551 | 1137..=1151)
    }

    /// The caller owns a buffer of 40 x 40 straight-alpha ARGB pixels.
    /// No guest read, implicit expression fallback or mutation on failure.
    pub fn portrait(&self, kind: u16, expression: u8, dst: &mut [u32]) -> bool {
        if expression == 0 {
            crate::world::portrait::read(&self.hw.cart.bytes, kind, dst)
        } else {
            crate::world::portrait::emotion(&self.hw.cart.bytes, kind, expression, dst)
        }
    }

    pub fn save(&self) -> &[u8] {
        self.hw.spi.save()
    }
    pub fn save_idle(&self) -> bool {
        self.hw.spi.backup_idle() && self.hw.serial_idle()
    }
    pub fn set_audio_profile(&mut self, profile: crate::sound::AudioProfile) {
        self.hw.sound.set_profile(profile);
    }
    pub fn samples(&self) -> &[i16] {
        self.hw.sound.samples()
    }
    pub fn revision(&self) -> u64 {
        self.hw.spi.revision()
    }
    pub fn completed_write(&self) -> Option<(usize, usize)> {
        self.hw.spi.last_write()
    }
    pub fn load_save(&mut self, data: &[u8]) -> bool {
        self.hw.cycle == 0 && self.failed.is_none() && self.hw.spi.load_save(data)
    }
    pub fn screens(&self) -> (&[u32], &[u32]) {
        self.hw.video.screens()
    }

    pub(crate) fn preview_warnings(&mut self, warnings: &[crate::video::Warning]) {
        self.hw.video.set_warnings(
            warnings,
            &self.hw.mem.bytes[..crate::boot::RAM],
            &self.hw.io[0],
        );
    }

    /// Only the root menu may hand control back to the slot selector.
    /// A controls page alone is also visible during ordinary play. Require
    /// both visible panels, the opening instructions and a root item.
    pub fn at_main_menu(&self) -> bool {
        let (top, bottom) = self.screens();
        if self.failed.is_some() || !self.save_idle() || self.frames() == 0 {
            return false;
        }
        let Some(face) = crate::world::letters::Letters::read(&self.hw.mem.bytes) else {
            return false;
        };
        let mut rows = [0; 224 * 13];
        face.rows(&mut rows);
        let matches = |screen: &[u32], mut x: usize, y: usize, label: &[u8]| {
            for byte in label {
                let i = (usize::from(*byte) - 32) * 13;
                let width = usize::from(rows[i]);
                for dy in 0..12 {
                    let bits = rows[i + dy + 1];
                    for dx in 0..width {
                        let at = (y + dy) * crate::WIDTH + x + dx;
                        if (screen[at] == u32::MAX) != (bits & (1 << dx) != 0) {
                            return false;
                        }
                    }
                }
                x += width;
            }
            true
        };
        matches(top, 102, 18, b"Commandes")
            && matches(top, 28, 44, b"D\xe9placer le curseur")
            && (matches(bottom, 29, 18, b"Nouvelle partie")
                || matches(bottom, 29, 18, b"Continuer"))
    }
    pub fn trace_io(&mut self, limit: usize, from: u64, until: u64) {
        self.hw.diag_limit = limit.min(1_000_000);
        self.hw.diag_start = from;
        self.hw.diag_end = until;
        self.hw.diag.clear();
        self.hw.diag.reserve(self.hw.diag_limit);
    }
    pub fn events(&self) -> &VecDeque<IoEvent> {
        &self.hw.diag
    }

    /// Reference timing for register accesses. Charge each instruction's
    /// effects at the start of its guest bus clock. Advance peripherals before
    /// either CPU can observe the next clock. This preserves instruction debt
    /// and the ARM9-first policy, without modeling sub-cycle arbitration.
    /// The player uses batches of up to 32 clocks for active CPUs by default.
    pub fn set_precise_bus(&mut self, enabled: bool) {
        self.bus_quantum = if enabled { 1 } else { 32 };
    }

    fn interval(&mut self, mut left: u32) -> Result<(), Stop> {
        while left != 0 {
            let n = if left > self.bus_quantum
                && self.bus_quantum > 1
                && self.a.idle(&self.hw)
                && self.b.idle(&self.hw)
            {
                self.hw.idle_span(left, self.bus_quantum)
            } else {
                left.min(self.bus_quantum)
            };
            #[cfg(test)]
            let t = {
                self.hw.meter.advance();
                self.hw
                    .meter
                    .start(Part::Nine)
                    .map(|instant| (self.a.cpu.r[15], self.a.instructions, instant))
            };
            self.a.run(&mut self.hw, n)?;
            #[cfg(test)]
            self.hw.meter.nine(t, self.a.instructions);
            #[cfg(test)]
            let t = self.hw.meter.start(Part::Seven);
            self.b.run(&mut self.hw, n)?;
            #[cfg(test)]
            self.hw.meter.stop(Part::Seven, t);
            #[cfg(test)]
            let t = self.hw.meter.start(Part::Devices);
            self.hw.advance(n);
            #[cfg(test)]
            self.hw.meter.stop(Part::Devices, t);
            if let Some(cause) = self.hw.fault {
                return Err(Core::<true>::stop(
                    &self.hw,
                    self.a.cpu.r[15],
                    Cause::Device(cause),
                ));
            }
            left -= n;
        }
        Ok(())
    }
    fn scan(&mut self) -> Result<(), Stop> {
        for line in 0..LINES as usize {
            self.hw.line_start(line);
            self.interval(1606)?;
            self.hw.hblank(0, line);
            self.interval(7)?;
            self.hw.hblank(1, line);
            self.interval(LINE_CYCLES - 1613)?;
        }
        self.hw.frame += 1;
        Ok(())
    }
    /// Sample a host-only camera, then execute exactly one native step.
    /// An empty list uses native pixels. The role may still route the two panels.
    pub fn frame_present(
        &mut self,
        pressed: u16,
        touch: Option<(u8, u8)>,
        stage: &mut crate::video::presentation::DisplayList,
        target: crate::video::presentation::Surface,
    ) -> Result<(), Stop> {
        stage.prepare(
            &mut self.hw.video,
            &self.hw.mem.bytes[..crate::boot::RAM],
            &self.hw.io[0],
            self.hw.frame,
            target,
        );
        let result = self.frame(pressed, touch, true);
        if result.is_ok() {
            stage.finish(&mut self.hw.video);
        } else {
            stage.cancel(&mut self.hw.video);
        }
        result
    }

    /// Bits set mean pressed. Touch, if present, is in lower LCD coordinates.
    pub fn frame(
        &mut self,
        pressed: u16,
        touch: Option<(u8, u8)>,
        render: bool,
    ) -> Result<(), Stop> {
        if let Some(stop) = self.failed {
            return Err(stop);
        }
        if self.hw.arm9_boundary.is_some() && self.a.clock.is_none() {
            if !self.a.pending_turn.pending(&self.hw) {
                self.hw.arm9_boundary = None;
            }
            self.preview_warnings(&[]);
        }
        self.hw.sound.clear_samples();
        let (pressed, render) = self.resume_input(pressed, touch, render);
        self.hw.buttons(pressed, touch.filter(|p| p.1 < 192));
        self.hw.render = render;
        let step = self.scan();
        self.failed = step.err();
        step
    }
}
