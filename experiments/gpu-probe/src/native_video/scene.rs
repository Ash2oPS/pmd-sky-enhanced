//! Bus-level fixture. The checker and shader never inspect the encoded tiles.
use super::{Config, HEIGHT, PAIR_PIXELS, SCREEN_PIXELS, WIDTH};
use sky_nds::video::Video;

const PAL: u32 = 0x0500_0000;
const BG: u32 = 0x0600_0000;
const OBJ: u32 = 0x0640_0000;
const OAM: u32 = 0x0700_0000;

pub(super) struct Scene {
    video: Video,
    io: [u8; 8192],
}

impl Scene {
    pub fn new() -> Self {
        let mut scene = Self {
            video: Video::new(),
            io: [0; 8192],
        };
        for (bank, control) in [0x81, 0x82, 0x84, 0x84].into_iter().enumerate() {
            scene.video.set_bank(bank, control);
        }
        for screen in 0..2 {
            scene.initialize(screen);
        }
        scene
    }

    fn half(&mut self, addr: u32, data: u16) {
        for (lane, byte) in data.to_le_bytes().into_iter().enumerate() {
            self.video.write8(true, addr + lane as u32, byte);
        }
    }

    fn reg(&mut self, offset: usize, value: u16) {
        self.io[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        self.video.notify_io_write(offset);
    }

    fn initialize(&mut self, screen: u32) {
        let engine = screen as usize * 4096;
        self.reg(engine, 0x1110); // BG0 and OBJ. Linear object tiles.
        self.reg(engine + 2, 1);
        self.reg(engine + 8, 0x86); // 8 bpp. Third priority. Tiles at 16 KiB.
        self.reg(engine + 0x50, 0x2100); // Behind semi-transparent OBJ: BG0 or backdrop.
        for domain in 0..2 {
            for index in 0..64 {
                let red = (index * 5 + 2 + screen * 9 + domain * 3) & 31;
                let green = (index * 9 + 3 + screen * 13 + domain * 17) & 31;
                let blue = (index * 3 + (index >> 5) * 4 + screen * 3 + domain * 12) & 31;
                self.half(
                    PAL + 1024 * screen + 512 * domain + 2 * index,
                    (red | green << 5 | blue << 10) as u16,
                );
            }
        }

        let delta = screen * 0x20_0000;
        // Repeat a square of 8 x 8 tile slots across the 32 x 32 screen block.
        for entry in 0..1024 {
            let tile = (entry & 7) + ((entry >> 5) & 7) * 8;
            self.half(BG + delta + 2 * entry, tile as u16);
        }
        for slot in 0..64 {
            for dot in 0..64 {
                let x = (slot & 7) * 8 + (dot & 7);
                let y = (slot >> 3) * 8 + (dot >> 3);
                let color = (3 * x + 5 * y + 17 * screen) & 63;
                self.video
                    .write8(true, BG + delta + 16384 + slot * 64 + dot, color as u8);
            }
        }
        // Two 32 x 32 objects. Their transparent holes have different offsets.
        for group in 0..2 {
            for tile in 0..16 {
                for pair in 0..32 {
                    let x = (tile & 3) * 8 + (pair & 3) * 2;
                    let y = (tile >> 2) * 8 + (pair >> 2);
                    let low = (x + 3 * y + screen * 5 + group * 7) & 15;
                    let high = (low + 1) & 15;
                    self.video.write8(
                        true,
                        OBJ + delta + group * 512 + tile * 32 + pair,
                        (low | high << 4) as u8,
                    );
                }
            }
        }
        for i in 0..128 {
            self.half(OAM + 1024 * screen + 8 * i, 0x200);
        }
    }

    pub fn prepare(&mut self, config: Config) {
        self.reg(0x304, if config.swap() { 0x0203 } else { 0x8203 });
        let phase = config.phase();
        for screen in 0..2 {
            let local = screen as usize * 4096;
            self.reg(local + 0x10, (250 + phase * 3 + screen * 17) as u16);
            self.reg(local + 0x12, (251 + phase * 5 + screen * 7) as u16);
            let eva = (phase * 5 + 1) % 17;
            let weights = if phase == 15 {
                0x1010
            } else {
                eva | ((16 - eva) << 8)
            };
            self.reg(local + 0x52, weights as u16);
            let dx = phase % 8;
            let dy = (phase * 3 + screen * 5) % 8;
            for anchor in 0..9 {
                for group in 0..2 {
                    let addr = OAM + 1024 * screen + (anchor * 2 + group) * 8;
                    let x = ((anchor % 3) * 128 + dx + group * 5 + 512 - 20) & 511;
                    let y = ((anchor / 3) * 96 + dy + group * 4 + 256 - 20) & 255;
                    let mode = if group == 0 { 0x400 } else { 0 };
                    let priority = group ^ u32::from(config.inverted());
                    let flips = (group << 12) | (screen << 13);
                    self.half(addr, (mode | y) as u16);
                    self.half(addr + 2, (0x8000 | flips | x) as u16);
                    self.half(
                        addr + 4,
                        ((group << 12) | (priority << 10) | (group << 4)) as u16,
                    );
                }
            }
        }
    }

    pub fn draw(&mut self) {
        for y in 0..HEIGHT {
            self.video.render_line(y, &self.io);
        }
        self.video.end_visible();
    }

    pub fn copy(&self, dst: &mut [[u8; 4]]) {
        assert_eq!(dst.len(), PAIR_PIXELS);
        let (top, bottom) = self.video.screens();
        let (panels, _) = dst.as_chunks_mut::<SCREEN_PIXELS>();
        for (out, screen) in panels.iter_mut().zip([top, bottom]) {
            for (pixel, &argb) in out.iter_mut().zip(screen) {
                *pixel = argb.to_le_bytes();
            }
        }
    }

    pub fn check(&self, expected: &[u32], config: Config) -> Result<(), String> {
        let (top, bottom) = self.video.screens();
        for (panel, data) in [top, bottom].into_iter().enumerate() {
            let first = panel * SCREEN_PIXELS;
            let reference = &expected[first..first + SCREEN_PIXELS];
            if data != reference {
                let Some(i) = data.iter().zip(reference).position(|(a, b)| a != b) else {
                    return Err(format!("Video length mismatch panel={panel}"));
                };
                return Err(format!(
                    "Video config={} panel={panel} x={} y={} actual={:08x} expected={:08x}",
                    config.0,
                    i % WIDTH,
                    i / WIDTH,
                    data[i],
                    reference[i]
                ));
            }
        }
        Ok(())
    }
}
