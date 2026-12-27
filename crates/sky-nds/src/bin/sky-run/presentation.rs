//! Opt-in presentation checks. Every file stays inside the ignored QA tree.
use sha2::{Digest, Sha256};
use sky_nds::{
    machine::{Machine, Stop},
    video::presentation::{DisplayList, Kind, ONE, Plane, Surface},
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
    full: usize,
    mismatches: usize,
    export: bool,
    phases: bool,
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
        Ok(Some(Self {
            surface,
            stage: DisplayList::new(),
            samples: [0; 3],
            motion: 0,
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
        Ok(())
    }
    pub fn report(&self) {
        let [original, ground, dungeon] = self.samples;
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
        println!(
            "view={index} target={width}x{height} scale={s} native=[{x},{y},{w},{h}] atlas={a}x{b} quads={} {:?}",
            commands.len(),
            self.stage.stats()
        );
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
