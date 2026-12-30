//! Dungeon space, with 256 units per pixel. The native floor remains the
//! authority on entering a new cell (items, stairs, swaps and turn costs).
//! A contact, a turn of the stick and a release do not require a cell change.
use super::{ACTORS, Clock, Floor, Hardware, Room, room};

const UNIT: i32 = 256;
const TILE: i32 = 24 * UNIT;
const RADIUS: i32 = 5 * UNIT;
const SPEED: i32 = 2 * UNIT;
const DASH_SPEED: i32 = 5 * UNIT;
const DASH_TIME: u8 = 8;
const DASH_DELAY: u64 = 48;
const DIR: u16 = 0xf0;
const KEYS: [u16; 8] = [128, 144, 16, 80, 64, 96, 32, 160];
type Pair = (i32, i32);

fn center((x, y): Pair) -> Pair {
    (x * TILE + TILE / 2, y * TILE + TILE / 2)
}

fn tile((x, y): Pair) -> Pair {
    (x.div_euclid(TILE), y.div_euclid(TILE))
}

fn heading((x, y): Pair) -> Option<u8> {
    (0..8).find(|&n| room::step((0, 0), n) == (x.signum(), y.signum()))
}

fn scale((x, y): Pair, speed: i32, min: i32) -> Pair {
    let (x, y) = (i64::from(x), i64::from(y));
    let length = (x * x + y * y).isqrt().max(i64::from(min)).max(1);
    (
        (x * i64::from(speed) / length) as i32,
        (y * i64::from(speed) / length) as i32,
    )
}

#[derive(Default, Clone, Copy)]
pub(in crate::machine) struct Stick {
    pub x: i8,
    pub y: i8,
    pub dash: bool,
}

