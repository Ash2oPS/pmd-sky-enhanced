//! Transient status on the game viewport. The first draw after expiry
//! already contains clean game pixels. The overlay never owns a hit target.
use super::{Painter, WIDTH, moves::blend};
use sky_core::input::Role;
use sky_nds::{machine::Machine, selection::notice, storage::AutoStatus};
use std::time::{Duration, Instant};

const INTRO: u128 = 115;
const PENDING: Duration = Duration::from_millis(640);
const OUTRO: u128 = 150;

pub struct Notice {
    art: Box<[u32]>,
    revision: u64,
    state: AutoStatus,
    opened: Instant,
    reveal: Instant,
}

impl Notice {
    pub fn new(machine: &Machine) -> Option<Self> {
        Some(Self::with_art(notice::load(machine)?))
    }

    fn with_art(art: Box<[u32]>) -> Self {
        let now = Instant::now();
        Self {
            art,
            revision: 0,
            state: AutoStatus::Idle,
            opened: now,
            reveal: now,
        }
    }

    pub fn update(&mut self, revision: u64, status: AutoStatus, now: Instant) {
        if self.revision == revision {
            return;
        }
        self.revision = revision;
        if self.state == AutoStatus::Saving && status == AutoStatus::Saved {
            // A fast receipt must be legible. Never infer a successful save
            // just because the initial delay elapsed.
            self.reveal = now.max(self.opened + PENDING);
        } else {
            self.opened = now;
            self.reveal = now;
        }
        self.state = status;
    }

    fn sample(&self, now: Instant) -> Option<(AutoStatus, u8)> {
        if self.state == AutoStatus::Idle {
            return None;
        }
        let age = now.saturating_duration_since(self.opened).as_millis();
        let state = if now < self.reveal {
            AutoStatus::Saving
        } else {
            self.state
        };
        let hold = if state == AutoStatus::Failed {
            3000
        } else {
            1080
        };
        let fade = now
            .saturating_duration_since(self.reveal)
            .as_millis()
            .saturating_sub(hold);
        let opacity = if age < INTRO {
            255 - 255 * (INTRO - age).pow(2) / INTRO.pow(2)
        } else if state == AutoStatus::Saving {
            255
        } else if fade >= OUTRO {
            return None;
        } else {
            255 - 255 * fade.pow(2) / OUTRO.pow(2)
        };
        Some((state, opacity as u8))
    }

    pub fn draw(&self, painter: &mut Painter, now: Instant) {
        let Some((state, alpha)) = self.sample(now) else {
            return;
        };
        let Some(view) = painter.last.and_then(|l| l.viewport(Role::Info)) else {
            return;
        };
        // DS screens are narrower than the 16:9 player. Leave the HP bar
        // entirely visible and keep one glyph stroke even at 1x.
        let scale = usize::from(view.scale);
        let k = scale.max(2);
        let width = (notice::WIDTH * k + 4) / 8;
        let height = (notice::HEIGHT * k + 4) / 8;
        let x = usize::from(view.left) + (WIDTH - 4) * scale - width;
        let top = usize::from(view.top) + 18 * scale;
        let offset = (usize::from(notice::code(state)) - 1) * notice::WORDS;
        for y in 0..height {
            let dst = (top + y) * painter.stride + x;
            let src = offset + (2 * y + 1) * notice::HEIGHT / (2 * height) * notice::WIDTH;
            for (u, pixel) in painter.pixels[dst..dst + width].iter_mut().enumerate() {
                let index = src + (2 * u + 1) * notice::WIDTH / (2 * width);
                blend(pixel, self.art[index], alpha)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::painter::FOOTER_HEIGHT;
    use sky_core::input::{Arrangement, Layout};
    use sky_nds::storage::AutoStatus::{Failed, Idle, Saved, Saving};

    fn overlay() -> Notice {
        let mut art = vec![0; notice::TOTAL].into_boxed_slice();
        assert!(notice::paint(&[0; 224 * 13], &mut art));
        Notice::with_art(art)
    }

    #[test]
    fn only_a_receipt_can_start_success_and_a_new_event_restarts_the_fade() {
        let mut panel = overlay();
        let start = Instant::now();
        let t = |ms| start + Duration::from_millis(ms);
        assert_eq!(panel.sample(t(0)), None);
        panel.update(1, Saving, t(10));
        assert_eq!(panel.sample(t(10)), Some((Saving, 0)));
        assert_eq!(panel.sample(t(8000)), Some((Saving, 255)));
        panel.update(2, Saved, t(8100));
        assert_eq!(panel.sample(t(8100)), Some((Saved, 255)));
        panel.update(2, Saved, t(9100));
        let (_, alpha) = panel.sample(t(9255)).unwrap();
        assert!((1..255).contains(&alpha));
        assert_eq!(panel.sample(t(9330)), None);
        panel.update(3, Saved, t(9340));
        assert_eq!(panel.sample(t(9460)), Some((Saved, 255)));
        panel.update(4, Saving, t(9500));
        panel.update(5, Saved, t(9510));
        assert_eq!(panel.sample(t(10139)), Some((Saving, 255)));
        assert_eq!(panel.sample(t(10140)), Some((Saved, 255)));
        panel.update(6, Failed, t(10200));
        assert_eq!(panel.sample(t(13199)), Some((Failed, 255)));
        assert_eq!(panel.sample(t(13350)), None);
        panel.update(7, Idle, t(13351));
        assert_eq!(panel.sample(t(13351)), None);
    }

    #[test]
    fn native_ui_gutters_and_shortcuts_survive_each_arrangement() {
        let mut panel = overlay();
        let start = Instant::now();
        panel.update(1, Saved, start);
        let pixels = vec![0xff010203; 256 * 192];
        for (arrangement, w, h, first) in [
            (Arrangement::SideBySide, 1024, 384, Role::Main),
            (Arrangement::Stacked, 518, 779, Role::Info),
            (Arrangement::Single, 256, 192, Role::Info),
            (Arrangement::Single, 768, 576, Role::Main),
        ] {
            let layout = Layout::fit(w, h, arrangement, first).unwrap();
            let mut painter = Painter::new(w, h + FOOTER_HEIGHT).unwrap();
            painter.draw(layout, (&pixels, &pixels)).unwrap();
            let before = painter.pixels().to_vec();
            panel.draw(&mut painter, start + Duration::from_millis(640));
            let mut changes = 0;
            for (index, (a, b)) in before.iter().zip(painter.pixels()).enumerate() {
                if a != b {
                    changes += 1;
                    let x = index % usize::from(w);
                    let y = index / usize::from(w);
                    let view = layout.viewport(Role::Info).unwrap();
                    let k = usize::from(view.scale);
                    assert!(x >= usize::from(view.left) + 128 * k);
                    assert!(x < usize::from(view.left) + 256 * k);
                    assert!(y >= usize::from(view.top) + 18 * k);
                    assert!(y < usize::from(view.top) + 48 * k);
                }
            }
            assert_eq!(changes > 0, layout.viewport(Role::Info).is_some());
            painter.draw(layout, (&pixels, &pixels)).unwrap();
            panel.draw(&mut painter, start + Duration::from_secs(2));
            assert!(before == painter.pixels());
        }
    }
}
