//! One menu per engine thread. Browsing borrows a fresh, unstepped machine.
//! Only a positive Play result turns the handle into a clocked game session.
use super::{
    BAD_ARGUMENT, ENGINE, MANAGED_EXCEPTION, NOT_OPEN, SESSION, Session, guarded, open_at, player,
    read_string, start,
};
use jni_sys::{JNIEnv, jboolean, jclass, jint, jintArray, jlong, jstring};
use sky_nds::machine::Machine;
use sky_nds::selection::{
    BOTTOM_WIDTH, HEIGHT, Input, Menu, Outcome, SLEEP_HEIGHT, SLEEP_Y, SMILE_DELAY_MS, SMILE_WORDS,
    TOP_WIDTH as WIDTH, Update, UpdateCommand, UpdateState, notice,
};
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};

const TOP: usize = WIDTH * HEIGHT;
const BOTTOM: usize = BOTTOM_WIDTH * HEIGHT;
// Header: label length (-1 outside editing), 24 scalars, two durations in
// milliseconds and a flag indicating an appended alternate sleeping pose,
// then smile delay, x, y, width, height and a flag for new portrait data.
const LABEL: usize = 25;
const FACES: usize = LABEL + 3;
const HOME: usize = FACES + 6;
const HEADER: usize = HOME + 4;
const SLEEP: usize = BOTTOM_WIDTH * SLEEP_HEIGHT;
const CAPACITY: usize = HEADER + TOP + BOTTOM + SLEEP + SMILE_WORDS;
const _: () = assert!(SLEEP_Y == 196 && SLEEP_HEIGHT == 393);
const _: () = assert!(1 + 224 * 13 + notice::TOTAL <= CAPACITY);

/// Only interactive frames request the three trailing presentation words.
pub(super) const NOTICE: jint = 128;

pub(super) struct Selector {
    pub(super) handle: jlong,
    root: PathBuf,
    machine: Machine,
    menu: Menu,
    frame: Vec<u32>,
    sleep_revision: u64,
    portrait_revision: u64,
}

impl Selector {
    pub(super) fn new(handle: jlong, root: &Path, machine: Machine) -> Self {
        Self {
            handle,
            root: root.into(),
            menu: sky_art::render::player_menu(root, &machine),
            machine,
            frame: vec![0; CAPACITY],
            sleep_revision: 0,
            portrait_revision: 0,
        }
    }

    fn draw(&mut self, single: bool, offset: i32) -> Result<&[u32], i32> {
        let (header, pixels) = self.frame.split_at_mut(HEADER);
        let (top, rest) = pixels.split_at_mut(TOP);
        let (bottom, poses) = rest.split_at_mut(if single { 0 } else { BOTTOM });
        if !self.menu.draw(&self.machine, single, offset, top, bottom) {
            return Err(ENGINE);
        }
        header.fill(0);
        header[HOME] = u32::from(self.menu.in_options()) + u32::from(self.menu.in_update());
        header[HOME + 1] = match self.menu.take_update_command() {
            None => 0,
            Some(UpdateCommand::Check) => 1,
            Some(UpdateCommand::Download) => 2,
            Some(UpdateCommand::Pause) => 3,
            Some(UpdateCommand::Install) => 4,
        };
        if let Some((index, direction)) = self.menu.take_setting() {
            header[HOME + 2] = index as u32 + 1;
            header[HOME + 3] = direction as u32;
        }
        header[0] = u32::MAX;
        if let Some(label) = self.menu.editing() {
            for (dest, ch) in header[1..LABEL].iter_mut().zip(label.chars()) {
                *dest = u32::from(ch);
            }
            header[0] = label.chars().count().min(LABEL - 1) as u32;
        }
        // The JVM keeps an immutable Bitmap for the second pose. Send it
        // only on first appearance or a change of scene. No JNI per tick.
        let mut length = HEADER + TOP + bottom.len();
        let revision = self.menu.sleep_revision();
        if revision != 0
            && let Some(times) = self.menu.sleep_ms()
            && times.iter().all(|&ms| ms > 0 && ms <= jint::MAX as u32)
            && (revision == self.sleep_revision || self.menu.draw_sleep(1, &mut poses[..SLEEP]))
        {
            header[LABEL..LABEL + 2].copy_from_slice(&times);
            if revision != self.sleep_revision {
                header[LABEL + 2] = 1;
                length += SLEEP;
            }
            self.sleep_revision = revision;
        } else {
            self.sleep_revision = 0;
        }
        // The selected portraits appear on the primary display, including
        // in single-screen mode. Append them after any newly sent sleep pose.
        if let Some(face) = self.menu.smile() {
            header[FACES..FACES + 5].copy_from_slice(&[
                SMILE_DELAY_MS,
                face.x as u32,
                face.y as u32,
                face.width as u32,
                face.height as u32,
            ]);
            if self.portrait_revision != face.revision {
                header[FACES + 5] = 1;
                let at = usize::from(header[LABEL + 2] != 0) * SLEEP;
                poses[at..at + face.pixels.len()].copy_from_slice(face.pixels);
                length += face.pixels.len();
            }
            self.portrait_revision = face.revision;
        } else {
            self.portrait_revision = 0;
        }
        Ok(&self.frame[..length])
    }