impl Stick {
    fn axes(self, keys: u16) -> Pair {
        if self.x != 0 || self.y != 0 {
            (i32::from(self.x), i32::from(self.y))
        } else {
            let held = |key| i32::from(keys & key != 0);
            (127 * (held(16) - held(32)), 127 * (held(128) - held(64)))
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Body {
    id: u16,
    pos: Pair,
    cell: Pair,
}

impl Body {
    fn pixel(self) -> Pair {
        (
            (self.pos.0 + UNIT / 2) / UNIT,
            (self.pos.1 + UNIT / 2) / UNIT,
        )
    }

    fn approach(self, leader: Self) -> Pair {
        let home = center(self.cell);
        let anchor = center(leader.cell);
        // Close a small gap when the leader is hugging the far side of
        // their cell. Never back away from a player walking towards us.
        let close = |target: i32, origin: i32, own: i32| {
            let drift = (target - origin).clamp(-6 * UNIT, 6 * UNIT);
            if (origin - own).signum() * drift >= 0 {
                own + drift
            } else {
                own
            }
        };
        (
            close(leader.pos.0, anchor.0, home.0),
            close(leader.pos.1, anchor.1, home.1),
        )
    }

    fn follow(&mut self, target: Pair, step: i32) {
        let diff = (target.0 - self.pos.0, target.1 - self.pos.1);
        let speed = step.max(diff.0.abs().max(diff.1.abs()) / 12);
        let delta = scale(diff, speed, speed);
        self.pos.0 += delta.0;
        self.pos.1 += delta.1;
    }

    // Sample at most one pixel per axis at a time, even while dashing.
    // Resolve each axis separately so grazing a wall keeps tangential speed.
    fn sweep(&mut self, delta: Pair, can_enter: impl Fn(Pair) -> bool) {
        let (dx, dy) = delta;
        let steps = ((dx.abs().max(dy.abs()) + UNIT - 1) / UNIT).max(1);
        let (cx, cy) = center(self.cell);
        let fits = |x: i32, y: i32, leading: Pair| {
            // A movement still being resolved may trail the player's body
            // by one adjacent cell. Never jump an intervening interaction.
            if (x - cx).abs().max((y - cy).abs()) >= TILE + TILE / 2 {
                return false;
            }
            // Only the leading face enters new terrain. If an enemy moved
            // against our back, the opposite direction must stay available.
            [-RADIUS, RADIUS].into_iter().all(|r| {
                let ox = if leading.0 == 0 {
                    r
                } else {
                    RADIUS * leading.0.signum()
                };
                let oy = if leading.1 == 0 {
                    r
                } else {
                    RADIUS * leading.1.signum()
                };
                can_enter(tile((x + ox, y + oy)))
            })
        };
        for i in 1..=steps {
            let x = self.pos.0 + dx * i / steps - dx * (i - 1) / steps;
            let y = self.pos.1 + dy * i / steps - dy * (i - 1) / steps;
            if dx != 0 && fits(x, self.pos.1, (dx, 0)) {
                self.pos.0 = x;
            }
            if dy != 0 && fits(self.pos.0, y, (0, dy)) {
                self.pos.1 = y;
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Motion {
    bodies: [Body; ACTORS],
    blocked: bool,
    dash_held: bool,
    dash_velocity: Pair,
    dash_left: u8,
    dash_ready: u64,
    attack_held: bool,
    strike: Option<u64>,
    moving: bool,
    projection: bool,
    refused: u8,
}

impl Motion {
    pub(super) fn pixel(&self, slot: usize, id: u16) -> Option<Pair> {
        let b = self.bodies.get(slot)?;
        (id != 0 && b.id == id && self.projection).then(|| b.pixel())
    }

    pub(super) fn cancel(&mut self) {
        self.strike = None;
        self.dash_left = 0;
        self.blocked = true;
        self.moving = false;
    }

    fn observe(
        &mut self,
        room: &Room<'_>,
        floor: Floor,
        advance: bool,
        timers: &[super::Timer; ACTORS],
    ) {
        let leader = self.bodies[floor.leader];
        for (i, b) in self.bodies.iter_mut().enumerate() {
            let Some(actor) = room.member(i) else {
                b.id = 0;
                continue;
            };
            let cell = room.location(i);
            let jump = (cell.0 - b.cell.0).abs().max((cell.1 - b.cell.1).abs());
            if b.id != actor.id || jump > 1 || (i == floor.leader && jump == 1 && self.refused == 0)
            {
                *b = Body {
                    id: actor.id,
                    pos: center(cell),
                    cell,
                };
                if i == floor.leader {
                    self.strike = None;
                    self.dash_left = 0;
                    self.refused = 0;
                }
            }
            if i == floor.leader && cell != b.cell {
                self.refused = 0;
            }
            b.cell = cell;
            if advance && i != floor.leader {
                let speed = if i < 4 { 448 } else { 320 };
                let mut target = center(cell);
                if i >= 4
                    && leader.id != 0
                    && leader.cell == room.location(floor.leader)
                    && (cell.0 - leader.cell.0)
                        .abs()
                        .max((cell.1 - leader.cell.1).abs())
                        == 1
                    && room.opponent(leader.cell, i, b.id)
                {
                    if timers[i].intent.is_some()
                        || matches!(actor.action, super::MOVE | super::ATTACK)
                    {
                        continue;
                    }
                    target = b.approach(leader);
                }
                b.follow(
                    target,
                    match actor.speed {
                        0 => speed / 2,
                        s => speed * i32::from(s),
                    },
                );
            }
        }
    }

    pub(super) fn present(&self, h: &mut Hardware) {
        let mut positions = [(0, 0, 0); ACTORS];
        let mut n = 0;
        if self.projection {
            for body in self.bodies.iter().filter(|b| b.id != 0) {
                let (x, y) = body.pixel();
                positions[n] = (body.id, x, y);
                n += 1;
            }
        }
        h.video
            .set_motion(&positions[..n], &h.mem.bytes[..crate::boot::RAM], &h.io[0]);
    }

    pub(super) fn aim(&self, room: &Room<'_>, floor: Floor) -> Option<u8> {
        if !self.projection || !self.moving {
            return None;
        }
        let leader = self.bodies[floor.leader];
        let (x, y) = leader.pixel();
        (4..ACTORS)
            .filter_map(|i| {
                let other = self.bodies[i];
                if other.id == 0 || !room.opponent(leader.cell, i, other.id) {
                    return None;
                }
                let (dx, dy) = (other.cell.0 - leader.cell.0, other.cell.1 - leader.cell.1);
                if dx.abs().max(dy.abs()) != 1
                    || (dx != 0
                        && dy != 0
                        && (!room.ground((other.cell.0, leader.cell.1))
                            || !room.ground((leader.cell.0, other.cell.1))))
                {
                    return None;
                }
                let (tx, ty) = other.pixel();
                Some(((tx - x).pow(2) + (ty - y).pow(2), heading((dx, dy))?))
            })
            .min()
            .map(|(_, dir)| dir)
    }
}

impl Clock {
    pub(super) fn drive(
        &mut self,
        room: &Room<'_>,
        floor: Floor,
        keys: u16,
        advancing: bool,
        free: bool,
    ) -> u16 {
        let (stick, captured) = self.sample;
        let axes = stick.axes(keys);
        let m = &mut self.motion;
        m.observe(room, floor, advancing, &self.actors);
        let dash = stick.dash && !m.dash_held;
        m.dash_held = stick.dash;
        let press = keys & 1 != 0 && !m.attack_held;
        m.attack_held = keys & 1 != 0;
        let terrain = room.ground(room.location(floor.leader));
        m.projection = self.started && !self.was_menu && terrain && room.steering(floor);
        if !m.projection || !advancing || captured {
            m.cancel();
            m.blocked = axes != (0, 0);
            if !terrain || !room.steering(floor) {
                m.bodies[floor.leader].pos = center(room.location(floor.leader));
            }
            return keys;
        }
        m.blocked &= axes != (0, 0);
        // Preserve the key combinations for resting, facing, menus and
        // favorite moves. Never let a diagonal bit become an extra step.
        let run = keys & !DIR == 2 && axes != (0, 0);
        if (keys & !(DIR | 1) != 0 && !run) || self.resting {
            m.strike = None;
            m.dash_left = 0;
            m.moving = false;
            return keys;
        }
        let b = &mut m.bodies[floor.leader];
        let axes = if m.blocked { (0, 0) } else { axes };
        if dash && self.now >= m.dash_ready && axes != (0, 0) {
            m.dash_velocity = scale((axes.0 * UNIT, axes.1 * UNIT), DASH_SPEED, 1);
            m.dash_left = DASH_TIME;
            m.dash_ready = self.now.saturating_add(DASH_DELAY);
        }
        let leader = room.member(floor.leader);
        let speed = leader.as_ref().map_or(1, |a| a.speed);
        let velocity = if m.dash_left != 0 {
            m.dash_left -= 1;
            m.dash_velocity
        } else {
            // Strafe during a committed swing. The weapon recovers on its
            // own clock, and a dash can still interrupt the slower stride.
            let stride =
                if leader.is_some_and(|p| matches!(p.action, super::ATTACK | super::MOVE | 20)) {
                    SPEED / 2
                } else if run {
                    SPEED * 5 / 4
                } else {
                    SPEED
                };
            scale(
                axes,
                match speed {
                    0 => stride / 2,
                    1 => stride,
                    _ => stride * 3 / 2,
                },
                127,
            )
        };
        m.moving = velocity != (0, 0);
        b.sweep(velocity, |p| room.passable(p));
        // One edge may arrive during a walk. Keep it briefly, never repeat
        // a held attack or make the guest wait inside its recovery callback.
        if press {
            m.strike = Some(self.now.saturating_add(14));
        }
        if m.strike.is_some_and(|end| self.now > end) {
            m.strike = None;
        }
        if !free {
            return 0;
        }
        if self.now >= self.attack_ready && m.strike.take().is_some() {
            return 1;
        }
        let dest = tile(b.pos);
        if dest == b.cell {
            m.refused = 0;
            return 0;
        }
        let (x, y) = b.cell;
        let (dx, dy) = (dest.0 - x, dest.1 - y);
        // An encounter, a follower, or a status can veto an apparently
        // walkable destination. Retire a refused projection, never teleport.
        if m.refused >= 3 || !room.passable(dest) {
            b.pos.0 = b.pos.0.clamp(x * TILE + UNIT, (x + 1) * TILE - UNIT);
            b.pos.1 = b.pos.1.clamp(y * TILE + UNIT, (y + 1) * TILE - UNIT);
            m.refused = 0;
            m.dash_left = 0;
            return 0;
        }
        m.refused += 1;
        let want = if dx != 0 && dy != 0 && (!room.ground((x + dx, y)) || !room.ground((x, y + dy)))
        {
            if room.passable((x + dx, y)) {
                (dx, 0)
            } else {
                (0, dy)
            }
        } else {
            (dx, dy)
        };
        heading(want).map_or(0, |dir| KEYS[usize::from(dir)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Body {
        Body {
            id: 51,
            cell: (5, 5),
            pos: center((5, 5)),
        }
    }

    #[test]
    fn a_dash_slides_along_a_wall_and_cannot_cut_a_corner() {
        let mut b = body();
        let delta = scale((UNIT, UNIT), DASH_SPEED, 1);
        for _ in 0..DASH_TIME {
            b.sweep(delta, |(x, _)| x <= 5);
        }
        assert_eq!(b.pixel().1, 160);
        assert!((137..=139).contains(&b.pixel().0));
        assert!(b.pos.0 + RADIUS < 6 * TILE);
        let mut b = body();
        for _ in 0..DASH_TIME {
            b.sweep(delta, |p| p != (5, 6) && p != (6, 5));
        }
        assert_eq!(tile(b.pos), b.cell);
        assert!(b.pos.0 + RADIUS < 6 * TILE && b.pos.1 + RADIUS < 6 * TILE);
    }

    #[test]
    fn direction_speed_and_fractional_contacts_do_not_depend_on_the_display() {
        assert_eq!(scale((127, 0), SPEED, 127), (SPEED, 0));
        let (x, y) = scale((127, 127), SPEED, 127);
        assert_eq!(x, y);
        assert!(((x * x + y * y).isqrt() - SPEED).abs() <= 2);
        let mut b = body();
        let v = scale((5, -17), SPEED, 127);
        for _ in 0..8 {
            b.sweep(v, |_| true);
        }
        assert_eq!(b.pixel(), (133, 130));
        for _ in 0..8 {
            b.sweep((-v.0, -v.1), |_| true);
        }
        assert_eq!(b.pos, center(b.cell));
        let mut m = Motion {
            projection: true,
            ..Motion::default()
        };
        m.bodies[0] = b;
        assert_eq!(m.pixel(0, 51), Some((132, 132)));
        assert_eq!(m.pixel(0, 52), None);
        assert_eq!(m.pixel(ACTORS, 51), None);
    }

    #[test]
    fn an_enemy_closes_a_gap_and_cannot_trap_a_retreating_leader() {
        let mut leader = body();
        let mut foe = Body {
            id: 52,
            cell: (4, 5),
            pos: center((4, 5)),
        };
        leader.pos.0 += 11 * UNIT;
        leader.pos.1 -= 5 * UNIT;
        for _ in 0..8 {
            foe.follow(foe.approach(leader), 320);
        }
        assert_eq!(foe.pixel(), (114, 127));
        assert_eq!(leader.pixel().0 - foe.pixel().0, 29);
        leader.sweep((-SPEED, 0), |(x, _)| x <= 5);
        assert_eq!(leader.pixel(), (141, 127));
    }
}
