//! Effective C2SP floor weather. The layout may hold "random" or an old
//! climate after a move. Rendering must not draw a second random value.
use super::Dungeon;

impl Dungeon<'_> {
    pub(crate) fn weather(&self) -> u8 {
        let data = self.scene.data;
        active(data[0xcd38], data[0xcd5d])
    }
}

fn active(current: u8, suppressed: u8) -> u8 {
    if current < 8 && suppressed == 0 {
        current
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_resolved_unsuppressed_condition_is_visible() {
        for current in 0..=u8::MAX {
            assert_eq!(active(current, 0), if current < 8 { current } else { 0 });
            assert_eq!(active(current, 1), 0);
            assert_eq!(active(current, 0xff), 0);
        }
    }
}
