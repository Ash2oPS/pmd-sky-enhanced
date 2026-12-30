//! One adjacent sample of evidence, never a texture source.
use super::super::dungeon::{bounds, inside};
use super::{DisplayList, Dungeon, Footing, Fragment, MAX_PIECES, Memory, OBJ, SUBJECTS, Subject};

type Pair = (Fragment, Fragment, Footing);

pub(in crate::video) struct Contact {
    ready: Option<Pair>,
    prior: Option<Pair>,
    rows: [u64; 128],
}

impl Default for Contact {
    fn default() -> Self {
        Self {
            ready: None,
            prior: None,
            rows: [0; 128],
        }
    }
}

impl Contact {
    pub(in crate::video) fn advance(&mut self, matched: bool) {
        self.prior = self.ready.take().filter(|_| matched);
    }

    fn words(memory: &Memory, body: Fragment) -> Option<impl Iterator<Item = u64> + '_> {
        let pose = bounds(body)?;
        let start = usize::from(body.attributes[2] & 1023) * 128;
        let count = (pose.w * pose.h) as usize / 8;
        if !inside(pose)
            || body.attributes[0] & 8192 == 0
            || count > 128
            || start + count * 8 > 131072
        {
            return None;
        }
        Some((0..count).map(move |i| memory.tile_row(OBJ[0], start + 8 * i, true)))
    }

    pub(in crate::video) fn record(
        &mut self,
        memory: &Memory,
        body: Fragment,
        disk: Fragment,
        foot: Footing,
    ) {
        self.prior = None;
        if !bounds(disk).is_some_and(inside) {
            return;
        }
        if let Some(words) = Self::words(memory, body) {
            for (dst, src) in self.rows.iter_mut().zip(words) {
                *dst = src;
            }
            self.ready = Some((body, disk, foot));
        }
    }

    pub(in crate::video) fn unchanged(&self, memory: &Memory) -> Option<Pair> {
        let pair = self.prior?;
        Self::words(memory, pair.0)?
            .zip(self.rows.iter())
            .all(|(a, b)| a == *b)
            .then_some(pair)
    }
}

impl DisplayList {
    pub(in super::super) fn attack_contact(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        attrs: &[[u16; 3]; MAX_PIECES],
        display: u32,
        cursor: &mut (usize, usize),
    ) {
        let Some(light) = self.light.as_ref() else {
            return;
        };
        let Some((body, disk, foot)) = light.latch.unchanged(memory) else {
            return;
        };
        if light.subjects.len() >= SUBJECTS || light.subjects.iter().any(|s| s.foot.leader) {
            return;
        }
        let Some((b, s)) = map.queued_attack(body, disk, foot, attrs) else {
            return;
        };
        if self.current[b].pose.is_some() || self.current[s].pose.is_some() {
            return;
        }
        let old = (*cursor, self.height);
        let [Some(actor), Some(shadow)] =
            [body, disk].map(|p| self.side_piece(map, memory, display, p, cursor))
        else {
            (*cursor, self.height) = old;
            return;
        };
        self.current[b] = actor;
        self.current[s] = shadow;
        if let Some(light) = self.light.as_mut() {
            light.subjects.push(Subject {
                foot,
                motion: None,
                shadow: disk.identity,
                strips: [None; 4],
            });
        }
    }

    pub(in super::super) fn strike_contact(
        &mut self,
        map: &Dungeon<'_>,
        memory: &Memory,
        display: u32,
        cursor: &mut (usize, usize),
        strike: crate::world::dungeon::motion::Strike,
    ) {
        let Some(light) = self.light.as_ref() else {
            return;
        };
        let slots = strike.body..strike.body + strike.count;
        if light.subjects.len() >= SUBJECTS
            || light
                .subjects
                .iter()
                .any(|s| s.foot.member == strike.foot.member)
            || self.current[slots.clone()].iter().any(|p| p.pose.is_some())
            || self.current[strike.disk].pose.is_some()
        {
            return;
        }
        let old = (*cursor, self.height);
        let mut pieces = [super::Piece::default(); 6];
        let parts = &strike.parts[..strike.count];
        for (dst, fragment) in pieces.iter_mut().zip(parts.iter().chain([&strike.ground])) {
            let Some(piece) = self.side_piece(map, memory, display, *fragment, cursor) else {
                (*cursor, self.height) = old;
                return;
            };
            *dst = piece;
        }
        self.current[slots].copy_from_slice(&pieces[..strike.count]);
        self.current[strike.disk] = pieces[strike.count];
        if let Some(light) = self.light.as_mut() {
            light.subjects.push(Subject {
                foot: strike.foot,
                motion: None,
                shadow: strike.ground.identity,
                strips: std::array::from_fn(|i| parts.get(i + 1).map(|p| p.identity)),
            });
        }
    }
}

#[test]
fn a_changed_last_texel_or_a_gap_invalidates_the_contact() {
    let mut video = crate::video::Video::new();
    video.set_bank(0, 0x82);
    let mut latch = Contact::default();
    let body = Fragment {
        identity: 7,
        attributes: [0x2050, 0x8074, 0x0c00],
        x: 116,
        y: 80,
    };
    let disk = Fragment {
        identity: 9,
        attributes: [0x6068, 120, 0x0dd5],
        x: 120,
        y: 104,
    };
    let foot = Footing {
        id: 7,
        kind: 12,
        member: Some(0),
        leader: true,
        x: 128,
        y: 108,
    };
    latch.record(&video.memory, body, disk, foot);
    latch.advance(true);
    assert!(latch.unchanged(&video.memory).is_some());
    video.write8(true, 0x0640_03ff, 1);
    assert!(latch.unchanged(&video.memory).is_none());
    latch.record(&video.memory, body, disk, foot);
    latch.advance(false);
    assert!(latch.unchanged(&video.memory).is_none());
    latch.record(&video.memory, body, disk, foot);
    latch.advance(true);
    latch.advance(true);
    assert!(latch.unchanged(&video.memory).is_none());
}
