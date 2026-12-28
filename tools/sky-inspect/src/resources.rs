use super::{FIRST_DIRECTORY, Inventory, check, inspect_with, word};
use std::collections::BTreeMap;
use std::io::{self, Cursor};

/// Named base files only. No host paths, overlays, case folding, or mod layers.
/// The immutable borrow ties all views to the exact image checked at open time.
pub struct Resources<'a> {
    inventory: Inventory,
    directories: BTreeMap<usize, BTreeMap<Box<[u8]>, usize>>,
    files: Vec<Option<&'a [u8]>>,
}

impl<'a> Resources<'a> {
    /// Validate the inventory and expected SHA-256 before publishing the index.
    /// Only individual path components are copied, never file data or expanded paths.
    pub fn open(image: &'a [u8], expected: &str) -> io::Result<Self> {
        check(
            expected.len() == 64 && expected.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid SHA-256",
        )?;
        let mut directories = BTreeMap::<_, BTreeMap<_, _>>::new();
        let inventory = inspect_with(&mut Cursor::new(image), |dir, name, id| {
            directories
                .entry(dir)
                .or_default()
                .insert(Box::<[u8]>::from(name), id);
        })?;
        check(
            inventory.sha256.eq_ignore_ascii_case(expected),
            "SHA-256 mismatch",
        )?;
        // The inventory has already validated each offset, size and ID on this
        // same slice. Additionally reject aliases into programs or other files
        // before granting named access, even if the aliased ID is anonymous.
        let mut regions = Vec::with_capacity(inventory.fat_entries + 7);
        regions.push(0..word(image, 0x84) as usize);
        for program in [&inventory.arm9, &inventory.arm7] {
            regions.push(program.offset..program.offset + program.size);
        }
        for header in [0x40, 0x48, 0x50, 0x58] {
            let start = word(image, header) as usize;
            let size = word(image, header + 4) as usize;
            if size > 0 {
                regions.push(start..start + size);
            }
        }
        let fat = word(image, 0x48) as usize;
        let allocation = |id: usize| {
            let at = fat + 8 * id;
            word(image, at) as usize..word(image, at + 4) as usize
        };
        regions.extend(
            (0..inventory.fat_entries)
                .map(allocation)
                .filter(|r| !r.is_empty()),
        );
        regions.sort_unstable_by_key(|r| r.start);
        check(
            regions.windows(2).all(|p| p[0].end <= p[1].start),
            "overlapping resource sections",
        )?;
        let mut files = vec![None; inventory.fat_entries];
        for &id in directories.values().flat_map(|d| d.values()) {
            if id < FIRST_DIRECTORY {
                files[id] = Some(&image[allocation(id)]);
            }
        }
        Ok(Self {
            inventory,
            directories,
            files,
        })
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// Exact FNT byte components, relative to root and separated by a slash.
    pub fn id(&self, path: &[u8]) -> Option<u16> {
        // Each directory contributes at most one 127-byte component and slash.
        if path.len() > self.inventory.directories * 128 {
            return None;
        }
        let mut dir = 0;
        let mut parts = path.split(|&byte| byte == b'/');
        loop {
            let part = parts.next()?;
            let &id = self.directories.get(&dir)?.get(part)?;
            if id < FIRST_DIRECTORY {
                return parts.next().is_none().then_some(id as u16);
            }
            dir = id - FIRST_DIRECTORY;
        }
    }

    /// Exact length. An anonymous ID or a directory has no file view.
    pub fn len_of(&self, id: u16) -> Option<usize> {
        self.files.get(usize::from(id))?.map(<[u8]>::len)
    }

    /// Offsets are relative to the named file. No clamping, wrap or short reads.
    pub fn read(&self, id: u16, offset: usize, length: usize) -> Option<&'a [u8]> {
        self.files
            .get(usize::from(id))?
            .as_ref()?
            .get(offset..offset.checked_add(length)?)
    }
}
