//! Private EU diagnostic. Only counts and the first divergent request number
//! may be reported, never a path, digest or payload.
use sky_inspect::{Resources, open_read_only};
use std::io::{self, Read, Seek, SeekFrom};

fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other("unexpected EU layout"))
    }
}

fn number<const N: usize>(reader: &mut impl Read) -> io::Result<usize> {
    let mut buffer = [0; 4];
    reader.read_exact(&mut buffer[..N])?;
    Ok(u32::from_le_bytes(buffer) as usize)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err(io::Error::other(
            "usage: resource-check <image> <expected-sha256>",
        ));
    }
    let mut source = open_read_only(&args[0])?;
    require(source.metadata()?.len() == 128 << 20)?;
    let mut image = vec![0; 128 << 20];
    source.read_exact(&mut image)?;
    let base = Resources::open(&image, args[1].to_str().unwrap_or_default())?;
    let inv = base.inventory();
    require(
        inv.game_code == "C2SP"
            && inv.revision == 0
            && inv.directories == 346
            && inv.named_files == 8728
            && inv.fat_entries == 8764
            && inv.arm9.overlays == 36,
    )?;
    // Breadth-first reference, using independent disk reads for the FNT,
    // each FAT row and each requested range. Never consult the index for offsets.
    source.seek(SeekFrom::Start(0x40))?;
    let names = number::<4>(&mut source)?;
    let size = number::<4>(&mut source)?;
    let fat = number::<4>(&mut source)?;
    require(size <= 8 << 20)?;
    let mut table = vec![0; size];
    source.seek(SeekFrom::Start(names as u64))?;
    source.read_exact(&mut table)?;
    let mut pending = std::collections::VecDeque::from([(0usize, Vec::new())]);
    let mut seen = vec![false; 8764];
    let mut directories = 1;
    let mut requests = 0;
    let mut total = 0;
    while let Some((dir, prefix)) = pending.pop_front() {
        let mut row = table.get(dir * 8..).ok_or(io::ErrorKind::InvalidData)?;
        let offset = number::<4>(&mut row)?;
        let mut id = number::<2>(&mut row)?;
        let mut list = table.get(offset..).ok_or(io::ErrorKind::InvalidData)?;
        loop {
            let tag = number::<1>(&mut list)?;
            if tag == 0 {
                break;
            }
            let mut path = prefix.clone();
            let (name, tail) = list
                .split_at_checked(tag & 127)
                .ok_or(io::ErrorKind::InvalidData)?;
            path.extend_from_slice(name);
            require(path.len() <= 512)?;
            list = tail;
            if tag >= 128 {
                let child = number::<2>(&mut list)?;
                directories += 1;
                require(directories <= 346 && (0xf001..0xf000 + 346).contains(&child))?;
                path.push(b'/');
                pending.push_back((child - 0xf000, path));
                continue;
            }
            require((36..8764).contains(&id) && !seen[id])?;
            seen[id] = true;
            source.seek(SeekFrom::Start((fat + id * 8) as u64))?;
            let begin = number::<4>(&mut source)?;
            let end = number::<4>(&mut source)?;
            require(begin <= end && end <= image.len())?;
            let len = end - begin;
            let n = len.min(64);
            let found = base.id(&path);
            for offset in [0, len - n] {
                let mut reference = [0; 64];
                source.seek(SeekFrom::Start((begin + offset) as u64))?;
                source.read_exact(&mut reference[..n])?;
                let bytes = found.and_then(|key| base.read(key, offset, n));
                if found != Some(id as u16)
                    || base.len_of(id as u16) != Some(len)
                    || bytes != Some(&reference[..n])
                {
                    return Err(io::Error::other(format!("divergent request {requests}")));
                }
                requests += 1;
                total += n;
            }
            require(base.read(id as u16, len, 1).is_none())?;
            id += 1;
        }
    }
    require(
        directories == 346
            && seen[36..].iter().all(|v| *v)
            && (0..36).all(|id| base.len_of(id).is_none()),
    )?;
    println!(
        "files={} directories={directories} requests={requests} bytes={total} excluded=36",
        inv.named_files
    );
    Ok(())
}