    fn input(
        &self,
        code: jint,
        a: jint,
        b: jint,
        name: Option<String>,
    ) -> Result<Option<Input>, i32> {
        // Keep the command numbers in sync with PlayerSaves. Never transmute a
        // Java integer into a Rust enum. Only a text action may carry a name.
        if name.is_some() && code != 10 && code != 12 {
            return Err(BAD_ARGUMENT);
        }
        Ok(Some(match code {
            0 => return Ok(None), // redraw only, e.g. after a display change
            1 => Input::Up,
            2 => Input::Down,
            3 => Input::Left,
            4 => Input::Right,
            5 => Input::Confirm,
            6 => Input::Back,
            7 => Input::Manage,
            8 => Input::New,
            9 => Input::Details,
            10 => {
                // Both corners of the entire gesture must hit the same button.
                // All active zones are rectangles in the last rendered view.
                let (x, y) = point(a)?;
                let (x2, y2) = point(b)?;
                let first = self.menu.target(x, y);
                if first.is_none() || first != self.menu.target(x2, y2) {
                    return Ok(None);
                }
                if self.menu.rename_at(x, y) {
                    Input::Rename(name.ok_or(BAD_ARGUMENT)?)
                } else {
                    Input::Tap { x, y }
                }
            }
            11 if (-3..=3).contains(&a) && a != 0 => Input::Scroll(a),
            12 => Input::Rename(name.ok_or(BAD_ARGUMENT)?),
            13 => Input::Refresh,
            14 => Input::Options,
            _ => return Err(BAD_ARGUMENT),
        }))
    }
}

fn home_snapshot(status: jint, text: &str) -> Result<(Update, [String; 5]), i32> {
    use UpdateState::*;
    let states = [
        Checking,
        Current,
        Offline,
        Available,
        Downloading,
        Paused,
        Interrupted,
        Verifying,
        Ready,
        Failed,
    ];
    let status = usize::try_from(status).map_err(|_| BAD_ARGUMENT)?;
    let state = *states.get(status / 101).ok_or(BAD_ARGUMENT)?;
    let mut fields = text.split('\n');
    let mut next = || fields.next().map(str::to_owned).ok_or(BAD_ARGUMENT);
    let update = Update {
        current: next()?,
        version: next()?,
        notes: [next()?, next()?],
        state,
        percent: (status % 101) as u8,
    };
    let values = [next()?, next()?, next()?, next()?, next()?];
    if fields.next().is_some() {
        return Err(BAD_ARGUMENT);
    }
    Ok((update, values))
}

// SAFETY: the calling engine thread lends the VM table and a local Java
// String only for this call. No Java object survives the bounded UTF-16 copy.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_home(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    status: jint,
    text: jstring,
) -> jint {
    guarded(|| {
        // SAFETY: the Java signature supplies a live, thread-local String.
        let text = unsafe { read_string(env, text, false) }?;
        let (snapshot, values) = home_snapshot(status, &text)?;
        SESSION.with(|s| {
            let mut slot = s.try_borrow_mut().map_err(|_| NOT_OPEN)?;
            let Some(Session::Selecting(p)) = slot.as_mut() else {
                return Err(NOT_OPEN);
            };
            if handle != p.handle {
                return Err(NOT_OPEN);
            }
            p.menu.set_update(snapshot);
            p.menu.set_options(values);
            Ok(0)
        })
    })
}

