//! First still of a named ground scene. BMA stores row deltas, BPC has
//! distinct byte and tile-map codecs. Nothing here changes live VRAM.
mod camp;

use super::{Image, color, half};
use crate::machine::Machine;

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (part, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(part)
    }

    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    // One-byte tile planes and pairs of twelve-bit block IDs share a codec.
    fn runs(&mut self, length: usize, step: usize) -> Option<Vec<u8>> {
        let mut bytes = vec![0; length * step];
        let mut rest = bytes.as_mut_slice();
        while !rest.is_empty() {
            let code = usize::from(self.byte()?);
            let count = if code < 128 {
                code + 1
            } else {
                (code & 63) + 1
            };
            let (block, tail) = rest.split_at_mut_checked(count * step)?;
            if code >= 192 {
                block.copy_from_slice(self.take(block.len())?);
            } else if code >= 128 {
                let pattern = self.take(step)?;
                for unit in block.chunks_exact_mut(step) {
                    unit.copy_from_slice(pattern);
                }
            }
            rest = tail;
        }
        Some(bytes)
    }

    // Both ordinary ground layers and dungeon layouts use these row deltas.
    // Keep the entire small grid for the latter's eight-neighbor lookup.
    fn blocks(&mut self, width: usize, height: usize) -> Option<Vec<usize>> {
        if !(1..=40).contains(&width) || !(1..=40).contains(&height) {
            return None;
        }
        let pairs = width.div_ceil(2);
        let packed = self.runs(pairs * height, 3)?;
        let mut blocks = vec![0; width * height];
        for (y, data) in packed.chunks_exact(pairs * 3).enumerate() {
            for x in 0..width {
                let delta = (half(data, x * 3 / 2)? >> (x % 2 * 4)) & 4095;
                let at = y * width + x;
                blocks[at] = delta ^ if y == 0 { 0 } else { blocks[at - width] };
            }
        }
        Some(blocks)
    }

    fn tiles(&mut self, count: usize) -> Option<Vec<u8>> {
        if !(1..=1024).contains(&count) {
            return None;
        }
        let mut pixels = vec![0; count * 32];
        let mut rest = &mut pixels[32..]; // tile zero is transparent
        let mut current = 0;
        let mut previous = 0;
        while !rest.is_empty() {
            let code = self.byte()?;
            let n = 1 + match code {
                126 | 191 | 223 | 255 => usize::from(self.byte()?),
                127 => half(self.take(2)?, 0)?,
                0..=125 => usize::from(code),
                128..=190 => usize::from(code & 63),
                _ => usize::from(code & 31),
            };
            let (run, next) = rest.split_at_mut_checked(n)?;
            if code < 128 {
                run.copy_from_slice(self.take(n)?);
            } else {
                if code < 192 {
                    previous = current;
                    current = self.byte()?;
                } else if code >= 224 {
                    std::mem::swap(&mut current, &mut previous);
                }
                run.fill(current);
            }
            rest = next;
        }
        Some(pixels)
    }
}

struct Scene<'a> {
    machine: &'a Machine,
    names: &'a [u8],
}

impl<'a> Scene<'a> {
    fn file(&self, n: usize, suffix: &[u8; 3]) -> Option<&'a [u8]> {
        let field = self.names.get(n * 8..n * 8 + 8)?;
        let len = field.iter().position(|&b| b == 0).unwrap_or(8);
        if len == 0
            || !field[..len]
                .iter()
                .all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        {
            return None;
        }
        let mut path = [0; 12];
        path[..len].copy_from_slice(&field[..len]);
        path[..len].make_ascii_lowercase();
        path[len] = b'.';
        path[len + 1..len + 4].copy_from_slice(suffix);
        self.machine.menu_file(b"MAP_BG", &path[..len + 4])
    }

    fn palette(&self, palette: &mut [u32; 256]) -> Option<()> {
        let pl = self.file(0, b"bpl")?;
        let count = half(pl, 0)?;
        if !(1..=16).contains(&count) {
            return None;
        }
        for (n, record) in pl
            .get(4..4 + 60 * count)?
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
        {
            palette[n / 15 * 16 + n % 15 + 1] = color(record);
        }
        Some(())
    }

    fn bank(&self, bpc: &[u8], layer: usize, layers: usize) -> Option<Bank> {
        let spec = bpc.get(4 + layer * 12..16 + layer * 12)?;
        let chunks = half(spec, 10)?;
        if !(1..=4096).contains(&chunks) {
            return None;
        }
        let offset = half(bpc, 2 * layer)?;
        let end = if layer + 1 == layers {
            bpc.len()
        } else {
            half(bpc, 2 * layer + 2)?
        };
        if offset < 4 + layers * 12 || offset % 2 != 0 {
            return None;
        }
        let mut src = Reader(bpc.get(offset..end)?);
        let mut tiles = src.tiles(half(spec, 0)?)?;
        if src.0.len() % 2 == 1 {
            src.take(1)?;
        }
        for i in 0..4 {
            let n = half(spec, 2 + 2 * i)?;
            if n == 0 {
                continue;
            }
            if n + tiles.len() / 32 > 1024 {
                return None;
            }
            let extra = self.file(3 + 4 * layer + i, b"bpa")?;
            let frames = half(extra, 2)?;
            let start = 4 + 4 * frames;
            if half(extra, 0)? != n || frames == 0 || start + 32 * n * frames != extra.len() {
                return None;
            }
            tiles.extend_from_slice(&extra[start..start + 32 * n]);
        }
        let high = src.runs((chunks - 1) * 9, 1)?;
        let low = src.runs(high.len(), 1)?;
        if src.0.len() > 1 {
            return None;
        }
        let mut words = vec![0; chunks * 9];
        for ((word, a), b) in words[9..].iter_mut().zip(low).zip(high) {
            *word = usize::from(u16::from_le_bytes([a, b]));
        }
        Bank::checked(tiles, words)
    }
}

