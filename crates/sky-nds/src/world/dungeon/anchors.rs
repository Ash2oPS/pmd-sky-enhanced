//! Room bounds shared by the visibility veil and world-space lighting.
use super::{CELLS, Dungeon, HEIGHT, HIDDEN, WIDTH, cell, half, point};

const ROOMS: usize = 0xeee8;

/// Half-open tile rectangle containing the supplied cell. Entries beyond the
/// live count can still hold coordinates from an earlier floor.
pub(super) fn bounds(data: &[u8], room: u8, x: i32, y: i32) -> Option<[i32; 4]> {
    let count = data[0xeee4];
    if room >= count || count > 32 {
        return None;
    }
    let at = ROOMS + 28 * usize::from(room);
    let (x0, y0) = point(data, at + 2);
    let (x1, y1) = point(data, at + 6);
    if x0 < 0
        || y0 < 0
        || x1 > WIDTH as i32
        || y1 > HEIGHT as i32
        || !(x0..x1).contains(&x)
        || !(y0..y1).contains(&y)
    {
        return None;
    }
    Some([x0, y0, x1, y1])
}

impl Dungeon<'_> {
    /// Two half-tile coordinates, or zero for an unknown cell or a hallway.
    /// Reuse a verified extent locally while walking the same immutable view.
    pub(crate) fn room_centers(&self) -> impl FnMut(i32, i32) -> [u8; 2] + '_ {
        let mut last = None;
        move |x, y| {
            if self.terrain.is_none() {
                return [0; 2];
            }
            lookup(self.scene.data, &self.slots, x, y, &mut last).unwrap_or_default()
        }
    }
}

fn lookup(
    data: &[u8],
    slots: &[u16],
    x: i32,
    y: i32,
    last: &mut Option<(u8, [i32; 4])>,
) -> Option<[u8; 2]> {
    let discovered = |n: usize| slots[n] & HIDDEN == 0 && half(data, CELLS + 20 * n + 2) == 3;
    let n = cell((x, y))?;
    if !discovered(n) {
        return None;
    }
    let room = data[CELLS + 20 * n + 7];
    if let Some((id, [x0, y0, x1, y1])) = *last
        && id == room
    {
        return ((x0..x1).contains(&x) && (y0..y1).contains(&y))
            .then_some([(x0 + x1) as u8, (y0 + y1) as u8]);
    }
    let [x0, y0, x1, y1] = bounds(data, room, x, y)?;
    // A glimpse from a corridor must not reveal the size of the next room.
    let visited = |u: i32, v: i32| {
        let n = v as usize * WIDTH + u as usize;
        discovered(n) && data[CELLS + 20 * n + 7] == room
    };
    if !visited(x0, y0)
        || !visited(x1 - 1, y0)
        || !visited(x0, y1 - 1)
        || !visited(x1 - 1, y1 - 1)
        || !visited((x0 + x1) / 2, (y0 + y1) / 2)
    {
        return None;
    }
    *last = Some((room, [x0, y0, x1, y1]));
    Some([(x0 + x1) as u8, (y0 + y1) as u8])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::dungeon::CELL_COUNT;

    fn anchor(data: &[u8], slots: &[u16], x: i32, y: i32) -> Option<[u8; 2]> {
        lookup(data, slots, x, y, &mut None)
    }

    fn setup(room: u8, corners: [i16; 4]) -> Vec<u8> {
        let mut data = vec![0; ROOMS + 28 * 32];
        data[0xeee4] = room + 1;
        let at = ROOMS + 28 * usize::from(room);
        for (i, v) in corners.into_iter().enumerate() {
            data[at + 2 + i * 2..at + 4 + i * 2].copy_from_slice(&v.to_le_bytes());
        }
        for cell in data[CELLS..CELLS + 20 * CELL_COUNT].as_chunks_mut::<20>().0 {
            cell[2] = 3;
            cell[7] = room;
        }
        data
    }

    #[test]
    fn half_tiles_preserve_odd_widths_and_exclusive_map_limits() {
        let slots = [0; CELL_COUNT];
        let data = setup(31, [51, 26, 56, 32]);
        for x in 51..56 {
            for y in 26..32 {
                assert_eq!(anchor(&data, &slots, x, y), Some([107, 58]));
            }
        }
        for (x, y) in [(50, 26), (51, 25), (56, 26), (51, 32), (-1, 0), (0, -1)] {
            assert_eq!(anchor(&data, &slots, x, y), None);
        }
        let single = setup(0, [0, 0, 1, 1]);
        assert_eq!(anchor(&single, &slots, 0, 0), Some([1, 1]));
    }

    #[test]
    fn unfinished_and_incoherent_room_records_do_not_project() {
        let slots = [0; CELL_COUNT];
        let mut data = setup(1, [5, 6, 12, 14]);
        let id = CELLS + 20 * cell((6, 8)).unwrap() + 7;
        for room in [2, 32, 0xfe, 0xff] {
            data[id] = room;
            assert_eq!(anchor(&data, &slots, 6, 8), None);
        }
        data[id] = 1;
        for count in [0, 1, 33, 255] {
            data[0xeee4] = count;
            assert_eq!(anchor(&data, &slots, 6, 8), None);
        }
        for corners in [
            [-1, 0, 7, 9],
            [0, -1, 7, 9],
            [0, 0, 57, 9],
            [0, 0, 7, 33],
            [6, 7, 6, 8],
            [7, 8, 6, 7],
            [5, 7, 6, 9],
            [4, 5, 13, 8],
        ] {
            assert_eq!(anchor(&setup(0, corners), &slots, 6, 8), None);
        }
    }

    #[test]
    fn discovery_precedes_lookup_and_the_room_limits_must_be_public() {
        let mut slots = [0; CELL_COUNT];
        let mut data = setup(0, [2, 4, 8, 9]);
        for pt in [(4, 5), (2, 4), (7, 4), (2, 8), (7, 8), (5, 6)] {
            let n = cell(pt).unwrap();
            let at = CELLS + 20 * n;
            slots[n] = HIDDEN;
            assert_eq!(anchor(&data, &slots, 4, 5), None);
            slots[n] = 0;
            for flags in 0..=2 {
                data[at + 2] = flags;
                assert_eq!(anchor(&data, &slots, 4, 5), None);
            }
            data[at + 2] = 3;
            data[at + 7] = 255;
            assert_eq!(anchor(&data, &slots, 4, 5), None);
            data[at + 7] = 0;
        }
        assert_eq!(anchor(&data, &slots, 4, 5), Some([10, 13]));
        // A hidden slot is never used to find the room index, even on a lit map.
        let n = cell((4, 5)).unwrap();
        slots[n] = HIDDEN;
        assert_eq!(anchor(&data[..CELLS + 20 * n], &slots, 4, 5), None);
    }

    #[test]
    fn a_cached_extent_cannot_open_an_unseen_cell_or_cross_a_boundary() {
        let mut slots = [0; CELL_COUNT];
        let data = setup(0, [2, 4, 8, 9]);
        slots[cell((4, 5)).unwrap()] = HIDDEN;
        let mut last = None;
        assert_eq!(lookup(&data, &slots, 3, 5, &mut last), Some([10, 13]));
        assert_eq!(lookup(&data, &slots, 4, 5, &mut last), None);
        assert_eq!(lookup(&data, &slots, 8, 5, &mut last), None);
        assert_eq!(lookup(&data, &slots, 7, 5, &mut last), Some([10, 13]));
    }
}