#[test]
fn menu_snapshot_rejects_bad_states_and_extra_lines() {
    let fields = "0.1.0\n0.1.1\nUn\nDeux\nOriginal\nDS\n60 Hz\nNon\nTour par tour";
    let (release, options) = home_snapshot(4 * 101 + 62, fields).unwrap();
    assert_eq!(release.state, UpdateState::Downloading);
    assert_eq!(release.percent, 62);
    assert_eq!(options[4], "Tour par tour");
    assert!(home_snapshot(-1, fields).is_err());
    assert!(home_snapshot(1010, fields).is_err());
    assert!(home_snapshot(0, "0.1.0").is_err());
    assert!(home_snapshot(0, &format!("{fields}\n")).is_err());
}

fn point(at: jint) -> Result<(u32, u32), i32> {
    if !(0..TOP as jint).contains(&at) {
        return Err(BAD_ARGUMENT);
    }
    Ok((at as u32 % WIDTH as u32, at as u32 / WIDTH as u32))
}

// SAFETY: PlayerActivity.openMenu(String, int) supplies a VM table and a
// non-retained local string valid only for this call on the engine thread.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_openMenu(
    env: *mut JNIEnv,
    _: jclass,
    root: jstring,
    profile: jint,
) -> jlong {
    let result = catch_unwind(|| {
        // SAFETY: the Java caller lends its local string synchronously.
        let path = unsafe { read_string(env, root, false) }?;
        open_at(Path::new(&path), profile, true)
    });
    result.ok().and_then(Result::ok).unwrap_or(0)
}

