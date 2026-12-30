//! Translate an explicit slot choice into the matching native Continue.
//! The player can take control at any time. Unknown prompts and special
//! episode choices are left to the original game.
use super::Machine;
use crate::boot::{half, word};

#[derive(Default)]
pub(super) struct Requested {
    next: u64,
    continued: bool,
    saw_menu: bool,
}

impl Machine {
    pub(crate) fn request_resume(&mut self) {
        if self.frames() == 0 && self.hw.cart.overlays.len() == 36 {
            self.resume = Some(Requested::default());
        }
    }

    pub(super) fn resume_input(
        &mut self,
        keys: u16,
        touch: Option<(u8, u8)>,
        render: bool,
    ) -> (u16, bool) {
        let Some(mut pending) = self.resume.take() else {
            return (keys, render);
        };
        let frame = self.frames();
        if keys != 0 || touch.is_some() || frame > 1800 {
            return (keys, render);
        }
        let ram = &self.hw.mem.bytes;
        let group = word(ram, 0xafad4);
        let s = &ram[0x2ab9ec..];
        let menu = group == 4 && frame >= 350;
        let mut press = false;
        if pending.saw_menu && matches!(group, 13 | 14) {
            return (keys, render);
        }
        if frame >= pending.next {
            if menu {
                pending.saw_menu = true;
                let top = self.screens().0;
                let lower = self.screens().1;
                if let Some(face) = crate::world::letters::Letters::read(ram) {
                    let mut font = [0; 224 * 13];
                    face.rows(&mut font);
                    if !pending.continued
                        && cursor(lower, 17, 23)
                        && label(top, &font, 102, 18, b"Commandes")
                        && label(lower, &font, 29, 18, b"Continuer")
                    {
                        pending.continued = true;
                        press = true;
                    } else if cursor(lower, 193, 151)
                        && label(lower, &font, 24, 16, b"Donn\xe9es aventure")
                        && label(lower, &font, 20, 148, b"Voulez-vous reprendre la partie")
                        && label(lower, &font, 20, 161, b"interrompue?")
                        && label(lower, &font, 205, 146, b"Oui")
                        && label(lower, &font, 205, 160, b"Non")
                    {
                        return (1, render);
                    }
                }
            } else if !pending.saw_menu
                && ((group == 15 && (90..240).contains(&frame))
                    || (group == 13
                        && half(s, 48) == 323
                        && matches!(half(s, 52), 276 | 351)
                        && s[188..190] == [0, 0]))
            {
                press = true;
            }
        }
        if press {
            pending.next = frame + 16
        }
        self.resume = Some(pending);
        (u16::from(press), render || menu)
    }
}

fn cursor(screen: &[u32], x: usize, y: usize) -> bool {
    let start = y * crate::WIDTH + x;
    screen[start..start + 5]
        .iter()
        .zip([0xf7de00, 0xffef39, 0xffff7b, 0xffffff, 0xc69400])
        .all(|(&v, c)| v & 0xffffff == c)
}
fn label(screen: &[u32], font: &[u16], mut x: usize, y: usize, text: &[u8]) -> bool {
    for &byte in text {
        let at = usize::from(byte - 32) * 13;
        let width = usize::from(font[at]);
        if !(2..=12).contains(&width) || x + width > crate::WIDTH {
            return false;
        }
        for dy in 0..12 {
            let bits = font[at + dy + 1];
            for dx in 0..width {
                if (screen[(y + dy) * crate::WIDTH + x + dx] == u32::MAX) != (bits & (1 << dx) != 0)
                {
                    return false;
                }
            }
        }
        x += width;
    }
    true
}
