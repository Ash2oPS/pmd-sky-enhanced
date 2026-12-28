//! ARM7TDMI direct-entry boundary probe. No data bus or firmware is attached.
#![forbid(unsafe_code)]

use sky_inspect::Program;
use std::io::{Read, Seek, SeekFrom};

const WINDOW: usize = 256;
const LIMIT: usize = 64;

fn window(p: &Program) -> Result<(u64, usize), &'static str> {
    let size = u32::try_from(p.size).map_err(|_| "oversized program")?;
    let end = p.ram.checked_add(size).ok_or("load overflow")?;
    if (p.entry | p.ram | size) & 3 != 0 || !(p.ram..end).contains(&p.entry) {
        return Err("invalid ARM7 entry");
    }
    let start = p
        .offset
        .checked_add((p.entry - p.ram) as usize)
        .ok_or("offset overflow")?;
    Ok((start as u64, WINDOW.min((end - p.entry) as usize)))
}

#[derive(Debug, PartialEq, Eq)]
enum Boundary {
    Spin,
    ImeWrite { enable: bool },
    OtherStore,
}

// Offset relative to the entry. Only accept unconditional ARM operations
// whose inputs are known. Do not retire a store or an unresolved wait.
fn probe(bytes: &[u8]) -> Result<(usize, usize, Boundary), &'static str> {
    let mut regs = [None; 15];
    let mut pc = 0usize;
    for retired in 0..LIMIT {
        let word = bytes.get(pc..pc + 4).ok_or("outside entry window")?;
        let op = u32::from_le_bytes(word.try_into().map_err(|_| "incomplete word")?);
        let rd = ((op >> 12) & 15) as usize;
        if op >> 24 == 0xea {
            // B with signed imm24 << 2, relative to the visible PC.
            let displacement = ((op << 8) as i32 >> 6) as isize;
            let dest = (pc + 8)
                .checked_add_signed(displacement)
                .ok_or("branch before entry")?;
            if dest == pc {
                return Ok((pc, retired, Boundary::Spin));
            }
            pc = dest;
            continue;
        }
        if op >> 16 == 0xe3a0 && rd < 15 {
            regs[rd] = Some((op & 255).rotate_right(2 * ((op >> 8) & 15)));
        } else if op >> 20 == 0xe58 {
            let read = |r| regs.get(r).copied().flatten().ok_or("unknown register");
            let base = read(((op >> 16) & 15) as usize)?;
            let value = read(rd)?;
            let address = base.checked_add(op & 4095).ok_or("store overflow")?;
            let stop = match address {
                0x0400_0208 => Boundary::ImeWrite {
                    enable: value & 1 != 0,
                },
                _ => Boundary::OtherStore,
            };
            return Ok((pc, retired, stop));
        } else {
            return Err("unsupported ARM7 operation");
        }
        pc += 4;
    }
    Err("instruction budget reached")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(path), Some(hash), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: arm7-entry <image.nds> <expected-sha256>".into());
    };
    let mut file = sky_inspect::open_read_only(path)?;
    let report = sky_inspect::inspect(&mut file)?;
    if !report
        .sha256
        .eq_ignore_ascii_case(hash.to_str().ok_or("invalid digest")?)
        || report.game_code != "C2SP"
        || report.revision != 0
        || !report
            .eu_tables
            .is_some_and(|s| s.known_cartridge_marker && s.inconsistent_scripts == 0)
    {
        return Err("unconfirmed EU profile or digest mismatch".into());
    }
    let (pos, len) = window(&report.arm7)?;
    file.seek(SeekFrom::Start(pos))?;
    let mut bytes = [0; WINDOW];
    let code = &mut bytes[..len];
    file.read_exact(code)?;
    let baseline = probe(code)?;
    let now = std::time::Instant::now();
    for _ in 0..100_000 {
        if probe(std::hint::black_box(code))? != baseline {
            return Err("inconsistent stop".into());
        }
    }
    let (_, retired, boundary) = baseline;
    println!(
        "cpu=ARM7 state=ARM retired={retired} writes=0 stop={boundary:?} samples=100000 elapsed_us={}",
        now.elapsed().as_micros()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(words: &[u32]) -> Result<(usize, usize, Boundary), &'static str> {
        probe(
            &words
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn branch_skips_unknown_word_and_reaches_wait() {
        assert_eq!(
            run(&[0xea00_0000, 0, 0xeaff_fffe]),
            Ok((8, 1, Boundary::Spin))
        );
        assert_eq!(run(&[0xea00_0000]), Err("outside entry window"));
        assert_eq!(run(&[0xeaff_fffd]), Err("branch before entry"));
        assert_eq!(
            run(&[0xe3a0_0000, 0xeaff_fffd]),
            Err("instruction budget reached")
        );
        assert!(run(&[0xee11_0f10]).is_err()); // no ARM9 control service
    }

    #[test]
    fn store_is_classified_before_any_effect() {
        let words = [0xe3a0_6301, 0xe3a0_4001, 0xe586_4208];
        assert_eq!(run(&words), Ok((8, 2, Boundary::ImeWrite { enable: true })));
        assert_eq!(run(&words[1..]), Err("unknown register"));
        assert_eq!(
            run(&[0xe3a0_2000, 0xe582_2000]),
            Ok((4, 1, Boundary::OtherStore))
        );
        assert!(run(&[0xe3a0_f000]).is_err());
    }

    #[test]
    fn entry_is_aligned_contained_and_bounded() {
        let mut p = Program {
            offset: 1024,
            entry: 128,
            ram: 128,
            size: 512,
            overlays: 0,
            compressed_overlays: 0,
            overlay_bases: Default::default(),
        };
        assert_eq!(window(&p), Ok((1024, WINDOW)));
        p.entry = 636;
        assert_eq!(window(&p), Ok((1532, 4)));
        for invalid in [124, 129, 130, 640, u32::MAX] {
            p.entry = invalid;
            assert!(window(&p).is_err());
        }
    }
}
