//! Opt-in presentation checks. Every file stays inside the ignored QA tree.
use sha2::{Digest, Sha256};
use sky_nds::{
    machine::{Machine, Stop},
    video::presentation::{DisplayList, Kind, ONE, Plane, Surface, TextStatus},
};
use std::{
    env,
    fs::File,
    io::{self, Write},
};

pub(super) struct Probe {
    surface: Surface,
    stage: DisplayList,
    samples: [usize; 3],
    motion: usize,
    world_maps: usize,
    split: usize,
    full: usize,
    mismatches: usize,
    export: bool,
    phases: bool,
    windows: Option<[usize; 5]>,
}
impl Probe {
    pub fn read() -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let Ok(value) = env::var("SKY_SURFACE") else {
            return Ok(None);
        };
        let (w, h) = value.split_once('x').ok_or("expected widthxheight")?;
        let surface = Surface::new(w.parse()?, h.parse()?).ok_or("invalid surface")?;
        if surface.pixel_count() > 40_000_000 {
            return Err("capture over 40 MP".into());
        }
        let observe = env::var("SKY_READ_UI").as_deref() == Ok("1");
        let mut stage = DisplayList::new();
        stage.observe_windows(observe);
        Ok(Some(Self {
            surface,
            stage,
            windows: observe.then_some([0; 5]),
            samples: [0; 3],
            motion: 0,
            world_maps: 0,
            split: 0,
            full: 0,
            mismatches: 0,
            export: env::var("SKY_STAGE_OUT").as_deref() == Ok("1"),
            phases: env::var("SKY_PHASES").as_deref() == Ok("1"),
        }))
    }
    pub fn step(
        &mut self,
        m: &mut Machine,
        keys: u16,
        touch: Option<(u8, u8)>,
    ) -> Result<(), Stop> {
        m.frame_present(keys, touch, &mut self.stage, self.surface)?;
        let stats = self.stage.stats();
        self.samples[match stats.kind {
            Kind::Original => 0,
            Kind::Ground => 1,
            Kind::Dungeon => 2,
        }] += 1;
        self.motion += usize::from(
            self.stage
                .quads()
                .iter()
                .any(|q| q.plane != Plane::Interface && q.position(0) != q.position(ONE)),
        );
        self.full += usize::from(
            stats.total_side > 0
                && stats.total_side == stats.known_side
                && stats.kind != Kind::Original,
        );
        self.mismatches += stats.mismatches;
        if let Some(counts) = &mut self.windows {
            self.split += usize::from(self.stage.native_layers().is_some());
            self.world_maps += usize::from(self.stage.world_map());
            for w in self.stage.transcript().windows() {
                counts[match w.status {
                    TextStatus::Exact => 0,
                    TextStatus::NonText => 1,
                    TextStatus::Rejected => 2,
                }] += 1;
                counts[3] += usize::from(w.menu.is_some());
                counts[4] += usize::from(w.menu.is_some() && w.status == TextStatus::Exact);
            }
        }
        Ok(())
    }
    pub fn report(&self) {
        let [original, ground, dungeon] = self.samples;
        if let Some([exact, graphics, rejected, lists, decoded]) = self.windows {
            println!(
                "readout exact={exact} graphics={graphics} rejected={rejected} lists={lists} exact_lists={decoded} world_maps={} split={}",
                self.world_maps, self.split
            );
        }
        println!(
            "presentation original={original} ground={ground} dungeon={dungeon} moving={} complete={} native_corrections={}",
            self.motion, self.full, self.mismatches
        );
    }
    pub fn capture(&self, m: &Machine, index: u64) -> io::Result<()> {
        let (p, a, b) = self.stage.atlas();
        let commands = self.stage.quads();
        let [x, y, w, h] = self.stage.original_rect();
        let (width, height) = self.surface.size();
        let s = self.stage.scale();
        for w in self.stage.transcript().windows() {
            println!(
                "window={index} top={} kind={:?} bounds={:?} status={:?} lines={} focus={:?} list={:?}",
                w.top, w.kind, w.content, w.status, w.lines, w.focus, w.menu
            );
        }
        println!(
            "view={index} target={width}x{height} scale={s} native=[{x},{y},{w},{h}] atlas={a}x{b} quads={} world_map={} layers={} {:?}",
            commands.len(),
            self.stage.world_map(),
            self.stage.native_layers().is_some(),
            self.stage.stats()
        );
        if let Some((under, windows)) = self.stage.native_layers() {
            if !under
                .iter()
                .zip(windows)
                .zip(m.screens().1)
                .all(|((&bg, &fg), &pixel)| (if fg == 0 { bg } else { fg }) == pixel)
            {
                return Err(io::Error::other("native layer mismatch"));
            }
            if self.export {
                super::bitmap(
                    &format!("under-{index}.bmp"),
                    256,
                    192,
                    under.iter().copied(),
                )?;
                super::bitmap(
                    &format!("front-{index}.bmp"),
                    256,
                    192,
                    windows.iter().copied(),
                )?;
            }
        }
        if commands.is_empty() {
            return Ok(());
        }
        if self.export {
            let mut writer = io::BufWriter::new(File::create(format!(
                "target/evidence/frames/draw-{index}.bin"
            ))?);
            for v in p {
                writer.write_all(&v.to_le_bytes())?;
            }
            for v in commands.iter().flat_map(|q| q.data) {
                writer.write_all(&v.to_le_bytes())?;
            }
            writer.flush()?;
        }
        let mut out = vec![0; self.surface.pixel_count()];
        for phase in [0, ONE / 2, ONE] {
            if phase != ONE && !self.phases {
                continue;
            }
            if !self.stage.draw(self.surface, phase, &mut out) {
                return Err(io::Error::other("invalid display list"));
            }
            let name = if phase == ONE {
                let pixels = m.screens().1;
                if x < 0 || y < 0 || x + w > width || y + h > height || (w, h) != (s * 256, s * 192)
                {
                    return Err(io::Error::other("native rectangle clipped"));
                }
                for row in 0..h {
                    let base = ((y + row) * width + x) as usize;
                    for col in 0..w {
                        if pixels[((row / s) * 256 + col / s) as usize] != out[base + col as usize]
                        {
                            return Err(io::Error::other(format!(
                                "native difference at {col},{row} on frame {index}"
                            )));
                        }
                    }
                }
                format!("wide-{index}.bmp")
            } else {
                format!("phase-{index}-{phase}.bmp")
            };
            if self.phases {
                let mut sha = Sha256::new();
                for px in &out {
                    sha.update(px.to_le_bytes());
                }
                println!("image={index} phase={phase} argb_le={:x}", sha.finalize());
            }
            super::bitmap(&name, width as u32, height as u32, out.iter().copied())?;
        }
        Ok(())
    }
}
