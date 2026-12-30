//! Motion, trigger inputs and the separately cached upper-screen overlay.
use super::{
    BAD_ARGUMENT, ENGINE, JNIEnv, MANAGED_EXCEPTION, Machine, guarded, jclass, jint, jintArray,
    jlong, player,
};
use sky_nds::{
    machine::shortcuts::{Gesture, Layer, Layout, Shortcuts},
    video::diamond::Mode,
};

pub const ENABLE: jint = 16;
pub const RESERVE: jint = 32;
pub const REALTIME: jint = 64;
// Alongside the presentation flags, only for live frames. Signed X/Y
// bytes use screen coordinates. Keep the low byte and all DS keys intact.
const DASH: jint = 1 << 24;
pub const MOTION: jint = 0xffff << 8 | DASH;
const HELD: jint = 1 << 12;
const PRESS: jint = 1 << 13;
const CANCEL: jint = 1 << 17;
const SLOT: jint = 14;
const DIRTY: jint = 1 << 3;
const DUNGEON: jint = 1 << 4;

pub struct Controls {
    pub moves: Shortcuts,
    pub live_dungeon: bool,
    layer: Layer,
}

impl Controls {
    pub fn new(m: &Machine) -> Self {
        Self {
            moves: Shortcuts::new(m),
            live_dungeon: false,
            layer: Layer::default(),
        }
    }
}

pub fn valid(keys: jint, flags: jint) -> bool {
    if flags & MOTION != 0 {
        let (x, y, _) = motion(flags);
        // Signed bytes rounded independently can exceed radius 127 by
        // less than one unit. Reject out-of-range or overdriven vectors.
        if flags & REALTIME == 0 || i32::from(x).pow(2) + i32::from(y).pow(2) >= 128 * 128 {
            return false;
        }
    }
    if flags & ENABLE == 0 {
        return flags & (RESERVE | REALTIME) == 0 && (0..4096).contains(&keys);
    }
    // A native DS presentation has no alternate command list. Only an
    // explicit live session also accepts its tactical trigger in this mode.
    if flags & 3 != 3 && (flags & 3 != 0 || flags & REALTIME == 0) {
        return false;
    }
    (0..1 << 18).contains(&keys)
        && ((keys >> SLOT) & 7) <= 4
        && (keys & CANCEL == 0 || keys >> 12 == CANCEL >> 12)
}

pub fn motion(flags: jint) -> (i8, i8, bool) {
    ((flags >> 8) as i8, (flags >> 16) as i8, flags & DASH != 0)
}

pub fn gesture(keys: jint) -> Gesture {
    Gesture {
        held: keys & HELD != 0,
        pressed: keys & PRESS != 0,
        slot: (((keys >> SLOT) & 7) as u8).checked_sub(1),
        cancelled: keys & CANCEL != 0,
    }
}

// SAFETY: PlayerActivity.moves borrows the engine thread's live table and its
// local int[] for this call only. The view and producer synchronize publication.
// A changed image is copied before returning the presentation mode.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_moves(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    pixels: jintArray,
    refresh: jint,
) -> jint {
    guarded(|| {
        if env.is_null() || pixels.is_null() || !matches!(refresh, 0 | 1) {
            return Err(BAD_ARGUMENT);
        }
        player(handle, |p| {
            let status = if p.quick.live_dungeon { DUNGEON } else { 0 };
            let Some(view) = p.quick.moves.overlay() else {
                return Ok(status);
            };
            let layer = &mut p.quick.layer;
            let previous = layer.revision;
            if !layer.update(&p.machine, view.display, Layout::Thor) {
                p.quick.moves.cancel();
                return Ok(status);
            }
            let mut mode = match view.display.mode {
                Mode::Hint => 1,
                Mode::Open => 2,
                Mode::Selected(_) => 3,
                Mode::Refused(_) => 4,
            };
            if refresh != 0 || previous != layer.revision {
                let data = layer.pixels();
                let count = jint::try_from(data.len()).map_err(|_| ENGINE)?;
                // SAFETY: the VM owns this table for the duration of this native call.
                let t = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
                let ex = t.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
                let len = t.GetArrayLength.ok_or(BAD_ARGUMENT)?;
                let copy = t.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
                let check = || {
                    // SAFETY: exception polling is allowed during a pending exception.
                    if unsafe { ex(env) } == 0 {
                        Ok(())
                    } else {
                        Err(MANAGED_EXCEPTION)
                    }
                };
                check()?;
                // SAFETY: the static Java signature and null check establish a live int[].
                let capacity = unsafe { len(env, pixels) };
                check()?;
                if capacity != count {
                    return Err(BAD_ARGUMENT);
                }
                // SAFETY: each ARGB word is 32 bits and aligned like jint. No
                // reference is retained and both slices have exactly count elements.
                unsafe { copy(env, pixels, 0, count, data.as_ptr().cast()) };
                check()?;
                mode |= DIRTY;
            }
            Ok(mode | status)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analog_axes_and_dash_require_live_mode_and_keep_the_move_word() {
        let axes = (0xa6 << 8) | (0x5a << 16) | DASH;
        let keys = PRESS | HELD | (2 << SLOT) | 16;
        assert_eq!(motion(axes), (-90, 90, true));
        assert_eq!(motion(ENABLE | REALTIME | 3), (0, 0, false));
        assert!(!valid(keys, ENABLE | 3 | axes));
        for layout in [0, 3] {
            let flags = ENABLE | REALTIME | layout;
            assert!(valid(keys, flags | axes));
            assert!(valid(keys, flags | 0x8100));
            assert!(!valid(keys, flags | 0x7f7f00));
            assert!(!valid(keys, flags | 0x8000));
            assert!(!valid(keys, flags | 0x800000));
            assert_eq!(gesture(keys).slot, Some(1));
        }
    }

    #[test]
    fn move_words_require_explicit_gameplay_and_valid_edges() {
        assert!(valid(4095, 0));
        assert!(!valid(0, RESERVE));
        assert!(!valid(0, REALTIME));
        assert!(!valid(0, ENABLE));
        assert!(!valid(0, ENABLE | REALTIME | 1));
        assert!(!valid(0, ENABLE | REALTIME | 2));
        assert!(valid(0, ENABLE | REALTIME));
        assert!(valid(PRESS | HELD, ENABLE | REALTIME | RESERVE));
        assert!(valid(PRESS | HELD, 3 | ENABLE | REALTIME | RESERVE));
        for n in 1..=4 {
            let keys = HELD | PRESS | (n << SLOT) | 4;
            assert!(!valid(keys, 3));
            assert!(valid(keys, 3 | ENABLE));
            assert_eq!(gesture(keys).slot, Some(n as u8 - 1));
        }
        for word in [-1, 5 << SLOT, 1 << 18, CANCEL | HELD] {
            assert!(!valid(word, 3 | ENABLE));
        }
        assert!(gesture(CANCEL).cancelled);
        assert!(valid(CANCEL | 1, 3 | ENABLE));
        assert!(valid(CANCEL | 1, REALTIME | ENABLE));
    }
}
