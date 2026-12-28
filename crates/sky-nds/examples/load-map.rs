//! Private, read-only cross-check of the original European load catalogue.
//! Nothing in this inventory confers execution rights on a mapped range.
use sky_nds::boot::{Cartridge, IMAGE_SIZE, MAIN, Overlay, Segment};
use std::io::{self, Read, Write};
use std::ops::Range;

const COUNT: usize = 36;

fn require(ok: bool, reason: &'static str) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, reason))
    }
}

// Use a second, bounded reader rather than the loader's header and FAT helpers.
fn words<const N: usize>(image: &[u8], offset: usize) -> io::Result<[u32; N]> {
    let mut record = image.get(offset..).ok_or(io::ErrorKind::UnexpectedEof)?;
    let mut fields = [0; N];
    for field in &mut fields {
        let mut bytes = [0; 4];
        record.read_exact(&mut bytes)?;
        *field = u32::from_le_bytes(bytes);
    }
    Ok(fields)
}

fn range(start: u32, length: u32, limit: u32) -> io::Result<Range<u32>> {
    let end = start
        .checked_add(length)
        .ok_or(io::ErrorKind::InvalidData)?;
    require(length != 0 && end <= limit, "invalid section")?;
    Ok(start..end)
}

fn separate(a: &Range<u32>, b: &Range<u32>) -> io::Result<()> {
    require(a.end <= b.start || b.end <= a.start, "overlapping sections")
}

fn program([offset, entry, base, size]: [u32; 4], used: u32) -> io::Result<Segment> {
    let disk = range(offset, size, used)?;
    let target = range(base, size, MAIN + 0x400000)?;
    require(
        base >= MAIN && (entry | base | size) & 3 == 0 && target.contains(&entry),
        "invalid entry",
    )?;
    Ok(Segment {
        source: disk.start as usize..disk.end as usize,
        target,
        entry,
    })
}

struct Catalogue {
    programs: [Segment; 2],
    overlays: Vec<Overlay>,
}

