//! VRAM is physical storage. Every visible 16 KiB page is a set of drivers,
//! so reassigning a bank never copies bytes or discards an overlapping bank.
const SHIFT: usize = 14;
const PAGE_MASK: usize = (1 << SHIFT) - 1;
const START: [usize; 10] = [0, 8, 16, 24, 32, 36, 37, 38, 40, 41];

#[derive(Clone, Copy)]
pub(super) struct Space(usize, usize);
pub(super) const BG: [Space; 2] = [Space(0, 31), Space(32, 7)];
pub(super) const OBJ: [Space; 2] = [Space(40, 15), Space(56, 7)];
const ARM7: Space = Space(64, 15);
pub(super) const BG_EXT: [Space; 2] = [Space(80, 1), Space(82, 1)];
pub(super) const OBJ_EXT: [Space; 2] = [Space(84, 0), Space(85, 0)];
pub(super) const LCDC: Space = Space(86, 63);
pub(super) const TEXTURE: Space = Space(150, 31);
pub(super) const TEX_PALETTE: Space = Space(182, 7);

pub(super) struct Memory {
    vram: Box<[u8]>,
    pages: [u64; TEX_PALETTE.0 + 8],
    banks: [u8; 9],
    palette: [u8; 2048],
    pub oam: [u8; 2048],
    pub motion: super::motion::Motion,
    sub_dirty: bool,
}

#[cfg(test)]
impl super::Video {
    /// Physical inputs for the independent scanout witness. Bypass the
    /// renderer's logical page map, palette conversion and object decoder.
    pub(crate) fn scanout_storage(&self) -> (&[u8], &[u8], &[u8]) {
        (&self.memory.vram, &self.memory.palette, &self.memory.oam)
    }
}

impl Memory {
    pub fn new() -> Self {
        Self {
            vram: vec![0; START[9] << SHIFT].into_boxed_slice(),
            pages: [0; TEX_PALETTE.0 + 8],
            banks: [0; 9],
            palette: [0; 2048],
            oam: [0; 2048],
            motion: Default::default(),
            sub_dirty: false,
        }
    }

    pub fn assign(&mut self, bank: usize, control: u8) {
        const MASK: [u8; 9] = [0x9b, 0x9b, 0x9f, 0x9f, 0x87, 0x9f, 0x9f, 0x83, 0x83];
        if bank >= 9 || self.banks[bank] == control & MASK[bank] {
            return;
        }
        // Only C, D, H and I can drive engine B, including its extended
        // palettes. A bank is never writable through LCDC or ARM7 while
        // assigned here. Invalidate on both attachment and detachment.
        self.sub_dirty |= matches!(bank, 2 | 3 | 7 | 8);
        self.banks[bank] = control & MASK[bank];
        self.pages.fill(0);
        for (i, &value) in self.banks.iter().enumerate() {
            if value & 0x80 == 0 {
                continue;
            }
            let start = START[i];
            let offset = usize::from(value >> 3 & 3);
            let mut bind = |space: Space, logical: usize| {
                for page in 0..(START[i + 1] - start).min(space.1 + 1) {
                    self.pages[space.0 + logical + page] |= 1 << (start + page);
                }
            };
            match (i, value & 7) {
                (_, 0) => bind(LCDC, start),
                (0..=3, 1) => bind(BG[0], offset * 8),
                (0..=1, 2) => bind(OBJ[0], (offset & 1) * 8),
                (2..=3, 2) => bind(ARM7, (offset & 1) * 8),
                (0..=3, 3) => bind(TEXTURE, offset * 8),
                (4, 3) => bind(TEX_PALETTE, 0),
                (5..=6, 3) => bind(TEX_PALETTE, (offset & 1) + 2 * (offset & 2)),
                (2, 4) => bind(BG[1], 0),
                (3, 4) => bind(OBJ[1], 0),
                (4, 1) => bind(BG[0], 0),
                (4, 2) => bind(OBJ[0], 0),
                (4, 4) => bind(BG_EXT[0], 0),
                (5..=6, mode @ (1 | 2)) => {
                    let area = if mode == 1 { BG[0] } else { OBJ[0] };
                    let at = (offset & 1) + 2 * (offset & 2);
                    bind(area, at);
                    bind(area, at + 2);
                }
                (5..=6, 4) => bind(BG_EXT[0], offset & 1),
                (5..=6, 5) => bind(OBJ_EXT[0], 0),
                (7, 1) => {
                    bind(BG[1], 0);
                    bind(BG[1], 4);
                }
                (7, 2) => bind(BG_EXT[1], 0),
                (8, 1) => {
                    for page in [2, 3, 6, 7] {
                        bind(BG[1], page);
                    }
                }
                (8, 2) => {
                    for page in 0..8 {
                        bind(OBJ[1], page);
                    }
                }
                (8, 3) => bind(OBJ_EXT[1], 0),
                _ => {} // Reserved mapping.
            }
        }
    }

