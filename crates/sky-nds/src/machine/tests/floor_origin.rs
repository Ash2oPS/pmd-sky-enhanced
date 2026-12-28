//! Read-only first-floor comparison. No coordinates, contents, RNG values,
//! names or fingerprints are printed, persisted or fed to the simulation.
use super::menu_video::replay;
use super::*;
use crate::boot::{RAM, half, word};
use crate::hardware::Effect;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Instant;

const START: usize = 26_500;
const ARRIVAL: usize = 27_251;
const END: usize = 27_401;
const RNG: usize = 0x354170;
const CELLS: usize = 0x40e0;
const COUNT: usize = 56 * 32;
const TABLE: usize = 0x12b28;
const ENTITY: usize = TABLE + 0x2a4;
const ITEMS: usize = 0x3e40;
const GEN: usize = 0x40c4;
type Key = [u8; 32];

#[cfg(test)]
mod tests;

#[derive(Clone, PartialEq, Eq)]
struct Layout {
    terrain: Key,
    visibility: Key,
    undiscovered: Key,
    placements: Key,
    items: Key,
    actors: Key,
}

fn scene(ram: &[u8]) -> Option<(u32, &[u8])> {
    let base = word(ram, 0x354138);
    if word(ram, 0xafad4) != 14
        || base != word(ram, 0x35413c)
        || !(0x0209_0000..0x022d_cb80).contains(&base)
        || !base.is_multiple_of(4)
    {
        return None;
    }
    let start = (base - MAIN) as usize;
    let data = ram.get(..0x2dcb80)?.get(start..start + 0x1a21c)?;
    (data[0x749] == 1).then_some((base, data))
}

fn index(data: &[u8], at: usize) -> Option<usize> {
    let (x, y) = (usize::from(half(data, at)), usize::from(half(data, at + 2)));
    (x < 56 && y < 32).then_some(y * 56 + x)
}

// Independently cross-reference both directions of the occupancy relation.
fn validate(base: u32, data: &[u8]) {
    let mut occupied = [false; 149];
    let mut undiscovered = false;
    for cell in 0..COUNT {
        let at = CELLS + 20 * cell;
        assert!(
            word(data, 0xd2e4 + 4 * cell) == base + at as u32,
            "tile pointer"
        );
        undiscovered |= half(data, at + 2) == 0;
        for field in [12, 16] {
            let ptr = word(data, at + field);
            if ptr == 0 {
                continue;
            }
            let rel = ptr.checked_sub(base + ENTITY as u32).expect("entity range") as usize;
            let n = rel / 184;
            assert!(
                rel.is_multiple_of(184) && n < occupied.len() && !occupied[n],
                "unique occupancy"
            );
            let entity = ENTITY + rel;
            assert!(index(data, entity + 4) == Some(cell), "inverse position");
            let kind = word(data, entity);
            assert!(
                kind != 0 && (kind == 1) == (field == 12),
                "wrong entity group"
            );
            occupied[n] = true;
        }
    }
    assert!(
        undiscovered && occupied[0] && occupied[1],
        "missing visibility or team"
    );
    for (n, present) in occupied.into_iter().enumerate() {
        let entity = ENTITY + 184 * n;
        let kind = word(data, entity);
        assert!(present == (kind != 0), "unbound entity");
        if !present {
            continue;
        }
        let ptr = base + entity as u32;
        if n < 20 {
            assert!(
                kind == 1 && word(data, TABLE + 4 * n) == ptr,
                "monster link"
            );
            assert!(
                word(data, entity + 0xb4) == base + (0x7f4 + 0x240 * n) as u32,
                "monster record"
            );
        } else if n < 84 {
            let slot = n - 20;
            let info = ITEMS + 6 * slot;
            assert!(
                kind == 3 && word(data, TABLE + 0xa0 + 4 * slot) == ptr,
                "item link"
            );
            assert!(
                word(data, entity + 0xb4) == base + info as u32 && data[info] & 1 == 1,
                "item record"
            );
        }
    }
    let spawn = index(data, GEN + 0x8c1c).expect("missing spawn");
    let stairs = index(data, GEN + 0x8c20).expect("missing exit");
    assert!(
        spawn != stairs && index(data, ENTITY + 4) == Some(spawn),
        "unexpected movement"
    );
}

