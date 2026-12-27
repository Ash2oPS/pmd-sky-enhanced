//! C2SP effect witnesses. Coordinates describe the current screen-space
//! anchor only. A light still needs independently verified, visible ink.
use super::{Actor, Dungeon, ENTITIES, ENTITY_SIZE, RAM_BASE, half, point, word};

const CONTROL_PTR: usize = 0x2d_cb00;
const EFFECTS: usize = 0x2c_ce84;
const ANIMATIONS: usize = 0x2c_99bc;
const MOVES_PTR: usize = 0x0a_ffb0;
const LIVE_SIZE: usize = 316;
const MONSTERS: usize = 0x7f4;
const RECORD: usize = 0x240;
const ACTOR_COUNT: usize = 20;
const BUSY: usize = 0xc4;
const ON_MONSTER: usize = 0x618;
const HIT: u16 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Source {
    pub uid: u32,
    pub effect: u16,
    pub ability: Option<u16>,
    pub element: Option<u8>,
    pub phase: Phase,
    pub x: i32,
    pub y: i32,
    /// Expected first OAM piece of a verified scrolling strip.
    pub strip: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Charge,
    Travel,
    Release,
    Hit,
    Condition,
    Other,
}

// Read only from the C2SP data heap. WAN steps can have a halfword
// alignment even when their control block is word-aligned.
fn heap(ram: &[u8], address: u32, length: usize, align: u32) -> Option<&[u8]> {
    if address < 0x0209_0000 || !address.is_multiple_of(align) {
        return None;
    }
    let at = (address - RAM_BASE) as usize;
    ram.get(..CONTROL_PTR)?.get(at..)?.get(..length)
}

struct Effect {
    uid: u32,
    id: u16,
    stage: u32,
    starting: bool,
    world: (i32, i32),
    anchor: (i32, i32),
    strip: Option<(i32, i32)>,
}

impl Effect {
    fn read(room: &Dungeon<'_>, f: &[u8], next: u32) -> Option<Self> {
        let uid = word(f, 12);
        let id = u16::try_from(word(f, 0x14)).ok()?;
        let stage = word(f, 4);
        let kind = word(f, 8);
        if uid == u32::MAX
            || !(1..=32).contains(&next.wrapping_sub(uid))
            || word(f, 0) != 0
            || !(1..700).contains(&id)
            || !matches!(stage, 1 | 2 | 6 | 7)
            || !matches!(kind, 1 | 3)
            || word(f, 0x40) != kind
        {
            return None;
        }
        let start = EFFECTS + 28 * usize::from(id);
        let spec = room.ram.get(start..start + 28)?;
        if word(spec, 0) != kind
            || word(spec, 4) != word(f, 0x44)
            || word(spec, 8) != word(f, 0x48)
            || word(spec, 12) != word(f, 0x50)
            || spec[24] != 0
            || spec[26..28] != f[0x60..0x62]
        {
            return None;
        }

        let c = &f[0x68..0xe4];
        if !matches!(word(c, 0), 0x9231_8000 | 0x9231_a000)
            || half(c, 4) != 1
            || half(f, 0x64) >= 0x80
            || half(f, 0x64) != half(c, 0x70)
            || half(c, 0x3a) != half(c, 0x3c)
        {
            return None;
        }
        let after = word(c, 0x4c);
        let advance = after.checked_sub(word(c, 0x48))?;
        if !(12..=12 * 64).contains(&advance) || !advance.is_multiple_of(12) {
            return None;
        }
        let step = heap(room.ram, after.checked_sub(12)?, 12, 2)?;
        if step[0] == 0
            || u16::from(step[0]) < half(c, 6)
            || (half(c, 6) == 0 && half(c, 0) & 0x2000 == 0)
            || half(step, 2) != half(c, 0x3a)
            || step[4..8] != c[0x20..0x24]
        {
            return None;
        }
        let world = point(f, 0x20);
        let (dx, dy) = point(f, 0x24);
        let (sx, sy) = point(c, 0x1c);
        let (ox, oy) = point(c, 0x20);
        // The large, multi-part Mud Sport release translates a strip
        // through a full 256-pixel OAM wrap. Its moving origin is not
        // the point on the affected actor. Verify that exact sequence
        // before selecting the actor's WAN-adjusted screen position.
        let anchor = if id == 181 && stage == 6 {
            let frame = advance as i32 / 12 - 1;
            let shift = if frame < 17 { -136 + 16 * frame } else { 0 };
            if kind != 3
                || dx != 0
                || !(-8..=-6).contains(&dy)
                || frame >= 20
                || (ox, oy) != (0, shift)
            {
                return None;
            }
            (sx, sy)
        } else {
            (sx + ox, sy + oy)
        };
        // Keep the panel's own origin. If OAM has not yet caught up with a
        // sprint, do not move the effect to the next camera by prediction.
        if (world.0 + dx - room.origin.0, world.1 + dy - room.origin.1) != (sx, sy)
            || !(-64..320).contains(&anchor.0)
            || !(-64..256).contains(&anchor.1)
            || !room.known(world.0, world.1)
            || !room.scene.in_sight(room.index(world.0, world.1)?)
        {
            return None;
        }
        Some(Self {
            uid,
            id,
            stage,
            starting: kind == 3
                && next.wrapping_sub(uid) == 1
                && advance == 12
                && half(c, 6) == u16::from(step[0])
                && half(c, 12) == 0,
            world,
            anchor,
            // The first piece is (-24,-161) relative to this WAN frame.
            // Compare signed hardware coordinates after the 8-bit wrap.
            strip: (id == 181 && stage == 6)
                .then_some((sx - 24, (sy + oy - 161 + 64).rem_euclid(256) - 64)),
        })
    }
}