struct Bank {
    tiles: Vec<u8>,
    words: Vec<usize>,
}
impl Bank {
    fn checked(tiles: Vec<u8>, words: Vec<usize>) -> Option<Self> {
        if !tiles.len().is_multiple_of(32) || words.iter().any(|&v| v & 1023 >= tiles.len() / 32) {
            return None;
        }
        Some(Self { tiles, words })
    }

    fn draw(
        &self,
        out: &mut Image,
        palette: &[u32; 256],
        x: usize,
        y: usize,
        index: usize,
    ) -> Option<()> {
        let words = self.words.get(index * 9..index * 9 + 9)?;
        for (i, &word) in words.iter().enumerate() {
            let sx = (x * 3 + i % 3) * 8;
            let sy = (y * 3 + i / 3) * 8;
            let tile = (word & 1023) * 32;
            let flip = (word >> 10) & 3;
            let base = (word >> 12) * 16;
            for dy in 0..8 {
                let yy = if flip & 2 == 0 { dy } else { 7 - dy };
                let start = (sy + dy) * out.width + sx;
                let dst = out.pixels.get_mut(start..start + 8)?;
                for (dx, pixel) in dst.iter_mut().enumerate() {
                    let xx = if flip & 1 == 0 { dx } else { 7 - dx };
                    let pair = self.tiles[tile + 4 * yy + xx / 2];
                    let color = (pair >> (4 * (xx % 2))) & 15;
                    if color != 0 {
                        *pixel = palette[base + usize::from(color)];
                    }
                }
            }
        }
        Some(())
    }
}

pub(super) fn read(machine: &Machine, map: u16) -> Option<Image> {
    let list = machine.menu_file(b"MAP_BG", b"bg_list.dat")?;
    let names = list.as_chunks::<88>().0.get(usize::from(map))?;
    let scene = Scene { machine, names };
    let bpc = scene.file(1, b"bpc")?;
    let bma = scene.file(2, b"bma")?;
    let mut src = Reader(bma.get(12..)?);
    let [tw, th, bw, bh, nx, ny] = bma.first_chunk::<6>()?.map(usize::from);
    let layers = half(bma, 6)?;
    if !(1..=2).contains(&layers)
        || (bw, bh) != (3, 3)
        || (nx * 3, ny * 3) != (tw, th)
        || nx == 0
        || ny == 0
        || nx > 40
        || ny > 40
    {
        return None;
    }
    // Type 10 uses a shared placeholder BPC. Never show that placeholder,
    // even for a layout that the menu does not yet know how to present.
    let theme = camp::theme(map);
    if camp::template(bpc) != theme.is_some() {
        return None;
    }
    let mut palette = [0; 256];
    if theme.is_some() {
        let rows = if matches!(map, 157..=160 | 162) {
            21
        } else {
            19
        };
        if layers != 1 || (nx, ny) != (19, rows) {
            return None;
        }
    } else {
        scene.palette(&mut palette)?;
    }
    let mut image = Image {
        width: tw * 8,
        pixels: vec![0; tw * th * 64],
    };
    for layer in (0..layers).rev() {
        let mut blocks = src.blocks(nx, ny)?;
        let bank = match theme {
            Some(theme) => camp::bank(machine, map, theme, &mut blocks, &mut palette)?,
            None => scene.bank(bpc, layer, layers)?,
        };
        for (i, id) in blocks.into_iter().enumerate() {
            bank.draw(&mut image, &palette, i % nx, i / nx, id)?;
        }
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_rows_drop_padding_and_apply_the_previous_row() {
        let packed = [195, 1, 32, 0, 3, 240, 255, 2, 0, 0, 7, 0, 0];
        assert_eq!(Reader(&packed).blocks(3, 2).unwrap(), [1, 2, 3, 3, 2, 4]);
        for i in 0..packed.len() {
            assert!(Reader(&packed[..i]).blocks(3, 2).is_none());
        }
        assert!(Reader(&packed).blocks(0, 2).is_none());
        assert!(Reader(&packed).blocks(3, usize::MAX).is_none());
        assert!(Bank::checked(vec![0; 32], vec![1; 9]).is_none());
        assert!(Bank::checked(vec![0; 31], vec![0; 9]).is_none());
    }

    #[test]
    fn exact_runs_and_alignment() {
        assert_eq!(
            Reader(&[0, 129, 8, 194, 5, 6, 7]).runs(6, 1),
            Some(vec![0, 8, 8, 5, 6, 7])
        );
        assert_eq!(
            Reader(&[129, 1, 2, 3]).runs(2, 3),
            Some(vec![1, 2, 3, 1, 2, 3])
        );
        assert!(Reader(&[127]).runs(4, 3).is_none());
        assert!(Reader(&[193, 1, 2]).runs(2, 3).is_none());
        let src = [135, 5, 135, 8, 231, 199];
        let out = Reader(&src).tiles(2).unwrap();
        assert_eq!(&out[32..40], &[5; 8]);
        assert_eq!(&out[40..48], &[8; 8]);
        assert_eq!(&out[48..], &[5; 16]);
        for i in 0..src.len() {
            assert!(Reader(&src[..i]).tiles(2).is_none());
        }
        assert!(Reader(&[191, 255, 1]).tiles(2).is_none());
        assert!(Reader(&[]).tiles(0).is_none());
        assert!(Reader(&[]).tiles(1025).is_none());
    }
}