// SAFETY: PlayerActivity.choose lends an exclusive int[] and an optional
// String from the engine thread. Its VM table and local references live for
// this call only. All capacities are checked before any menu side effect.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_choose(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    code: jint,
    a: jint,
    b: jint,
    label: jstring,
    single: jboolean,
    offset: jint,
    pixels: jintArray,
) -> jint {
    guarded(|| {
        if env.is_null() || pixels.is_null() || single > 1 || !(-1440..=1440).contains(&offset) {
            return Err(BAD_ARGUMENT);
        }
        // SAFETY: the VM table and calling thread are fixed for the call.
        let table = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
        let exception = table.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
        let len = table.GetArrayLength.ok_or(BAD_ARGUMENT)?;
        let put = table.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
        let check = || {
            // SAFETY: ExceptionCheck remains legal with a pending exception.
            if unsafe { exception(env) } != 0 {
                return Err(MANAGED_EXCEPTION);
            }
            Ok(())
        };
        check()?;
        // SAFETY: the static Java signature supplies a live, non-null int[].
        let capacity = unsafe { len(env, pixels) };
        check()?;
        if capacity != CAPACITY as jint {
            return Err(BAD_ARGUMENT);
        }
        let name = if label.is_null() {
            None
        } else {
            // SAFETY: only the owned text survives this synchronous conversion.
            Some(unsafe { read_string(env, label, true) }?)
        };
        SESSION.with(|s| {
            let mut slot = s.try_borrow_mut().map_err(|_| NOT_OPEN)?;
            let Some(Session::Selecting(p)) = slot.as_mut() else {
                return Err(NOT_OPEN);
            };
            if handle != p.handle {
                return Err(NOT_OPEN);
            }
            if let Some(input) = p.input(code, a, b, name)? {
                match p.menu.handle(input, &mut p.machine) {
                    Outcome::Stay => {}
                    Outcome::Quit => {
                        *slot = None;
                        return Ok(2);
                    }
                    Outcome::Play(store) => {
                        // The native DS display never requests a transcript.
                        // Reuse the retiring UI buffer for the verified font
                        // and the three fixed status images, even in DS mode.
                        let rows = p.menu.font_rows().map_or(&[][..], |v| v.as_slice());
                        p.frame[0] = rows.len() as u32;
                        for (to, &from) in p.frame[1..].iter_mut().zip(rows) {
                            *to = u32::from(from);
                        }
                        let mut length = 1 + rows.len();
                        if let Some(font) = p.menu.font_rows() {
                            let end = length + notice::TOTAL;
                            if !notice::paint(font, &mut p.frame[length..end]) {
                                return Err(ENGINE);
                            }
                            length = end;
                        }
                        // SAFETY: the live local array has CAPACITY elements
                        // and the u32 prefix fits by the compile-time bound.
                        // This engine thread retains no VM reference.
                        unsafe { put(env, pixels, 0, length as jint, p.frame.as_ptr().cast()) };
                        check()?;
                        let Some(Session::Selecting(p)) = slot.take() else {
                            return Err(NOT_OPEN);
                        };
                        *slot = Some(start(handle, &p.root, p.machine, store));
                        return Ok(1);
                    }
                }
            } else if code != 0 {
                return Ok(3); // no hit
            }
            let data = p.draw(single != 0, offset)?;
            // SAFETY: the live, aligned u32 slice has the jint layout and is
            // bounded by CAPACITY. The VM copies it before returning.
            unsafe { put(env, pixels, 0, data.len() as jint, data.as_ptr().cast()) };
            check()?;
            Ok(0)
        })
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_atMenu(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
) -> jint {
    guarded(|| player(handle, |p| Ok(jint::from(p.machine.at_main_menu()))))
}

#[test]
fn top_screen_has_exclusive_pixel_bounds() {
    assert_eq!(point(0), Ok((0, 0)));
    assert_eq!(point(1920), Ok((0, 1)));
    assert_eq!(point(TOP as jint - 1), Ok((1919, 1079)));
    for outside in [-1, TOP as jint, jint::MAX] {
        assert_eq!(point(outside), Err(BAD_ARGUMENT));
    }
}

#[test]
#[ignore = "requires a disposable imported C2SP root with one original main generation"]
fn normal_player_opens_the_existing_party_with_all_extra_forms() {
    use super::{
        Java_org_skyfoundation_player_PlayerActivity_close as close, NativeStore, cartridge,
    };
    use std::{env, ptr::null_mut};

    // The host JNI fixture contains an imported cartridge and a verified
    // first save. Never open a personal application directory in this test.
    let root = PathBuf::from(env::var_os("SKY_ANDROID_TEST_ROOT").expect("missing test root"))
        .canonicalize()
        .unwrap();
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .canonicalize()
        .unwrap();
    assert!(root.starts_with(target));
    let source = cartridge::load(&root, false).unwrap();
    assert!(!source.has_families());
    let id = source.fingerprint;
    let expected = {
        let mut machine = Machine::new(source);
        let store = NativeStore::selected(&root, &mut machine).unwrap();
        assert_eq!(store.generation(), 1);
        machine.save().to_vec()
    };

    let check = |machine: &Machine, store: &NativeStore| {
        assert!(machine.has_families() && machine.fingerprint() == id);
        assert_eq!(store.generation(), 1);
        assert!(machine.save() == expected);
        let numbers = [
            722, 723, 724, 653, 654, 655, 656, 657, 658, 744, 745, 745, 745, 570, 571,
        ];
        for (primary, national) in (537..=551).zip(numbers) {
            for kind in [primary, primary + 600] {
                let form = machine.art_identity(kind).unwrap();
                assert_eq!((form.national, form.primary), (national, primary));
            }
        }
    };
    let handle = open_at(&root, 1, true).unwrap();
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let Some(Session::Selecting(p)) = slot.as_mut() else {
            panic!("missing selector")
        };
        assert_eq!(p.handle, handle);
        assert!(p.root == root);
        p.draw(false, 0).unwrap();
        let Outcome::Play(store) = p.menu.handle(Input::Confirm, &mut p.machine) else {
            panic!("existing playthrough unavailable")
        };
        check(&p.machine, &store);
    });
    close(null_mut(), null_mut(), handle);

    let handle = open_at(&root, 1, false).unwrap();
    player(handle, |p| {
        check(&p.machine, &p.store);
        Ok(())
    })
    .unwrap();
    close(null_mut(), null_mut(), handle);
    assert!(cartridge::load(&root, false).unwrap().fingerprint == id);
}
