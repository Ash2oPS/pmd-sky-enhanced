//! Bearing of the incident light for each study. Index zero keeps the old
//! default. One direction is shared by the projected terrain and actor masks.
use sky_relief::batch::{STRIDE, TINT};

pub(in super::super) const INDEX: usize = TINT * STRIDE + 11;
const BEARING: usize = INDEX + 4;

#[rustfmt::skip]
const DEGREES: [u16; 229] = [
      0, 320, 336,  69,  37,  32,  92,  47, 133,  24, 128, 117,   9, 116, 278, 261,
    249,  67, 128,  86,  73,  55,  31,  16, 294, 129, 148,  41,  96, 257, 285, 157,
    171,  20,   9, 347,  17,  13,  14,   9,  53,  63, 282, 305,  29,  38, 117,  25,
     87, 267, 313, 143,  16, 161, 115, 282,  88,  74,  59,  62,  98,  46,  90, 122,
    154,  57,  94, 272,  90, 144, 221,  32,  75, 147, 319, 272, 256, 286, 128,  65,
     92, 275, 109, 132,  28,  12, 298, 283, 300, 254, 236, 122,  73,  72,  82, 293,
    171,  49,  31, 135,   5, 119,  29,  22, 162,  52,  19, 121, 151, 171, 154, 145,
    161, 166, 173, 175,  18,  22,  14,   5,  83,  77,  68,  74,  81,  63,  52,  71,
     84, 283, 277, 134,  51, 292,  37, 308, 268,  69, 123,  52,  56,  33,  71,  48,
     36,  64,  90, 172, 151, 148,  61, 258,  53,  45,  66,  34,  21, 129, 136, 151,
    179, 169,  27, 305, 126, 105,  91,  67,  75, 318, 167,  76,  97, 266,  23,  14,
     10, 165,  89,  91,  17, 347, 129, 148, 152, 163, 177, 121, 160, 145,  23,  78,
     37, 298,  24, 147,  33,  71, 292, 279,  88, 289, 139, 272,  37, 286, 269, 105,
    129,  39, 281, 323,  57, 103, 128,  32, 317, 142, 316,  44,  67,  45, 154, 271,
     47,  64,  28, 136,  88,
];

/// Reserve no further packet space. The sky direction is constant across
/// stages; short attack lights can still deflect individual shadows.
pub(in super::super) fn project(atlas: &mut [u32]) -> (i32, i32) {
    let angle = DEGREES[atlas[INDEX] as usize];
    atlas[BEARING] = u32::from(angle);
    let (dy, dx) = f32::from(angle).to_radians().sin_cos();
    ((dx * 60.).round() as i32, (dy * 38.).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_and_shadow_share_one_direction_without_writing_the_room_grid() {
        let mut a = vec![0x42424242; BEARING + 2];
        for i in 1..=228 {
            a[INDEX] = i;
            let (dx, dy) = project(&mut a);
            assert!(a[BEARING] < 360);
            assert!(dx.abs() <= 60 && dy.abs() <= 38);
            assert!(dx.abs() + dy.abs() >= 38);
            assert_eq!(a[BEARING + 1], 0x42424242);
            assert_eq!(a[BEARING - 1], 0x42424242);
        }
    }
}
