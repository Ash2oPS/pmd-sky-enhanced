//! Two-component paths in the verified DS file system. No string allocation.
pub(super) fn half(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(*data.get(at..)?.first_chunk::<2>()?))
}

pub(super) fn word(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(*data.get(at..)?.first_chunk::<4>()?) as usize)
}

fn find(fnt: &[u8], id: u16, name: &[u8], directory: bool) -> Option<u16> {
    let count = usize::from(half(fnt, 6)?);
    let index = usize::from(id.checked_sub(0xf000)?);
    if count > 4096 || index >= count || (index != 0 && half(fnt, index * 8 + 6)? != 0xf000) {
        return None;
    }
    let offset = word(fnt, index * 8)?;
    if offset < count * 8 {
        return None;
    }
    let mut data = fnt.get(offset..)?;
    let mut file_id = half(fnt, index * 8 + 4)?;
    let mut result = None;
    // MAP_BG has 1477 entries. Bound searches even on an absent terminator.
    for _ in 0..2048 {
        let (&tag, rest) = data.split_first()?;
        if tag == 0 {
            return result;
        }
        if tag == 128 {
            return None;
        }
        let (entry, tail) = rest.split_at_checked(usize::from(tag & 127))?;
        let folder = tag & 128 != 0;
        data = tail;
        let item = if folder {
            let item = half(data, 0)?;
            data = data.get(2..)?;
            if item <= 0xf000 || usize::from(item - 0xf000) >= count {
                return None;
            }
            item
        } else {
            let item = file_id;
            file_id = file_id.checked_add(1)?;
            item
        };
        if folder == directory && entry == name && result.replace(item).is_some() {
            return None;
        }
    }
    None
}

/// Byte offset of the eight-byte FAT record and its checked file range.
pub(crate) fn location(
    rom: &[u8],
    directory: &[u8],
    name: &[u8],
) -> Option<(usize, std::ops::Range<usize>)> {
    if rom.get(12..16)? != b"C2SP" || *rom.get(30)? != 0 {
        return None;
    }
    let used = word(rom, 0x80)?;
    let data = rom.get(..used)?;
    let section = |header| {
        let at = word(data, header)?;
        let len = word(data, header + 4)?;
        if at < 0x200 || len > 1024 * 1024 {
            return None;
        }
        data.get(at..)?.get(..len)
    };
    let fnt = section(0x40)?;
    let fat = section(0x48)?;
    if !fat.len().is_multiple_of(8) {
        return None;
    }
    let sub = find(fnt, 0xf000, directory, true)?;
    let at = usize::from(find(fnt, sub, name, false)?) * 8;
    let start = word(fat, at)?;
    let end = word(fat, at + 4)?;
    if start < word(data, 0x40)?.checked_add(fnt.len())?
        || start < word(data, 0x48)?.checked_add(fat.len())?
        || start >= end
    {
        return None;
    }
    data.get(start..end)?;
    Some((word(data, 0x48)?.checked_add(at)?, start..end))
}

pub(crate) fn file<'a>(rom: &'a [u8], directory: &[u8], name: &[u8]) -> Option<&'a [u8]> {
    let (_, range) = location(rom, directory, name)?;
    rom.get(range)
}
