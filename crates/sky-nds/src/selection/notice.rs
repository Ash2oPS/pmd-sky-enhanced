//! Tiny, pre-rendered status sheets. Both hosts use the same local font,
//! colours and geometry. No allocations or cartridge access on publication.
use super::{
    art,
    paint::{Canvas, DANGER, GOOD, SUN, WHITE},
};
use crate::{machine::Machine, storage::AutoStatus};

pub const WIDTH: usize = 420;
pub const HEIGHT: usize = 116;
pub const WORDS: usize = WIDTH * HEIGHT;
pub const TOTAL: usize = 3 * WORDS;

/// Wire IDs are independent of storage enum discriminants.
pub fn code(status: AutoStatus) -> u8 {
    match status {
        AutoStatus::Idle => 0,
        AutoStatus::Saving => 1,
        AutoStatus::Saved => 2,
        AutoStatus::Failed => 3,
    }
}

/// Generate all three images while the save menu still owns the font. The
/// transparent margins let the corners show the original scene through.
pub fn paint(rows: &[u16; 224 * 13], target: &mut [u32]) -> bool {
    if target.len() != TOTAL {
        return false;
    }
    target.fill(0);
    for (state, text, color) in [
        (AutoStatus::Saving, "Sauvegarde...", SUN),
        (AutoStatus::Saved, "Sauvegardé", WHITE),
        (AutoStatus::Failed, "Non sauvegardé", DANGER),
    ] {
        let at = (usize::from(code(state)) - 1) * WORDS;
        let mut c = Canvas::new(&mut target[at..at + WORDS], WIDTH, rows);
        c.frame([0, 6, 420, 104], false, 3);
        match state {
            AutoStatus::Idle => continue,
            AutoStatus::Saving => {
                for (i, (x, y)) in [
                    (57, 37),
                    (70, 42),
                    (75, 55),
                    (70, 68),
                    (57, 73),
                    (44, 68),
                    (39, 55),
                    (44, 42),
                ]
                .into_iter()
                .enumerate()
                {
                    c.fill(x, y, 9, 9, if i < 4 { SUN } else { 0x997634 });
                }
            }
            AutoStatus::Saved => {
                for k in 0..4 {
                    c.fill(41 + k * 5, 54 + k * 5, 8, 8, GOOD);
                }
                for k in 0..6 {
                    c.fill(56 + k * 5, 69 - k * 5, 8, 8, GOOD);
                }
            }
            AutoStatus::Failed => {
                for k in 0..8 {
                    c.fill(43 + k * 4, 40 + k * 4, 8, 8, DANGER);
                    c.fill(43 + k * 4, 68 - k * 4, 8, 8, DANGER);
                }
            }
        }
        c.center(text, 242, 57, 5, color, 302);
    }
    true
}

/// The desktop selector releases its font before the game owns the window.
pub fn load(machine: &Machine) -> Option<Box<[u32]>> {
    let rows = art::font(machine)?;
    let mut pixels = vec![0; TOTAL].into_boxed_slice();
    paint(&rows, &mut pixels).then_some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_publication_sheet_keeps_alpha_and_separates_failure() {
        let rows = [0; 224 * 13];
        let mut pixels = vec![0x1234; TOTAL];
        assert!(!paint(&rows, &mut pixels[..TOTAL - 1]));
        assert!(pixels.iter().all(|&p| p == 0x1234));
        assert!(paint(&rows, &mut pixels));
        let states = pixels.as_chunks::<WORDS>().0;
        for (frame, key) in states.iter().zip([SUN, GOOD, DANGER]) {
            assert_eq!(frame[0], 0);
            assert_eq!(frame[WORDS - 1], 0);
            assert!(frame.contains(&(0xff00_0000 | key)));
            assert!(frame.iter().all(|p| matches!(p >> 24, 0 | 255)));
        }
        assert!(!states[0].contains(&(0xff00_0000 | GOOD)));
        assert!(!states[2].contains(&(0xff00_0000 | GOOD)));
    }
}
