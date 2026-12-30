//! Only the transfer and its immutable results are reachable off the engine
//! thread. Handles name sessions, never Java objects or native pointers.
use super::{BAD_ARGUMENT, MANAGED_EXCEPTION, NOT_OPEN, STORAGE, guarded};
use jni_sys::{JNIEnv, jcharArray, jclass, jint, jintArray, jlong};
use sky_art::{
    Manager,
    render::{Bundle, Forms, Portraits},
};
use sky_nds::{machine::Machine, video::presentation::DisplayList};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};

static OPEN: Mutex<BTreeMap<jlong, Weak<Manager>>> = Mutex::new(BTreeMap::new());

pub(super) struct Binding {
    handle: jlong,
    manager: Arc<Manager>,
    forms: Forms,
    seen: u64,
}

impl Binding {
    pub fn new(
        handle: jlong,
        root: &Path,
        machine: &Machine,
        stage: &mut DisplayList,
    ) -> (Self, Portraits) {
        let forms = Forms::from_machine(machine);
        let manager = Arc::new(Manager::new(root, forms.clone()));
        let mut seen = 0;
        let art = match manager.active(&mut seen) {
            Some(a) => Bundle::apply(a.bundle.as_ref(), &forms, a.faces, a.sprites, stage),
            None => Bundle::apply(None, &forms, 0, false, stage),
        };
        OPEN.lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(handle, Arc::downgrade(&manager));
        (
            Self {
                handle,
                manager,
                forms,
                seen,
            },
            art,
        )
    }

    pub fn refresh(&mut self, art: &mut Portraits, stage: &mut DisplayList) {
        if let Some(a) = self.manager.active(&mut self.seen) {
            *art = Bundle::apply(a.bundle.as_ref(), &self.forms, a.faces, a.sprites, stage);
        }
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        OPEN.lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.handle);
    }
}

fn lookup(handle: jlong) -> Result<Arc<Manager>, i32> {
    OPEN.lock()
        .map_err(|_| NOT_OPEN)?
        .get(&handle)
        .and_then(Weak::upgrade)
        .ok_or(NOT_OPEN)
}

#[cfg(target_os = "android")]
fn import(manager: &Manager, fd: jint) -> Result<(), i32> {
    use std::os::fd::BorrowedFd;
    if fd < 0 {
        return Err(BAD_ARGUMENT);
    }
    // SAFETY: PlayerPackSource owns the open ParcelFileDescriptor for this
    // synchronous call on its worker. Retain only an independently owned dup,
    // never the caller's fd, URI, Java reference or a pointer to the session.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    let owned = borrowed.try_clone_to_owned().map_err(|_| STORAGE)?;
    manager.install(owned.into());
    Ok(())
}

#[cfg(target_os = "windows")]
fn import(_: &Manager, _: jint) -> Result<(), i32> {
    // Windows JNI is a VM test harness. A POSIX fd is never a Win32 HANDLE.
    Err(BAD_ARGUMENT)
}

fn command(manager: &Manager, code: jint, arg: jint, chars: &mut [u16; 64]) -> Result<jint, i32> {
    match (code, arg) {
        (0, 0) => {}
        (1, 0) => return Ok(jint::from(!manager.start())),
        (2, fd) => import(manager, fd)?,
        (3, 0) => manager.pause(),
        (4, 0) => manager.resume(),
        (5, 0) => manager.cancel(),
        (6, 0..=2 | 4..=6) => {
            if !manager.apply((arg & 3) as u8, arg & 4 != 0) {
                return Err(STORAGE);
            }
        }
        (7, 0..) => {
            let Some(line) = manager.credit_line(arg as usize) else {
                return Ok(0);
            };
            let mut n = 0;
            for ch in line.encode_utf16() {
                *chars.get_mut(n).ok_or(BAD_ARGUMENT)? = ch;
                n += 1;
            }
            return Ok(n as jint);
        }
        _ => return Err(BAD_ARGUMENT),
    }
    Ok(0)
}

// SAFETY: PlayerActivity.visuals(long,int,int,int[],char[]) borrows its
// arrays and JNI table for this caller thread only. No array or JNIEnv is
// cached, and all VM writes copy bounded, initialized local buffers.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_visuals(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    code: jint,
    arg: jint,
    out: jintArray,
    text: jcharArray,
) -> jint {
    guarded(|| {
        if env.is_null() || out.is_null() || (code == 7 && text.is_null()) {
            return Err(BAD_ARGUMENT);
        }
        let manager = lookup(handle)?;
        // SAFETY: the VM lends its non-null, thread-local JNI function table.
        let table = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
        let exception = table.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
        let check = || {
            // SAFETY: ExceptionCheck is legal even with a pending exception.
            if unsafe { exception(env) } != 0 {
                Err(MANAGED_EXCEPTION)
            } else {
                Ok(())
            }
        };
        check()?;
        let len = table.GetArrayLength.ok_or(BAD_ARGUMENT)?;
        for (array, n) in [(out, 8), (text, 64)] {
            if !array.is_null() {
                // SAFETY: the declared signature guarantees live primitive arrays.
                let size = unsafe { len(env, array) };
                check()?;
                if size != n {
                    return Err(BAD_ARGUMENT);
                }
            }
        }
        let ints = table.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
        let put = table.SetCharArrayRegion.ok_or(BAD_ARGUMENT)?;
        let mut chars = [0u16; 64];
        let result = command(&manager, code, arg, &mut chars)?;
        let s = manager.snapshot();
        let data = [
            s.phase as jint,
            s.percent.into(),
            s.has_faces.into(),
            s.has_motions.into(),
            s.faces.into(),
            s.sprites.into(),
            s.credit_lines as jint,
            s.revision as jint,
        ];
        // SAFETY: eight initialized i32 values fit the checked Java int array.
        unsafe { ints(env, out, 0, 8, data.as_ptr()) };
        check()?;
        if code == 7 && result > 0 {
            // SAFETY: command never writes more than the verified 64 UTF-16 units.
            unsafe { put(env, text, 0, result, chars.as_ptr()) };
            check()?;
        }
        Ok(result)
    })
}

#[test]
fn rejects_stale_handles_before_touching_any_session() {
    assert!(matches!(lookup(0), Err(NOT_OPEN)));
    assert!(matches!(lookup(-1), Err(NOT_OPEN)));
}