fn layout(data: &[u8]) -> Layout {
    let mut terrain = Sha256::new();
    let mut visibility = Sha256::new();
    let mut undiscovered = Sha256::new();
    let mut placements = Sha256::new();
    let mut actors = Sha256::new();
    let mut items = Sha256::new();
    for (i, cell) in data[CELLS..CELLS + 20 * COUNT]
        .as_chunks::<20>()
        .0
        .iter()
        .enumerate()
    {
        terrain.update(&cell[..2]);
        terrain.update(&cell[7..12]);
        visibility.update(&cell[2..6]);
        placements.update(&cell[12..20]);
        if half(cell, 2) == 0 {
            undiscovered.update((i as u16).to_le_bytes());
            undiscovered.update(cell);
        }
    }
    placements.update(&data[GEN + 0x8c1c..GEN + 0x8c24]);
    for n in 0..149 {
        let e = ENTITY + n * 184;
        placements.update(&data[e..e + 8]);
        placements.update([data[e + 0x20]]);
        if n < 20 && word(data, e) == 1 {
            let info = 0x7f4 + 0x240 * n;
            actors.update([n as u8]);
            actors.update(&data[info..info + 0x20]);
        }
        if (20..84).contains(&n) {
            let info = ITEMS + (n - 20) * 6;
            items.update(&data[e..e + 8]);
            items.update(&data[info..info + 6]);
        }
    }
    Layout {
        terrain: terrain.finalize().into(),
        visibility: visibility.finalize().into(),
        undiscovered: undiscovered.finalize().into(),
        placements: placements.finalize().into(),
        actors: actors.finalize().into(),
        items: items.finalize().into(),
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Trace {
    global: Vec<u16>,
    generator: Vec<Option<[u8; 40]>>,
    writes: Vec<(usize, u64, usize, bool, u8, u8, u32)>,
    draws: Vec<(usize, u8, u32)>,
    layouts: Vec<Option<Layout>>,
}

fn run(branch: char, cached: bool) -> Trace {
    let source = std::env::var_os(format!("SKY_START_{branch}")).unwrap();
    let inputs = replay(Path::new(&source), END);
    let image = std::env::var_os("SKY_START_IMAGE").unwrap();
    let sha = std::env::var("SKY_START_SHA").unwrap();
    let mut m = Machine::new(Cartridge::open(Path::new(&image), &sha).unwrap());
    m.set_translation(cached);
    let mut trace = Trace {
        global: Vec::with_capacity(END),
        generator: Vec::new(),
        writes: Vec::new(),
        draws: Vec::new(),
        layouts: Vec::new(),
    };
    let mut peak = 0;
    let mut draws = [0usize; 6];
    let mut unmatched_frames = 0;
    let mut partial = 0;
    let start = Instant::now();
    for (i, (keys, touch)) in inputs.into_iter().enumerate() {
        let frame = i + 1;
        if frame == START {
            m.hw.audit = Some(Vec::new());
        }
        let mut last = *m.hw.mem.bytes[RNG..].first_chunk::<40>().unwrap();
        assert!(m.frame(keys, touch, false).is_ok(), "frame {frame}");
        assert!(m.revision() == 0 && m.cycles() == frame as u64 * 560190);
        let ram = &m.hw.mem.bytes[..RAM];
        trace.global.push(half(ram, 0xaf7cc));
        if frame < START {
            continue;
        }
        let live = word(ram, 0xafad4) == 14;
        let rows = m.hw.audit.as_mut().unwrap();
        peak = peak.max(rows.len());
        if live {
            for &(cycle, p, effect) in rows.iter() {
                if let Effect::Data {
                    backing: Some(address),
                    width,
                    dma,
                    value,
                    write: true,
                    ..
                } = effect
                    && let Some(offset) = address.checked_sub(RNG as u32)
                    && offset < 40
                {
                    let at = offset as usize;
                    let len = usize::from(width);
                    assert!(matches!(len, 1 | 2 | 4) && at.is_multiple_of(len) && at + len <= 40);
                    let slot = (offset / 4) as usize;
                    if width != 4 {
                        partial += 1;
                    }
                    if width == 4 && !dma && p == 0 && (slot == 3 || slot >= 5) {
                        let add = if slot == 3 { 1 } else { 2_531_011 };
                        if word(&last, at)
                            .wrapping_mul(1_566_083_941)
                            .wrapping_add(add)
                            == value
                        {
                            draws[if slot == 3 { 0 } else { slot - 4 }] += 1;
                            trace.draws.push((frame, slot as u8, value));
                        }
                    }
                    last[at..at + len].copy_from_slice(&value.to_le_bytes()[..len]);
                    assert!(trace.writes.len() < 1_000_000);
                    trace
                        .writes
                        .push((frame, cycle, p, dma, offset as u8, width, value));
                }
            }
            if last != ram[RNG..RNG + 40] {
                println!("missing_generator_write_at_frame={frame}");
                unmatched_frames += 1;
            }
        }
        rows.clear();
        trace
            .generator
            .push(live.then(|| *ram[RNG..].first_chunk::<40>().unwrap()));
        let current = scene(ram);
        trace.layouts.push(current.map(|(_, d)| layout(d)));
        if matches!(frame, ARRIVAL | END) {
            validate_scene(current, frame);
        }
    }
    println!(
        "branch={branch} translated={cached} ms={} writes={} short_writes={partial} draw_matches={} active_lanes={} first_scene={:?} peak_events={peak} unmatched_frames={unmatched_frames}",
        start.elapsed().as_millis(),
        trace.writes.len(),
        draws.iter().sum::<usize>(),
        draws.iter().filter(|&&v| v != 0).count(),
        trace
            .layouts
            .iter()
            .position(Option::is_some)
            .map(|i| i + START)
    );
    assert!(
        draws[0] > 0 && draws[1..].iter().any(|&v| v > 0),
        "missing generator evidence"
    );
    assert!(
        trace.layouts[0].is_none() && trace.generator[0].is_none(),
        "window starts too late"
    );
    assert_eq!(unmatched_frames, 0, "incomplete generator observation");
    trace
}

fn validate_scene(current: Option<(u32, &[u8])>, frame: usize) {
    let (base, data) = current.unwrap_or_else(|| panic!("no floor at {frame}"));
    validate(base, data);
}

fn first<T: PartialEq>(a: &[T], b: &[T]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(a, b)| a != b)
        .or_else(|| (a.len() != b.len()).then_some(a.len().min(b.len())))
}

fn compare(a: &Trace, b: &Trace) {
    let global = first(&a.global, &b.global).map(|i| i + 1);
    let rng = first(&a.generator, &b.generator).map(|i| i + START);
    let write = first(&a.writes, &b.writes)
        .map(|i| (i, a.writes.get(i).or_else(|| b.writes.get(i)).unwrap().0));
    println!("global={global:?} dungeon={rng:?} writes={write:?}");
    let index = a
        .draws
        .iter()
        .zip(&b.draws)
        .position(|(x, y)| (x.1, x.2) != (y.1, y.2))
        .or_else(|| (a.draws.len() != b.draws.len()).then_some(a.draws.len().min(b.draws.len())));
    let draw = index.map(|i| (i, a.draws.get(i).or_else(|| b.draws.get(i)).unwrap().0));
    println!("first_draw={draw:?}");
    for (label, f) in [
        ("terrain", (|s: &Layout| s.terrain) as fn(&Layout) -> Key),
        ("visibility", |s: &Layout| s.visibility),
        ("undiscovered", |s: &Layout| s.undiscovered),
        ("positions", |s: &Layout| s.placements),
        ("items", |s: &Layout| s.items),
        ("actors", |s: &Layout| s.actors),
    ] {
        let diff = a
            .layouts
            .iter()
            .zip(&b.layouts)
            .position(|(x, y)| x.as_ref().map(f) != y.as_ref().map(f))
            .map(|i| i + START);
        println!("first_{label}={diff:?}");
    }
}

#[test]
#[ignore = "two explicit private French origins"]
fn private_floors() {
    std::thread::scope(|s| {
        let (a, b) = (s.spawn(|| run('A', true)), s.spawn(|| run('B', true)));
        let (a, b) = (a.join().unwrap(), b.join().unwrap());
        compare(&a, &b);
        let (x, y) = (s.spawn(|| run('A', false)), s.spawn(|| run('B', false)));
        let (x, y) = (x.join().unwrap(), y.join().unwrap());
        compare(&a, &x);
        compare(&b, &y);
        assert!(a == x && b == y);
        assert!(a.draws != b.draws && a.global != b.global);
        let left = a.layouts[ARRIVAL - START].as_ref().unwrap();
        let right = b.layouts[ARRIVAL - START].as_ref().unwrap();
        assert!(
            left.terrain != right.terrain
                && left.placements != right.placements
                && left.items != right.items
        );
        assert!(left.undiscovered != right.undiscovered && left.actors != right.actors);
        // Corrupt observations only. A matching later state must not hide a
        // transient mismatch in the draw stream or on an undiscovered tile.
        let mut mutated = a.layouts.clone();
        mutated[ARRIVAL - START].as_mut().unwrap().undiscovered[0] ^= 1;
        assert_eq!(first(&a.layouts, &mutated), Some(ARRIVAL - START));
        let mut changed = b.draws.clone();
        changed[1].2 ^= 1;
        assert_eq!(first(&b.draws, &changed), Some(1));
    });
}