    pub fn status(&self) -> u8 {
        u8::from(self.banks[2] & 0x87 == 0x82) | (u8::from(self.banks[3] & 0x87 == 0x82) << 1)
    }

    #[inline]
    fn drivers(&self, area: Space, offset: usize) -> u64 {
        self.pages[area.0 + ((offset >> SHIFT) & area.1)]
    }

    #[inline]
    pub fn byte(&self, area: Space, offset: usize) -> u8 {
        let mut pages = self.drivers(area, offset);
        let mut data = 0;
        while pages != 0 {
            let at = ((pages.trailing_zeros() as usize) << SHIFT) | (offset & PAGE_MASK);
            data |= self.vram[at];
            pages &= pages - 1;
        }
        data
    }

    // A tile row is 4 or 8 aligned bytes, never spanning two VRAM pages.
    #[inline]
    pub fn tile_row(&self, area: Space, offset: usize, wide: bool) -> u64 {
        let mut pages = self.drivers(area, offset);
        let mut data = 0;
        while pages != 0 {
            let at = ((pages.trailing_zeros() as usize) << SHIFT) | (offset & PAGE_MASK);
            data |= if wide {
                u64::from_le_bytes(self.vram.as_chunks::<8>().0[at / 8])
            } else {
                u64::from(u32::from_le_bytes(self.vram.as_chunks::<4>().0[at / 4]))
            };
            pages &= pages - 1;
        }
        data
    }

    #[inline]
    pub fn half(&self, area: Space, offset: usize) -> u16 {
        let mut pages = self.drivers(area, offset);
        let mut data = 0;
        while pages != 0 {
            let at = ((pages.trailing_zeros() as usize) << SHIFT) | (offset & (PAGE_MASK - 1));
            data |= u16::from_le_bytes([self.vram[at], self.vram[at + 1]]);
            pages &= pages - 1;
        }
        data
    }

    fn put(&mut self, area: Space, offset: usize, data: u8) {
        let mut pages = self.drivers(area, offset);
        while pages != 0 {
            let at = ((pages.trailing_zeros() as usize) << SHIFT) | (offset & PAGE_MASK);
            if area.0 == BG[1].0 || area.0 == OBJ[1].0 {
                self.sub_dirty |= self.vram[at] != data;
            }
            self.vram[at] = data;
            pages &= pages - 1;
        }
    }

    pub fn capture(&mut self, address: usize, pixel: u16) {
        self.put(LCDC, address, pixel as u8);
        self.put(LCDC, address + 1, (pixel >> 8) as u8);
    }

    #[inline]
    pub fn color(&self, engine: usize, object: bool, index: usize) -> u16 {
        let at = engine * 1024 + usize::from(object) * 512 + index * 2;
        u16::from_le_bytes([self.palette[at], self.palette[at + 1]]) | 0x8000
    }

    // A 256-color palette fits in one aligned VRAM page. Only borrow it
    // directly when there is exactly one driver. Overlaps need the bus OR.
    #[inline]
    pub fn background_palette(
        &self,
        engine: usize,
        extended: Option<usize>,
    ) -> Option<&[[u8; 2]; 256]> {
        let (bytes, at) = if let Some(offset) = extended {
            let pages = self.drivers(BG_EXT[engine], offset);
            if !pages.is_power_of_two() {
                return None;
            }
            let base = (pages.trailing_zeros() as usize) << SHIFT;
            (&self.vram[..], base + (offset & PAGE_MASK))
        } else {
            (&self.palette[..], engine * 1024)
        };
        Some(&bytes.as_chunks::<2>().0.as_chunks::<256>().0[at / 512])
    }

    fn cpu_space(nine: bool, addr: u32) -> Space {
        if !nine {
            return ARM7;
        }
        match addr >> 21 & 7 {
            0 => BG[0],
            1 => BG[1],
            2 => OBJ[0],
            3 => OBJ[1],
            _ => LCDC,
        }
    }

    pub fn load(&self, nine: bool, addr: u32) -> u8 {
        let at = addr as usize;
        match addr >> 24 {
            5 if nine => self.palette[at & 2047],
            6 => self.byte(Self::cpu_space(nine, addr), at),
            7 if nine => self.oam[at & 2047],
            _ => 0,
        }
    }

    pub fn take_sub_change(&mut self) -> bool {
        std::mem::take(&mut self.sub_dirty)
    }

    pub fn store(&mut self, nine: bool, addr: u32, data: u8) {
        let at = addr as usize;
        match addr >> 24 {
            5 if nine => {
                let slot = &mut self.palette[at & 2047];
                self.sub_dirty |= at & 1024 != 0 && *slot != data;
                *slot = data;
            }
            6 => self.put(Self::cpu_space(nine, addr), at, data),
            7 if nine => {
                let slot = &mut self.oam[at & 2047];
                if at & 1024 == 0 && *slot != data {
                    self.motion.clear();
                }
                self.sub_dirty |= at & 1024 != 0 && *slot != data;
                *slot = data;
            }
            _ => {}
        }
    }
}
