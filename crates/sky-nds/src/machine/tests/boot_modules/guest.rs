//! A normal session with no input. Observe two early module deliveries and
//! the first branch into the second. Never write to the guest from the test.
use super::*;

struct Delivery {
    base: u32,
    disk: std::ops::Range<usize>,
    ram: std::ops::Range<usize>,
    bss_end: usize,
    pages: Vec<Stamp>,
    complete: Option<u64>,
}

impl Delivery {
    fn watch(m: &mut Machine, index: usize) -> Self {
        // Recompute the footprint independently from the raw table, not
        // from the loader's result. The image was verified before this run.
        let cart = &m.hw.cart;
        let metadata = word(&cart.bytes, 0x50) as usize + 32 * index;
        let allocation = word(&cart.bytes, 0x48) as usize + 8 * index;
        let table = |at| word(&cart.bytes, metadata + at);
        let disk =
            word(&cart.bytes, allocation) as usize..word(&cart.bytes, allocation + 4) as usize;
        let base = table(4);
        let start = (base - MAIN) as usize;
        let ram = start..start + disk.len();
        let bss_end = ram.end + table(12) as usize;
        let reported = &cart.overlays[index];
        assert!(!reported.vacant && reported.target.start == base && reported.source == disk);
        assert!(
            reported.target.end == base + table(8) && reported.bss_end == MAIN + bss_end as u32
        );
        assert!(cart.bytes[disk.clone()] != m.hw.mem.bytes[ram.clone()]);
        let pages = ((base & !4095)..reported.target.end)
            .step_by(4096)
            .map(|addr| m.hw.mem.watch::<true>(addr).unwrap())
            .collect();
        Self {
            base,
            disk,
            ram,
            bss_end,
            pages,
            complete: None,
        }
    }

    fn observe(&mut self, m: &Machine) {
        if self.complete.is_some() {
            return;
        }
        let data = &m.hw.cart.bytes[self.disk.clone()];
        let ram = &m.hw.mem.bytes[self.ram.clone()];
        if ram[ram.len() - 32..] != data[data.len() - 32..] || data != ram {
            return;
        }
        self.complete = Some(m.cycles());
        assert!(self.pages.iter().all(|&stamp| !m.hw.mem.valid(stamp)));
        assert!(
            m.hw.mem.bytes[self.ram.end..self.bss_end]
                .iter()
                .all(|&b| b == 0)
        );
    }
}

fn witness(mut m: Machine, translated: bool) -> [u64; 3] {
    m.set_translation(translated);
    m.set_precise_bus(true);
    let cart = &m.hw.cart;
    for (header, cpu) in [(0x20, 0), (0x30, 1)] {
        let start = word(&cart.bytes, header) as usize;
        let entry = word(&cart.bytes, header + 4);
        let load = word(&cart.bytes, header + 8);
        let instruction = word(&cart.bytes, start + (entry - load) as usize);
        let visible = if cpu == 0 {
            m.peek::<true>(entry, 4)
        } else {
            m.peek::<false>(entry, 4)
        };
        assert!(m.cores()[cpu].regs[15] == entry && visible == Some(instruction));
    }
    let start = Instant::now();
    for _ in 0..23 {
        assert!(m.frame(0, None, false).is_ok());
    }
    let mut first = Delivery::watch(&mut m, 10);
    let mut second = Delivery::watch(&mut m, 34);
    for _ in 23..35 {
        m.hw.sound.clear_samples();
        for line in 0..263 {
            m.hw.line_start(line);
            for tick in 0..2130 {
                if tick == 1606 {
                    m.hw.hblank(0, line);
                }
                if tick == 1613 {
                    m.hw.hblank(1, line);
                }
                let from = m.a.cpu.r[15];
                let arm = !m.a.cpu.thumb();
                assert!(m.interval(1).is_ok());
                first.observe(&m);
                second.observe(&m);
                let pc = m.a.cpu.r[15];
                if !second.ram.contains(&(pc.wrapping_sub(MAIN) as usize)) {
                    continue;
                }
                let loaded = [
                    first.complete.unwrap(),
                    second.complete.unwrap(),
                    m.cycles(),
                ];
                assert!(loaded[0] < loaded[1] && loaded[1] < loaded[2]);
                let bus = Port::<true>(&mut m.hw);
                let call = bus.fetch_code(from, 4).unwrap();
                assert!(arm && call >> 24 == 0xeb && !m.a.cpu.thumb());
                let displacement =
                    i64::from(call & 0x00ff_ffff) - i64::from(call & 0x0080_0000 != 0) * 0x100_0000;
                let branch = i64::from(from) + 8 + displacement * 4;
                assert!(i64::from(pc) == branch && pc == second.base && m.a.cpu.r[14] == from + 4);
                assert!(bus.fetch_code(pc, 4) == Some(word(&bus.0.cart.bytes, second.disk.start)));
                assert!(
                    bus.0.mem.bytes[second.ram.clone()] == bus.0.cart.bytes[second.disk.clone()]
                );
                assert!(
                    bus.0.mem.bytes[second.ram.end..second.bss_end]
                        .iter()
                        .all(|&b| b == 0)
                );
                println!(
                    "translated={translated} pages={} completed_and_entered={loaded:?} elapsed_us={}",
                    first.pages.len() + second.pages.len(),
                    start.elapsed().as_micros()
                );
                return loaded;
            }
        }
        m.hw.frame += 1;
    }
    panic!("no entry into the second monitored module within the boot budget");
}

#[test]
#[ignore = "explicit local C2SP image and SHA-256"]
fn private_eu_modules() {
    let path = std::env::var_os("SKY_CONTROL_IMAGE").unwrap();
    let digest = std::env::var("SKY_CONTROL_SHA").unwrap();
    let run = |translated| {
        let cart = Cartridge::open(std::path::Path::new(&path), &digest).unwrap();
        witness(Machine::new(cart), translated)
    };
    assert_eq!(run(false), run(true));
}
