//! The creating Java engine thread owns the entire session. A handle is an
//! opaque generation, never a pointer. No thread may dereference a Java object
//! outside the native method that received it.
#![cfg(target_os = "android")]
use jni_sys::{JNIEnv, jclass, jint, jintArray, jlong, jshortArray, jstring};
use sky_nds::{HEIGHT, WIDTH, boot::Cartridge, machine::Machine, storage::NativeStore};
use std::cell::RefCell;
use std::io::Read;
use std::panic::catch_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};

const PANEL: jint = (WIDTH * HEIGHT) as jint;
const AUDIO: jint = 2048;
const BAD_ARGUMENT: i32 = -1;
const NOT_OPEN: i32 = -2;
const MANAGED_EXCEPTION: i32 = -3;
const STORAGE: i32 = -4;
const ENGINE: i32 = -5;
const PANIC: i32 = -6;
struct Player {
    machine: Machine,
    store: NativeStore,
    handle: jlong,
}
thread_local! {
    static SESSION: RefCell<Option<Box<Player>>>=const {RefCell::new(None)};
}
static NEXT: AtomicI64 = AtomicI64::new(1);

fn open_at(root: &Path) -> Result<jlong, i32> {
    if !root.is_absolute() || !root.is_dir() {
        return Err(BAD_ARGUMENT);
    }
    if SESSION.with(|s| s.borrow().is_some()) {
        return Err(NOT_OPEN);
    }
    let mut digest = String::new();
    let mut input = std::fs::File::open(root.join("game.sha256"))
        .map_err(|_| STORAGE)?
        .take(67);
    input.read_to_string(&mut digest).map_err(|_| STORAGE)?;
    if digest.len() > 66 {
        return Err(BAD_ARGUMENT);
    }
    let game = Cartridge::open(&root.join("game.nds"), digest.trim()).map_err(|_| ENGINE)?;
    let mut machine = Machine::new(game);
    let store = NativeStore::selected(root, &mut machine).map_err(|_| STORAGE)?;
    let handle = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
        .map_err(|_| NOT_OPEN)?;
    SESSION.with(|s| {
        *s.borrow_mut() = Some(Box::new(Player {
            machine,
            store,
            handle,
        }))
    });
    Ok(handle)
}

fn player<T>(id: jlong, f: impl FnOnce(&mut Player) -> Result<T, i32>) -> Result<T, i32> {
    SESSION.with(|s| {
        let mut slot = s.try_borrow_mut().map_err(|_| NOT_OPEN)?;
        let game = slot.as_mut().filter(|v| v.handle == id).ok_or(NOT_OPEN)?;
        f(game)
    })
}
fn guarded(f: impl FnOnce() -> Result<jint, i32> + std::panic::UnwindSafe) -> jint {
    match catch_unwind(f) {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => e,
        Err(_) => PANIC,
    }
}

// SAFETY: Only PlayerActivity.open(String) calls this symbol. The VM lends
// env and this local reference to this thread for the duration of this call.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_open(
    env: *mut JNIEnv,
    _: jclass,
    root: jstring,
) -> jlong {
    let result = catch_unwind(|| {
        if root.is_null() || env.is_null() {
            return Err(BAD_ARGUMENT);
        }
        // SAFETY: VM supplies a live JNI table. Check every fallible call.
        let table = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
        let exception = table.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
        // SAFETY: No other call may proceed with a pending exception.
        let check = || {
            if unsafe { exception(env) } != 0 {
                Err(MANAGED_EXCEPTION)
            } else {
                Ok(())
            }
        };
        check()?;
        // SAFETY: root is a non-null String according to the native signature.
        let n = unsafe { table.GetStringLength.ok_or(BAD_ARGUMENT)?(env, root) };
        check()?;
        if !(1..=1024).contains(&n) {
            return Err(BAD_ARGUMENT);
        }
        let mut chars = [0u16; 1024];
        // SAFETY: n UTF-16 code units fit the initialized local array.
        unsafe { table.GetStringRegion.ok_or(BAD_ARGUMENT)?(env, root, 0, n, chars.as_mut_ptr()) };
        check()?;
        let path = String::from_utf16(&chars[..n as usize]).map_err(|_| BAD_ARGUMENT)?;
        open_at(Path::new(&path))
    });
    result.ok().and_then(Result::ok).unwrap_or(0)
}

// SAFETY: Same thread and static signature as PlayerActivity.frame. Java
// retains exclusive use of both arrays until synchronous native writes finish.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_frame(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    keys: jint,
    x: jint,
    y: jint,
    pixels: jintArray,
    samples: jshortArray,
) -> jint {
    guarded(|| {
        if env.is_null() || pixels.is_null() || samples.is_null() || !(0..4096).contains(&keys) {
            return Err(BAD_ARGUMENT);
        }
        let point = match (x, y) {
            (-1, -1) => None,
            (0..=255, 0..=191) => Some((x as u8, y as u8)),
            _ => return Err(BAD_ARGUMENT),
        };
        // SAFETY: The caller lends a valid VM table to this thread.
        let t = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
        let ex = t.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
        // SAFETY: ExceptionCheck remains legal during exception propagation.
        let check = || {
            if unsafe { ex(env) } != 0 {
                Err(MANAGED_EXCEPTION)
            } else {
                Ok(())
            }
        };
        check()?;
        let len = t.GetArrayLength.ok_or(BAD_ARGUMENT)?;
        // SAFETY: Local int[] and short[] are non-null by contract and check.
        let visual = unsafe { len(env, pixels) };
        check()?;
        // SAFETY: As above. No managed reference is cached by Rust.
        let audio = unsafe { len(env, samples) };
        check()?;
        if visual != 2 * PANEL || audio != AUDIO {
            return Err(BAD_ARGUMENT);
        }
        let image = t.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
        let pcm = t.SetShortArrayRegion.ok_or(BAD_ARGUMENT)?;
        player(handle, |p| {
            p.machine
                .frame(keys as u16, point, true)
                .map_err(|_| ENGINE)?;
            p.store.after_frame(&p.machine).map_err(|_| STORAGE)?;
            let (top, bottom) = p.machine.screens();
            let stereo = p.machine.samples();
            if top.len() != PANEL as usize
                || bottom.len() != PANEL as usize
                || stereo.len() > AUDIO as usize
                || !stereo.len().is_multiple_of(2)
            {
                return Err(ENGINE);
            }
            for (at, panel) in [(0, top), (PANEL, bottom)] {
                // SAFETY: ARGB u32 and jint have identical width/alignment.
                // JNI copies exactly PANEL live elements into a checked region.
                unsafe { image(env, pixels, at, PANEL, panel.as_ptr().cast()) };
                check()?;
            }
            // SAFETY: Signed 16-bit LR pairs remain alive for the entire call.
            unsafe { pcm(env, samples, 0, stereo.len() as jint, stereo.as_ptr()) };
            check()?;
            Ok((stereo.len() / 2) as jint)
        })
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_flush(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
) -> jint {
    guarded(|| {
        player(handle, |p| {
            p.store.flush(&p.machine).map(|_| 0).map_err(|_| STORAGE)
        })
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_close(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
) {
    let _ = catch_unwind(|| {
        SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            if slot.as_ref().is_some_and(|p| p.handle == handle)
                && let Some(mut p) = slot.take()
            {
                let _ = p.store.flush(&p.machine);
            }
        })
    });
}
