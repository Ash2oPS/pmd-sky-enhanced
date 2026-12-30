//! A last chance to leave a strike. The guest has already chosen the
//! target and rolled both accuracy checks, but has not applied the damage.
use super::{ATTACK, Clock, Hardware, MAIN, MOVE, Room, half, room};
use crate::{families::abilities::scene::Dungeon, memory::Memory};

// C2SP overlay 29, return from the second MoveHitCheck. The next comparison
// takes the normal miss path on zero, including the message and move cost.
pub(super) const CHECK: u32 = 0x0233_37d4;
const TILE: i32 = 24;
const RADIUS: i32 = 9;
type Point = (i32, i32);

pub(super) fn check(clock: &Clock, h: &Hardware, room: &Room<'_>, r: &mut [u32; 16]) {
    // Dispatch already verified the return site. Check the caller too.
    if room::resident(h, CHECK - 4) {
        resolve(&h.mem, h.cart.has_families(), room, r, |slot, id| {
            clock.pixel(slot, id)
        });
    }
}

fn resolve(
    mem: &Memory,
    families: bool,
    room: &Room<'_>,
    r: &mut [u32; 16],
    pixel: impl Fn(usize, u16) -> Option<Point>,
) -> Option<()> {
    if r[15] != CHECK || r[0] != 1 || !room.current(r[8]) {
        return None;
    }
    let scene = Dungeon::read(mem)?;
    let user = scene.actor(r[8])?;
    let target = scene.actor(r[7])?;
    let action = half(user.info, 0x4a);
    if r[4] != MAIN + room.action_offset(user.id.slot) as u32 - 0x4a
        || !matches!(action, 20 | MOVE | ATTACK)
        || !user.opposes(&target)
    {
        return None;
    }
    let (id, shape) = scene.attack(r[5])?;
    let reach = match shape {
        0..=2 | 8 => 1,
        4 | 9 => 2,
        5 if families && matches!(id, 413 | 415) => 4,
        5 => 10,
        // Room, floor, self, charging and special effects keep their rules.
        _ => return None,
    };
    if !user.in_line(&target, reach) {
        return None;
    }
    let on_floor = |&(x, y): &Point| (0..56 * TILE).contains(&x) && (0..32 * TILE).contains(&y);
    let from = pixel(user.id.slot, user.id.serial).filter(on_floor)?;
    let to = pixel(target.id.slot, target.id.serial).filter(on_floor)?;
    let delta = (to.0 - from.0, to.1 - from.1);
    // Native targeting already picked the side of a fan or a nearby attack.
    // A player's ordinary swing can turn with its target while strafing.
    let missed = if matches!(shape, 1 | 2) || (user.team && action == ATTACK) {
        delta.0.abs().max(delta.1.abs()) > TILE + RADIUS
    } else {
        let axis = (
            (i32::from(target.x) - i32::from(user.x)).signum(),
            (i32::from(target.y) - i32::from(user.y)).signum(),
        );
        outside_lane(delta, axis, i32::from(reach) * TILE)
    };
    if missed {
        r[0] = 0;
    }
    Some(())
}

// Project onto the committed line, with a round cap beyond the final tile.
// The squared norm is one or two, so diagonal lanes have the same width.
fn outside_lane((x, y): Point, (dx, dy): Point, length: i32) -> bool {
    let norm = dx * dx + dy * dy;
    let along = x * dx + y * dy;
    let across = x * dy - y * dx;
    let beyond = (along - length * norm).max(0);
    along <= 0 || across * across + beyond * beyond > RADIUS * RADIUS * norm
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boot::word, families::abilities::scene_fixture};

    #[test]
    fn a_partial_step_dodges_a_line_even_within_the_original_tile() {
        for axis in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let (dx, dy) = axis;
            let at = |a, b| (dx * a - dy * b, dy * a + dx * b);
            assert!(!outside_lane(at(24, 9), axis, 24));
            assert!(outside_lane(at(24, 10), axis, 24));
            assert!(!outside_lane(at(33, 0), axis, 24));
            assert!(outside_lane(at(33, 1), axis, 24));
            assert!(outside_lane(at(-2, 0), axis, 24));
        }
        assert!(!outside_lane((48, -48), (1, -1), 48));
        assert!(!outside_lane((42, -54), (1, -1), 48));
        assert!(outside_lane((41, -55), (1, -1), 48));
        assert!(outside_lane((55, -55), (1, -1), 48));
    }

    #[test]
    fn a_dodge_only_changes_a_confirmed_hit_and_never_its_cost_or_target() {
        let mut mem = scene_fixture();
        let scene = Dungeon::read(&mem).unwrap();
        let enemy = scene.at(4).unwrap().pointer;
        let hero = scene.at(0).unwrap().pointer;
        let base = (scene.address - MAIN) as usize;
        let info = base + 0x7f4 + 4 * 0x240;
        let slot = info + 0x124;
        let spec = (word(&mem.bytes, 0xaffb0) - MAIN) as usize + 154 * 26;
        mem.store::<4>(base + 0xc4, enemy);
        mem.store::<2>(info + 0x4a, u32::from(MOVE));
        mem.store::<2>(slot + 4, 154);
        mem.store::<1>(slot + 6, 12);
        let mut regs = [0; 16];
        regs[0] = 1;
        regs[4] = MAIN + info as u32;
        regs[5] = MAIN + slot as u32;
        regs[7] = hero;
        regs[8] = enemy;
        regs[15] = CHECK;
        let run = |mem: &Memory, mut r: [u32; 16], sideways: i32| {
            let room = Room::read(&mem.bytes).unwrap();
            resolve(mem, false, &room, &mut r, |slot, id| match (slot, id) {
                (4, 25) => Some((204, 204)),
                (0, 21) => Some((180, 204 + sideways)),
                _ => None,
            });
            r
        };
        let mut miss = regs;
        miss[0] = 0;
        assert_eq!(run(&mem, regs, 9), regs);
        assert_eq!(run(&mem, regs, 10), miss);
        assert_eq!(run(&mem, miss, 0), miss);
        assert_eq!(mem.bytes[slot + 6], 12);
        for index in [0, 4, 5, 7, 8, 15] {
            let mut unrelated = regs;
            unrelated[index] ^= 4;
            assert_eq!(run(&mem, unrelated, 10), unrelated);
        }
        for shape in [0x30, 0x60, 0x73, 0xf0] {
            mem.store::<1>(spec + 4, shape);
            assert_eq!(run(&mem, regs, 100), regs);
        }
        for shape in [0x10, 0x20] {
            mem.store::<1>(spec + 4, shape);
            assert_eq!(run(&mem, regs, 20), regs);
            assert_eq!(run(&mem, regs, 34), miss);
        }
        mem.store::<1>(spec + 4, 0);
        let mut swing = regs;
        swing[4] = MAIN + (base + 0x7f4) as u32;
        swing[5] = swing[4] + 0x124;
        swing.swap(7, 8);
        mem.store::<4>(base + 0xc4, hero);
        mem.store::<2>(base + 0x7f4 + 0x4a, u32::from(ATTACK));
        assert_eq!(run(&mem, swing, 15), swing, "strafe within reach");
        assert_eq!(run(&mem, swing, 34)[0], 0);
        mem.store::<4>(base + 0xc4, enemy);
        mem.store::<2>((hero - MAIN) as usize + 0x26, 22);
        assert_eq!(run(&mem, regs, 10), regs, "different spawn");
    }
}
