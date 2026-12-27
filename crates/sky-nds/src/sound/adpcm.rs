//! IMA quantizer state for a single 4-bit NTR sample stream.

// Standard IMA step sizes. Values are part of the interchange format.
const STEP: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

#[derive(Default, Clone, Copy)]
pub(super) struct Decoder {
    predictor: i16,
    index: u8,
}

impl Decoder {
    pub(super) fn from_header(word: u32) -> Self {
        Self {
            predictor: (word as i16).max(-32767),
            index: (((word >> 16) & 127) as u8).min(88),
        }
    }

    pub(super) fn decode(&mut self, nibble: u8) -> i16 {
        let quantum = STEP[usize::from(self.index)];
        let magnitude = nibble & 7;
        // Truncate each binary weight independently, before the addition.
        let delta = quantum / 8
            + i32::from(magnitude & 1) * (quantum / 4)
            + i32::from((magnitude >> 1) & 1) * (quantum / 2)
            + i32::from(magnitude >> 2) * quantum;
        let signed = if nibble & 8 == 0 { delta } else { -delta };
        self.predictor = (i32::from(self.predictor) + signed).clamp(-32767, 32767) as i16;
        self.index = if magnitude < 4 {
            self.index.saturating_sub(1)
        } else {
            (self.index + 2 * (magnitude - 3)).min(88)
        };
        self.predictor
    }
}