struct Action<'a> {
    user: usize,
    id: u16,
    element: Option<u8>,
    category: u8,
    animation: &'a [u8],
}

impl Dungeon<'_> {
    /// This does not grant visibility. Require a matching OAM group and
    /// pixels owned by that group in the completed native scanout.
    pub(crate) fn emissions(&self) -> [Option<Source>; 4] {
        let mut out = [None; 4];
        let Some(ptr) = self.ram.get(CONTROL_PTR..CONTROL_PTR + 4) else {
            return out;
        };
        let Some(control) = heap(self.ram, word(ptr, 0), 0x2788, 4) else {
            return out;
        };
        if !self.linear_objects || word(control, 0x2784) != 0 {
            return out;
        }
        let next = word(control, 0x2780);
        let entries = control[..0x2780].as_chunks::<LIVE_SIZE>().0;
        let mut count = 0;
        for f in entries {
            if word(f, 12) == u32::MAX {
                continue;
            }
            let Some(effect) = Effect::read(self, f, next) else {
                continue;
            };
            if count == out.len()
                || entries
                    .iter()
                    .filter(|row| word(*row, 12) == effect.uid)
                    .count()
                    != 1
            {
                return [None; 4];
            }
            let (phase, action) = self.classify(&effect);
            out[count] = Some(Source {
                uid: effect.uid,
                effect: effect.id,
                ability: action.as_ref().map(|a| a.id),
                element: action.and_then(|a| a.element),
                phase,
                x: effect.anchor.0,
                y: effect.anchor.1,
                strip: effect.strip,
            });
            count += 1;
        }
        out
    }

    fn emission_actor(&self, slot: usize) -> Option<Actor> {
        let e = ENTITIES + slot * ENTITY_SIZE;
        let id = half(self.scene.data, e + 0x26);
        let mut actors = self.actors().filter(|actor| actor.id == id);
        let actor = actors.next()?;
        (actors.next().is_none()
            && word(self.scene.data, e) == 1
            && word(self.scene.data, e + 0xb4)
                == self.scene.address + (MONSTERS + slot * RECORD) as u32
            && actor.x == word(self.scene.data, e + 12) as i32 >> 8
            && actor.y == word(self.scene.data, e + 16) as i32 >> 8)
            .then_some(actor)
    }

    fn effect_slot(&self, pointer: u32) -> Option<usize> {
        let offset = (pointer.checked_sub(self.scene.address)? as usize).checked_sub(ENTITIES)?;
        (offset < ACTOR_COUNT * ENTITY_SIZE && offset.is_multiple_of(ENTITY_SIZE))
            .then_some(offset / ENTITY_SIZE)
    }

    fn current_action(&self) -> Option<Action<'_>> {
        let d = self.scene.data;
        let user = self.effect_slot(word(d, BUSY))?;
        self.emission_actor(user)?;
        let m = &d[MONSTERS + user * RECORD..][..RECORD];
        if d[0x11] != 0 || m[0x152] != 1 {
            return None;
        }
        // The player supplies an actor, then a move. AI uses the first
        // parameter for the move. A regular attack (50) has no usable slot.
        let index = match half(m, 0x4a) {
            20 if usize::from(m[0x4e]) == user => m[0x54],
            21 => m[0x4e],
            _ => return None,
        };
        let q = m[0x124..0x144].as_chunks::<8>().0.get(usize::from(index))?;
        let id = half(q, 4);
        // Exists, last used, not a continuation of a linked chain.
        if q[0] & 0x13 != 0x11 || !(1..559).contains(&id) {
            return None;
        }
        let table = heap(self.ram, word(self.ram, MOVES_PTR), 559 * 26, 4)?;
        let t = &table[usize::from(id) * 26..][..26];
        if half(t, 22) != id || t[2] > 18 || t[3] > 2 {
            return None;
        }
        let start = ANIMATIONS + 24 * usize::from(id);
        let animation = self.ram.get(start..start + 24)?;
        // A base table is insufficient for variable-type moves and
        // Normalize. Copied/called moves can replace both identity and type.
        if matches!(id, 40 | 119 | 138 | 227 | 229 | 327 | 330 | 465 | 525) || m[0x221] != 0 {
            return None;
        }
        let element =
            (t[2] != 0 && !matches!(id, 31 | 324 | 467 | 471) && !m[0x60..0x62].contains(&107))
                .then_some(t[2]);
        Some(Action {
            user,
            id,
            element,
            category: t[3],
            animation,
        })
    }

    fn bound_actor(&self, fx: &Effect) -> Option<usize> {
        let rows = &self.scene.data[ON_MONSTER..ON_MONSTER + 3 * 16];
        let mut matches = rows
            .as_chunks::<16>()
            .0
            .iter()
            .filter(|row| word(*row, 0) == fx.uid);
        let slot = self.effect_slot(word(matches.next()?, 12))?;
        let actor = self.emission_actor(slot)?;
        (matches.next().is_none() && (actor.x, actor.y) == fx.world).then_some(slot)
    }

    // On the first tick the live effect may precede the attachment list.
    // Accept only an otherwise unambiguous release: the newest animation,
    // a unique reference in the whole move catalogue and one visible actor
    // at its exact world position. Never excuse a contradictory attachment.
    fn release_started(&self, fx: &Effect) -> bool {
        let links = &self.scene.data[ON_MONSTER..ON_MONSTER + 3 * 16];
        fx.starting
            && links
                .as_chunks::<16>()
                .0
                .iter()
                .all(|row| word(row, 0) == u32::MAX)
            && self.actors().filter(|a| (a.x, a.y) == fx.world).count() == 1
            && self.ram[ANIMATIONS..EFFECTS]
                .as_chunks::<24>()
                .0
                .iter()
                .flat_map(|row| [0, 2, 4, 6].map(|at| half(row, at)))
                .filter(|&id| id == fx.id)
                .take(2)
                .count()
                == 1
    }

    fn hurt_actor(&self, fx: &Effect) -> Option<(usize, bool)> {
        let d = self.scene.data;
        let mut hits = (0..ACTOR_COUNT).filter_map(|slot| {
            if d[ENTITIES + slot * ENTITY_SIZE + 0xae] != 6 {
                return None;
            }
            let actor = self.emission_actor(slot)?;
            if actor.x.abs_diff(fx.world.0) > 2 || !(6..=8).contains(&(actor.y - fx.world.1)) {
                return None;
            }
            let m = &d[MONSTERS + slot * RECORD..][..RECORD];
            // The observed poison tick resets the countdown to 20 before
            // the generic hit appears. This is a condition tint only.
            let poison =
                m[0xbf] == 2 && m[0xc0] == 127 && m[0xc1] == 20 && actor.y - fx.world.1 == 7;
            Some((slot, poison))
        });
        let result = hits.next()?;
        hits.next().is_none().then_some(result)
    }

    fn classify(&self, fx: &Effect) -> (Phase, Option<Action<'_>>) {
        let d = self.scene.data;
        if fx.id == HIT && fx.stage == 7 {
            let target = self.hurt_actor(fx);
            let action = self.current_action();
            if let Some((slot, true)) = target
                && match half(d, MONSTERS + slot * RECORD + 0x4a) {
                    1 => self.effect_slot(word(d, BUSY)) == Some(slot),
                    2 => word(d, BUSY) == 0,
                    _ => false,
                }
            {
                return (Phase::Condition, None);
            }
            // The hit animation is shared by direct attacks and residual
            // damage. A stale damage record alone never identifies a move.
            let matched = action.filter(|a| {
                target.is_some_and(|(slot, poison)| slot != a.user && !poison)
                    && d[MONSTERS + a.user * RECORD + 0x162] == 1
                    && a.category < 2
                    && a.element == Some(d[0x184])
                    && u32::from(a.category) == word(d, 0x188)
            });
            return (Phase::Hit, matched);
        }
        let Some(action) = self.current_action() else {
            return (Phase::Other, None);
        };
        let phase = match fx.stage {
            1 if half(action.animation, 2) == fx.id
                && self.bound_actor(fx) == Some(action.user) =>
            {
                Phase::Charge
            }
            2 if half(action.animation, 6) == fx.id => Phase::Travel,
            6 if half(action.animation, 4) == fx.id
                && (self.bound_actor(fx).is_some() || self.release_started(fx)) =>
            {
                Phase::Release
            }
            _ => return (Phase::Other, None),
        };
        (phase, Some(action))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CAMERA, CELL_COUNT, CELLS, HIDDEN, Scene, WIDTH};
    use super::*;

    const D: usize = 0x100000;
    const CONTROL: usize = 0x180000;
    const STEP: usize = 0x190002;
    const CTRL: usize = CONTROL + 0x68;
    const TABLE: usize = 0x1a0000;
    const M: usize = D + MONSTERS;
    const E: usize = D + ENTITIES;
    const Q: usize = M + 0x124 + 8 * 2;
    const MOVE: u16 = 73;
    const SPEC: usize = TABLE + MOVE as usize * 26;
    const SEQUENCE: usize = ANIMATIONS + MOVE as usize * 24;
    const X: i32 = 300;
    const Y: i32 = 232;
    const CAMERA_X: i32 = 172;
    const CAMERA_Y: i32 = 132;

    fn addr(at: usize) -> u32 {
        RAM_BASE + at as u32
    }
    fn w(r: &mut [u8], at: usize, n: u32) {
        r[at..at + 4].copy_from_slice(&n.to_le_bytes());
    }
    fn h(r: &mut [u8], at: usize, n: u16) {
        r[at..at + 2].copy_from_slice(&n.to_le_bytes());
    }
    fn xy(r: &mut [u8], at: usize, x: i32, y: i32) {
        h(r, at, x as u16);
        h(r, at + 2, y as u16);
    }

    // Two invented visible actors and an arbitrary non-cartridge WAN step.
    fn actor(r: &mut [u8], slot: usize, x: i32, y: i32) {
        let e = E + slot * ENTITY_SIZE;
        let m = M + slot * RECORD;
        let cell = (y / 24) as usize * WIDTH + (x / 24) as usize;
        w(r, D + CELLS + 20 * cell + 12, addr(e));
        w(r, D + 0x12b28 + 4 * slot, addr(e));
        w(r, D + 0x12b28 + 0x50 + 4 * slot, addr(e));
        w(r, e, 1);
        xy(r, e + 4, x / 24, y / 24);
        w(r, e + 12, (x as u32) << 8);
        w(r, e + 16, (y as u32) << 8);
        w(r, e + 0xb4, addr(m));
        r[e + 0x20] = 1;
        h(r, e + 0x26, 4 + slot as u16);
        h(r, m + 4, 33);
        h(r, m + 0x10, 52);
        xy(r, e + 0x2c + 0x1c, x - CAMERA_X, y - CAMERA_Y);
    }

    fn fixture(stage: u32, fx: u16) -> Vec<u8> {
        let mut r = vec![0; CONTROL_PTR + 4];
        let b = &mut r[..];
        xy(b, D + CAMERA + 8, CAMERA_X, CAMERA_Y);
        actor(b, 0, X, Y);
        actor(b, 1, X + 24, Y);
        w(b, D + BUSY, addr(E));
        b[M + 0x152] = 1;
        b[M + 0x162] = 1;
        h(b, M + 0x4a, 21);
        b[M + 0x4e] = 2;
        b[Q] = 0x15;
        h(b, Q + 4, MOVE);
        w(b, MOVES_PTR, addr(TABLE));
        b[SPEC + 2] = 4;
        b[SPEC + 3] = 1;
        h(b, SPEC + 22, MOVE);
        h(b, SEQUENCE + 2, 61);
        h(b, SEQUENCE + 6, 63);
        h(b, SEQUENCE + 4, 62);

        w(b, CONTROL_PTR, addr(CONTROL));
        for n in 0..32 {
            w(b, CONTROL + n * LIVE_SIZE + 12, u32::MAX);
        }
        for n in 0..3 {
            w(b, D + ON_MONSTER + n * 16, u32::MAX);
        }
        if stage == 1 || stage == 6 {
            w(b, D + ON_MONSTER, 0);
            w(
                b,
                D + ON_MONSTER + 12,
                addr(E + usize::from(stage == 6) * ENTITY_SIZE),
            );
        }
        let x = X + match stage {
            2 => 12,
            6 | 7 => 24,
            _ => 0,
        };
        let y = if stage == 7 { Y - 7 } else { Y };
        w(b, CONTROL + 0x2780, 1);
        w(b, CONTROL + 4, stage);
        w(b, CONTROL + 12, 0);
        w(b, CONTROL + 0x14, u32::from(fx));
        xy(b, CONTROL + 0x20, x, y);
        xy(b, CONTROL + 0x24, -1, -5);
        let spec = EFFECTS + 28 * usize::from(fx);
        w(b, CONTROL + 8, 3);
        for (off, live, val) in [(0, 0x40, 3), (4, 0x44, 31), (8, 0x48, 9), (12, 0x50, 12)] {
            w(b, spec + off, val);
            w(b, CONTROL + live, val);
        }
        h(b, CONTROL + 0x64, 9);
        h(b, CTRL + 0x70, 9);
        w(b, CTRL, 0x9231_8000);
        h(b, CTRL + 4, 1);
        h(b, CTRL + 6, 1);
        xy(b, CTRL + 0x1c, x - CAMERA_X - 1, y - CAMERA_Y - 5);
        xy(b, CTRL + 0x20, 3, -2);
        h(b, CTRL + 0x3a, 4);
        h(b, CTRL + 0x3c, 4);
        w(b, CTRL + 0x48, addr(STEP));
        w(b, CTRL + 0x4c, addr(STEP + 12));
        b[STEP] = 2;
        h(b, STEP + 2, 4);
        xy(b, STEP + 4, 3, -2);
        if stage == 7 {
            b[E + ENTITY_SIZE + 0xae] = 6;
            b[D + 0x184] = 4;
            w(b, D + 0x188, 1);
        }
        r
    }

    fn room(ram: &[u8]) -> Dungeon<'_> {
        Dungeon {
            ram,
            scene: Scene {
                data: &ram[D..D + CAMERA + 72],
                address: addr(D),
                focus: (12, 9),
                room: 255,
                range: 2,
                lit: true,
                revealed: false,
                resetting: false,
            },
            linear_objects: true,
            terrain: None,
            origin: (CAMERA_X, CAMERA_Y),
            awaiting_start: false,
            slots: [0; CELL_COUNT],
        }
    }

    fn first(r: &[u8]) -> Source {
        let [Some(v), None, None, None] = room(r).emissions() else {
            panic!("expected a single source")
        };
        v
    }

    #[test]
    fn distinguishes_player_and_ai_parameters_and_all_three_phases() {
        for (stage, fx, phase) in [
            (1, 61, Phase::Charge),
            (2, 63, Phase::Travel),
            (6, 62, Phase::Release),
        ] {
            let mut r = fixture(stage, fx);
            let source = first(&r);
            assert_eq!(source.uid, 0);
            assert_eq!(source.effect, fx);
            assert_eq!(
                (source.phase, source.ability, source.element),
                (phase, Some(MOVE), Some(4))
            );
            h(&mut r, M + 0x4a, 20);
            assert_eq!(first(&r).phase, Phase::Other);
            r[M + 0x4e] = 0;
            r[M + 0x54] = 2;
            assert_eq!(first(&r), source);
            r[M + 0x54] = 4;
            assert_eq!(first(&r).ability, None);
        }
    }

    #[test]
    fn stale_actor_or_table_cannot_color_an_independent_effect() {
        let mut r = fixture(1, 61);
        for (at, value) in [
            (M + 0x4a, 50),
            (M + 0x152, 0),
            (Q, 1),
            (Q, 0x13),
            (D + 0x11, 1),
            (E + 0x20, 0),
            (D + ON_MONSTER, 1),
            (D + ON_MONSTER + 12, 0),
            (SPEC + 22, 0),
            (SPEC + 2, 20),
            (SEQUENCE + 2, 63),
            (M + 0x221, 1),
            (M + 0x4e, 4),
        ] {
            let old = r[at];
            assert_ne!(old, value);
            r[at] = value;
            let source = first(&r);
            assert_eq!(
                (source.phase, source.ability, source.element),
                (Phase::Other, None, None),
                "{at:x}"
            );
            r[at] = old;
        }
        r[M + 0x60] = 107;
        assert_eq!((first(&r).ability, first(&r).element), (Some(MOVE), None));
        w(&mut r, MOVES_PTR, u32::MAX);
        assert_eq!(first(&r).ability, None);
    }

    #[test]
    fn generic_hit_needs_a_hurt_target_and_matching_damage_record() {
        let mut r = fixture(7, HIT);
        let source = first(&r);
        assert_eq!(
            (source.phase, source.ability, source.element),
            (Phase::Hit, Some(MOVE), Some(4))
        );
        for (at, value) in [
            (M + 0x4a, 50),
            (M + 0x162, 0),
            (D + 0x184, 1),
            (D + 0x188, 0),
            (E + ENTITY_SIZE + 0xae, 7),
        ] {
            let old = r[at];
            r[at] = value;
            let source = first(&r);
            assert_eq!(
                (source.phase, source.ability, source.element),
                (Phase::Hit, None, None)
            );
            r[at] = old;
        }
    }

    #[test]
    fn poison_requires_a_unique_injured_target_and_a_renewed_timer() {
        let mut r = fixture(7, HIT);
        w(&mut r, D + BUSY, 0);
        let m = M + RECORD;
        r[m + 0xbf] = 2;
        r[m + 0xc0] = 127;
        r[m + 0xc1] = 20;
        h(&mut r, m + 0x4a, 2);
        let source = first(&r);
        assert_eq!(
            (source.phase, source.ability, source.element),
            (Phase::Condition, None, None)
        );
        for (at, value) in [
            (m + 0xbf, 1),
            (m + 0xc0, 0),
            (m + 0xc1, 19),
            (E + ENTITY_SIZE + 0xae, 7),
            (E + ENTITY_SIZE + 0x20, 0),
        ] {
            let old = r[at];
            r[at] = value;
            assert_eq!(first(&r).phase, Phase::Hit);
            r[at] = old;
        }
        xy(&mut r, CONTROL + 0x20, X + 27, Y - 7);
        xy(&mut r, CTRL + 0x1c, X + 26 - CAMERA_X, Y - 12 - CAMERA_Y);
        assert_eq!(first(&r).phase, Phase::Hit);
    }

    #[test]
    fn first_release_needs_fresh_clock_unique_catalogue_and_no_attachment() {
        let mut r = fixture(6, 62);
        w(&mut r, D + ON_MONSTER, u32::MAX);
        assert_eq!(first(&r).phase, Phase::Other); // Countdown already advanced.
        h(&mut r, CTRL + 6, 2);
        let source = first(&r);
        assert_eq!((source.phase, source.ability), (Phase::Release, Some(MOVE)));
        h(&mut r, ANIMATIONS + 24 + 6, 62);
        assert_eq!(first(&r).phase, Phase::Other);
        h(&mut r, ANIMATIONS + 24 + 6, 0);
        w(&mut r, CONTROL + 0x2780, 2);
        assert_eq!(first(&r).phase, Phase::Other);
        w(&mut r, CONTROL + 0x2780, 1);
        w(&mut r, D + ON_MONSTER, 0);
        w(&mut r, D + ON_MONSTER + 12, addr(E)); // Wrong actor.
        assert_eq!(first(&r).phase, Phase::Other);
    }

    #[test]
    fn wrapped_release_can_only_use_the_verified_anchor_of_its_own_sequence() {
        let mut r = fixture(6, 181);
        h(&mut r, SEQUENCE + 4, 181);
        for i in [0, 9, 16, 17, 19] {
            let frame = STEP + i * 12;
            let y = if i < 17 { -136 + i as i32 * 16 } else { 0 };
            w(&mut r, CTRL + 0x4c, addr(frame + 12));
            r[frame] = 2;
            h(&mut r, frame + 2, 4);
            xy(&mut r, frame + 4, 0, y);
            xy(&mut r, CTRL + 0x20, 0, y);
            xy(&mut r, CONTROL + 0x24, 0, -7);
            xy(&mut r, CTRL + 0x1c, 152, 93);
            let source = first(&r);
            assert_eq!(
                source.strip,
                Some((128, (93 + y - 161 + 64).rem_euclid(256) - 64))
            );
            assert_eq!(
                (source.phase, source.x, source.y),
                (Phase::Release, 152, 93)
            );
            xy(&mut r, frame + 4, 0, y + 1);
            xy(&mut r, CTRL + 0x20, 0, y + 1);
            assert_eq!(room(&r).emissions(), [None; 4]);
        }
    }

    #[test]
    fn condition_is_not_a_move_or_an_attack_against_an_already_poisoned_actor() {
        let mut r = fixture(7, HIT);
        let m = M + RECORD;
        r[m + 0xbf] = 2;
        r[m + 0xc0] = 127;
        r[m + 0xc1] = 20;
        h(&mut r, m + 0x4a, 1);
        h(&mut r, M + 0x4a, 50);
        assert_eq!(first(&r).phase, Phase::Hit);
        w(&mut r, D + BUSY, addr(E + ENTITY_SIZE));
        assert_eq!(first(&r).phase, Phase::Condition);
        // A second hurt pose at the same feet but a different logical
        // cell makes a status association ambiguous.
        actor(&mut r, 2, X + 48, Y);
        let other = E + 2 * ENTITY_SIZE;
        r[other + 0xae] = 6;
        w(&mut r, other + 12, ((X + 24) as u32) << 8);
        xy(&mut r, other + 0x2c + 0x1c, X + 24 - CAMERA_X, Y - CAMERA_Y);
        assert_eq!(first(&r).phase, Phase::Hit);
    }

    #[test]
    fn rejects_bad_controls_hidden_tiles_and_mismatched_clocks() {
        let mut r = fixture(1, 61);
        for (at, value) in [
            (CONTROL, 1),
            (CONTROL + 4, 0),
            (CONTROL + 8, 1),
            (CONTROL + 0x44, 33),
            (CONTROL + 0x64, 8),
            (CONTROL + 0x2784, 1),
            (CONTROL + 0x2780, 0),
            (CTRL + 0x1c, 0),
            (CTRL + 0x20, 9),
            (CTRL + 0x3c, 6),
            (CTRL + 6, 3),
            (STEP, 0),
        ] {
            let old = r[at];
            assert_ne!(old, value);
            r[at] = value;
            assert_eq!(room(&r).emissions(), [None; 4], "{at:x}");
            r[at] = old;
        }
        let mut d = room(&r);
        d.slots[9 * WIDTH + 12] = HIDDEN;
        assert_eq!(d.emissions(), [None; 4]);
        let mut d = room(&r);
        d.scene.lit = false;
        d.scene.focus = (2, 2);
        assert_eq!(d.emissions(), [None; 4]);
        for at in [0, u32::MAX, addr(CONTROL + 1), addr(CONTROL_PTR - 4)] {
            w(&mut r, CONTROL_PTR, at);
            assert_eq!(room(&r).emissions(), [None; 4]);
        }
    }

    #[test]
    fn rejects_ambiguous_ids_and_overflow_without_dropping_an_arbitrary_member() {
        let mut r = fixture(2, 63);
        w(&mut r, CONTROL + 0x2780, 5);
        for slot in 1..=4 {
            r.copy_within(CONTROL..CONTROL + LIVE_SIZE, CONTROL + slot * LIVE_SIZE);
            assert_eq!(room(&r).emissions(), [None; 4]);
            w(&mut r, CONTROL + slot * LIVE_SIZE + 12, slot as u32);
            let expected = if slot == 4 { 0 } else { slot + 1 };
            assert_eq!(room(&r).emissions().iter().flatten().count(), expected);
        }
    }
}