fn catalogue(image: &[u8]) -> io::Result<Catalogue> {
    let [used, header] = words(image, 0x80)?;
    let [names, names_len, fat, fat_len, directory, directory_len] = words(image, 0x40)?;
    require(
        used as usize <= image.len()
            && header >= 0x200
            && header <= used
            && directory_len == COUNT as u32 * 32
            && fat_len >= COUNT as u32 * 8
            && fat_len.is_multiple_of(8)
            && fat_len <= 65536 * 8,
        "unsupported tables",
    )?;
    let a = program(words(image, 0x20)?, used)?;
    let b = program(words(image, 0x30)?, used)?;
    separate(&a.target, &b.target)?;
    let mut fixed = [
        0..header,
        range(names, names_len, used)?,
        range(fat, fat_len, used)?,
        range(directory, directory_len, used)?,
        a.source.start as u32..a.source.end as u32,
        b.source.start as u32..b.source.end as u32,
    ];
    fixed.sort_unstable_by_key(|r| r.start);
    for pair in fixed.windows(2) {
        separate(&pair[0], &pair[1])?;
    }

    let mut overlays = Vec::with_capacity(COUNT);
    let mut previous_end = 0;
    for i in 0..fat_len as usize / 8 {
        let [lo, hi] = words(image, fat as usize + i * 8)?;
        require(
            previous_end <= lo && lo <= hi && hi <= used,
            "unordered EU allocation",
        )?;
        previous_end = hi;
        if lo != hi {
            for section in &fixed {
                separate(section, &(lo..hi))?;
            }
        }
        if i >= COUNT {
            continue;
        }
        // The original EU image numbers its overlays and their file IDs in order.
        let [id, base, len, bss, start, end, file, flags] =
            words(image, directory as usize + i * 32)?;
        require(
            id == i as u32 && file == id && flags == 0 && hi - lo == len,
            "unexpected EU overlay identity or size",
        )?;
        let target = range(base, len, MAIN + 0x400000)?;
        let bss_end = target
            .end
            .checked_add(bss)
            .ok_or(io::ErrorKind::InvalidData)?;
        require(
            base >= MAIN
                && bss_end <= MAIN + 0x400000
                && (base | start | end) & 3 == 0
                && base <= start
                && start <= end
                && end <= target.end,
            "invalid overlay destination",
        )?;
        // Overlay destinations are alternatives. Some reuse the initial ARM7 area.
        separate(&a.target, &(base..bss_end))?;
        let source = lo as usize..hi as usize;
        let vacant = len == 32 && bss == 0 && image[source.clone()] == [0; 32];
        overlays.push(Overlay {
            id,
            source,
            target,
            bss_end,
            vacant,
        });
    }
    let vacant = overlays.iter().filter(|o| o.vacant).map(|o| o.id);
    let bases: std::collections::BTreeSet<_> = overlays.iter().map(|o| o.target.start).collect();
    require(
        vacant.eq([12, 32, 33, 35]) && bases.len() == 6,
        "unexpected EU catalogue",
    )?;
    Ok(Catalogue {
        programs: [a, b],
        overlays,
    })
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    require(args.len() == 2, "usage: load-map <image> <expected-sha256>")?;
    let file = sky_inspect::open_read_only(&args[0])?;
    require(
        file.metadata()?.len() == IMAGE_SIZE as u64,
        "unexpected size",
    )?;
    let mut image = vec![0; IMAGE_SIZE];
    (&file).read_exact(&mut image)?;
    let map = catalogue(&image)?;
    let game = Cartridge::from_bytes(image, args[1].to_str().unwrap_or_default())?;
    for (p, q) in map.programs.iter().zip([&game.arm9, &game.arm7]) {
        require(
            p.source == q.source && p.target == q.target && p.entry == q.entry,
            "program mismatch",
        )?;
    }
    require(game.overlays.len() == COUNT, "count mismatch")?;
    for (p, q) in map.overlays.iter().zip(&game.overlays) {
        require(
            p.id == q.id
                && p.source == q.source
                && p.target == q.target
                && p.bss_end == q.bss_end
                && p.vacant == q.vacant,
            "overlay mismatch",
        )?;
    }
    let mut out = io::stdout().lock();
    for (cpu, p) in [9, 7].into_iter().zip(&map.programs) {
        writeln!(
            out,
            "arm{cpu} disk={:#x?} ram={:#x?} entry={:#x}",
            p.source, p.target, p.entry
        )?;
    }
    for p in &map.overlays {
        let kind = if p.vacant { "vacant" } else { "unloaded" };
        writeln!(
            out,
            "overlay={} disk={:#x?} ram={:#x?} bss={:#x?} {kind}",
            p.id,
            p.source,
            p.target,
            p.target.end..p.bss_end
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(image: &mut [u8], mut at: usize, fields: &[u32]) {
        for field in fields {
            image[at..at + 4].copy_from_slice(&field.to_le_bytes());
            at += 4;
        }
    }

    #[test]
    fn verify_alternative_destinations_and_refuse_corrupt_catalogues() {
        let mut image = vec![0; 4096];
        put(&mut image, 0x80, &[4096, 512]);
        put(
            &mut image,
            0x20,
            &[512, MAIN, MAIN, 8, 520, MAIN + 8, MAIN + 8, 8],
        );
        put(&mut image, 0x40, &[528, 8, 536, 288, 824, 1152]);
        for i in 0..36 {
            let disk = 2048 + i * 32;
            let base = MAIN + 64 + (i % 6) * 64;
            put(&mut image, 536 + i as usize * 8, &[disk, disk + 32]);
            put(
                &mut image,
                824 + i as usize * 32,
                &[i, base, 32, 0, base, base + 4, i, 0],
            );
            if !matches!(i, 12 | 32 | 33 | 35) {
                image[disk as usize] = 1;
            }
        }
        assert_eq!(catalogue(&image).unwrap().overlays.len(), COUNT);
        for (at, value) in [
            (0x30, 516),
            (0x38, MAIN),
            (0x24, MAIN + 8),
            (536, 520),
            (544, 2079),
            (824 + 12, u32::MAX),
            (824 + 20, MAIN + 100),
            (824 + 24, 1),
            (824 + 28, 1),
            (2048 + 32 * 12, 1),
            (0x80, 4097),
        ] {
            let mut bad = image.clone();
            put(&mut bad, at, &[value]);
            assert!(catalogue(&bad).is_err(), "accepted change at {at}");
        }
    }

    #[test]
    fn reject_overlap_overflow_and_unknown_entry() {
        assert!(separate(&(0..8), &(7..9)).is_err());
        assert!(separate(&(0..8), &(8..9)).is_ok());
        assert!(program([u32::MAX - 3, MAIN, MAIN, 8], u32::MAX).is_err());
        for entry in [MAIN - 4, MAIN + 1, MAIN + 8] {
            assert!(program([512, entry, MAIN, 8], 520).is_err());
        }
        assert!(program([512, MAIN + 4, MAIN, 8], 520).is_ok());
    }
}
