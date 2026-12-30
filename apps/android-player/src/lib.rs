//! The creating Java engine thread owns the entire session. A handle is an
//! opaque generation, never a pointer. No thread may dereference a Java object
//! outside the native method that received it.
#![cfg(any(target_os = "android", target_os = "windows"))]
mod cartridge;
mod library;
mod motions;
mod packet;
mod portraits;
mod quick;
#[cfg(test)]
mod recruits;
mod saves;
use jni_sys::{JNIEnv, jboolean, jclass, jint, jintArray, jlong, jshortArray, jstring};
use sky_nds::pacing::Pacer;
use sky_nds::video::presentation::{
    Action, DisplayList, Drawing, DungeonArt, MAP_HEIGHT, MAP_WIDTH, MAX_PIXELS, Surface,
};
use sky_nds::{HEIGHT, WIDTH, boot::Cartridge, machine::Machine, storage::NativeStore};
use std::cell::RefCell;
use std::panic::catch_unwind;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};

const PANEL: jint = (WIDTH * HEIGHT) as jint;
const AUDIO: jint = 2048;
const RELIEF: jint = 4;
const LOWER_MAP: jint = 8;
const BAD_ARGUMENT: i32 = -1;
const NOT_OPEN: i32 = -2;
const MANAGED_EXCEPTION: i32 = -3;
const STORAGE: i32 = -4;
const ENGINE: i32 = -5;
const PANIC: i32 = -6;
struct Costumes {
    forms: library::Forms,
    motions: motions::Motions,
}

impl DungeonArt for Costumes {
    fn drawing(&self, a: Action) -> Option<Drawing<'_>> {
        let p = self.motions.pose(
            self.forms.actor(a.kind, a.member)?,
            motions::Request {
                animation: a.animation,
                direction: a.direction,
                frame: a.frame,
                frames: a.frames,
                elapsed: a.elapsed,
                duration: a.duration,
            },
        )?;
        Some(Drawing {
            width: p.width,
            height: p.height,
            anchor_x: p.anchor_x,
            anchor_y: p.anchor_y,
            pixels: p.pixels,
        })
    }
}
struct Player {
    machine: Machine,
    store: NativeStore,
    handle: jlong,
    pacer: Pacer,
    lost: u64,
    stage: DisplayList,
    packet: packet::Packet,
    art: portraits::Portraits,
    quick: quick::Controls,
}
enum Session {
    Selecting(Box<saves::Selector>),
    Playing(Box<Player>),
}
impl Session {
    fn handle(&self) -> jlong {
        match self {
            Self::Selecting(s) => s.handle,
            Self::Playing(p) => p.handle,
        }
    }
}
thread_local! {
    static SESSION: RefCell<Option<Session>> = const {RefCell::new(None)};
}
static NEXT: AtomicI64 = AtomicI64::new(1);

fn audio_profile(profile: jint) -> Result<sky_nds::sound::AudioProfile, i32> {
    use sky_nds::sound::AudioProfile;
    match profile {
        0 => Ok(AudioProfile::Original),
        1 => Ok(AudioProfile::Enhanced),
        2 => Ok(AudioProfile::EnhancedPlus),
        _ => Err(BAD_ARGUMENT),
    }
}

fn dungeon_art(
    root: &Path,
    mut forms: library::Forms,
    stage: &mut DisplayList,
) -> portraits::Portraits {
    forms.load_preview(root);
    let faces = library::Faces::open(root, &forms);
    let motions = motions::Motions::open(root, &forms);
    // Both consumers share a single, all-or-nothing selection. An incomplete
    // pair must not change the party panel or hide unrelated stock artwork.
    if !forms.team.iter().flatten().all(|&id| {
        faces.as_ref().is_some_and(|f| f.has_neutral(id))
            && motions.as_ref().is_some_and(|m| m.covers_team_form(id))
    }) {
        forms.team = [None; 4];
    }
    let drawings = motions.map(|motions| {
        Box::new(Costumes {
            forms: forms.clone(),
            motions,
        }) as Box<dyn DungeonArt>
    });
    stage.dungeon_lighting(true, drawings);
    portraits::Portraits::new(forms, faces)
}

fn open_at(root: &Path, profile: jint, select: bool) -> Result<jlong, i32> {
    if !root.is_absolute() || !root.is_dir() {
        return Err(BAD_ARGUMENT);
    }
    if SESSION.with(|s| s.borrow().is_some()) {
        return Err(NOT_OPEN);
    }
    let game = cartridge::load(root, false)?;
    let mut machine = Machine::with_audio_profile(game, audio_profile(profile)?);
    let handle = NEXT
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
        .map_err(|_| NOT_OPEN)?;
    let session = if select {
        Session::Selecting(Box::new(saves::Selector::new(handle, root, machine)))
    } else {
        // Existing replay tools have no display or interactive selection.
        let store = NativeStore::selected(root, &mut machine).map_err(|_| STORAGE)?;
        start(handle, root, machine, store)
    };
    SESSION.with(|s| *s.borrow_mut() = Some(session));
    Ok(handle)
}

fn start(handle: jlong, root: &Path, machine: Machine, store: NativeStore) -> Session {
    let mut stage = DisplayList::new();
    let art = dungeon_art(root, library::Forms::from_machine(&machine), &mut stage);
    stage.dungeon_atmosphere(true, true);
    let mut pacer = Pacer::new(0);
    pacer.pause(0);
    Session::Playing(Box::new(Player {
        quick: quick::Controls::new(&machine),
        machine,
        store,
        handle,
        pacer,
        lost: 0,
        stage,
        packet: packet::Packet::default(),
        art,
    }))
}

fn player<T>(id: jlong, f: impl FnOnce(&mut Player) -> Result<T, i32>) -> Result<T, i32> {
    SESSION.with(|s| {
        let mut slot = s.try_borrow_mut().map_err(|_| NOT_OPEN)?;
        match slot.as_mut() {
            Some(Session::Playing(p)) if p.handle == id => f(p),
            _ => Err(NOT_OPEN),
        }
    })
}
fn guarded(f: impl FnOnce() -> Result<jint, i32> + std::panic::UnwindSafe) -> jint {
    match catch_unwind(f) {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => e,
        Err(_) => PANIC,
    }
}

// SAFETY: the static JNI callers lend a String reference and their VM
// table on the calling thread only. Return an owned copy, never a JNI borrow.
unsafe fn read_string(env: *mut JNIEnv, text: jstring, label: bool) -> Result<String, i32> {
    if text.is_null() || env.is_null() {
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
    // SAFETY: text is a non-null String according to the native signature.
    let n = unsafe { table.GetStringLength.ok_or(BAD_ARGUMENT)?(env, text) };
    check()?;
    let valid = if label { 0..=48 } else { 1..=1024 };
    if !valid.contains(&n) {
        return Err(BAD_ARGUMENT);
    }
    let mut chars = [0u16; 1024];
    // SAFETY: n UTF-16 code units fit the initialized local array.
    unsafe { table.GetStringRegion.ok_or(BAD_ARGUMENT)?(env, text, 0, n, chars.as_mut_ptr()) };
    check()?;
    // A malformed draft stays editable. The catalog rejects replacement
    // characters and embedded NULs without modifying any stored name.
    if label {
        return Ok(String::from_utf16_lossy(&chars[..n as usize]));
    }
    let value = String::from_utf16(&chars[..n as usize]).map_err(|_| BAD_ARGUMENT)?;
    if value.contains('\0') {
        return Err(BAD_ARGUMENT);
    }
    Ok(value)
}

// SAFETY: CartridgeImport.validateNative(String, boolean) -> int. Only the
// caller's local references are used. No engine state or pointer is retained.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_CartridgeImport_validateNative(
    env: *mut JNIEnv,
    _: jclass,
    root: jstring,
    staged: jboolean,
) -> jint {
    guarded(|| {
        // SAFETY: the VM owns env and root for the synchronous call above.
        let path = unsafe { read_string(env, root, false) }?;
        cartridge::load(Path::new(&path), staged != 0)?;
        Ok(0)
    })
}

// SAFETY: Only PlayerActivity.open(String, int) calls this symbol. The VM lends
// env and this local reference to this thread for the duration of this call.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_open(
    env: *mut JNIEnv,
    _: jclass,
    root: jstring,
    profile: jint,
) -> jlong {
    let result = catch_unwind(|| {
        // SAFETY: the VM owns env and root for the synchronous call above.
        let path = unsafe { read_string(env, root, false) }?;
        open_at(Path::new(&path), profile, false)
    });
    result.ok().and_then(Result::ok).unwrap_or(0)
}

// Only the owning engine thread calls this between AudioTrack instances,
// after open or flush and before reserving another guest step.
#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_audio(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    profile: jint,
) -> jint {
    guarded(|| {
        let profile = audio_profile(profile)?;
        player(handle, |p| {
            if p.pacer.reserved_ns().is_some() {
                return Err(BAD_ARGUMENT);
            }
            p.machine.set_audio_profile(profile);
            Ok(0)
        })
    })
}

#[test]
fn live_audio_rejects_unknown_profiles_and_stale_handles() {
    use std::ptr::null_mut;
    let update =
        |id| Java_org_skyfoundation_player_PlayerActivity_audio(null_mut(), null_mut(), 0, id);
    for id in [-1, 3, jint::MAX] {
        assert_eq!(update(id), BAD_ARGUMENT);
    }
    for id in 0..=2 {
        assert_eq!(update(id), NOT_OPEN);
    }
}

// The only clock input is elapsed active-thread time since a single monotonic
// origin. The VM never sees guest pointers or supplies a display prediction.
#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_poll(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    elapsed: jlong,
) -> jint {
    guarded(|| {
        let now = u64::try_from(elapsed).map_err(|_| BAD_ARGUMENT)?;
        player(handle, |p| {
            if p.pacer.reserved_ns().is_some() {
                return Err(BAD_ARGUMENT);
            }
            p.pacer.resume(now);
            let pulse = p.pacer.poll(now);
            if pulse.rephased > 0 {
                p.lost = p.lost.saturating_add(pulse.rephased);
                p.stage.discontinuity();
            }
            Ok(((pulse.wait_ns as jint) << 2) | jint::from(pulse.steps))
        })
    })
}

// SAFETY: Only PlayerActivity.frame calls this static signature. All arrays
// are dedicated to this writer until this synchronous call finishes. JNI
// copies bounded regions. No borrowed address crosses a call or thread.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_frame(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    keys: jint,
    x: jint,
    y: jint,
    width: jint,
    height: jint,
    flags: jint,
    pixels: jintArray,
    samples: jshortArray,
    atlas: jintArray,
    commands: jintArray,
    map: jintArray,
    info: jintArray,
) -> jint {
    guarded(|| {
        if env.is_null()
            || !quick::valid(keys, flags)
            || flags & !(3 | RELIEF | LOWER_MAP | quick::ENABLE | quick::RESERVE | quick::REALTIME)
                != 0
            || (flags & (RELIEF | LOWER_MAP) != 0 && flags & 3 != 3)
        {
            return Err(BAD_ARGUMENT);
        }
        let point = match (x, y) {
            (-1, -1) => None,
            (0..=255, 0..=191) => Some((x as u8, y as u8)),
            _ => return Err(BAD_ARGUMENT),
        };
        let target = match (width, height) {
            (0, 0) if flags & 3 == 0 => None,
            _ if flags & 1 != 0 => Some(Surface::new(width, height).ok_or(BAD_ARGUMENT)?),
            (0, 0) => Surface::new(256, 192),
            _ => return Err(BAD_ARGUMENT),
        };
        // SAFETY: The caller lends a valid VM table to this thread.
        let t = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
        let ex = t.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
        let check = || {
            // SAFETY: ExceptionCheck remains legal during exception propagation.
            if unsafe { ex(env) } != 0 {
                Err(MANAGED_EXCEPTION)
            } else {
                Ok(())
            }
        };
        check()?;
        let len = t.GetArrayLength.ok_or(BAD_ARGUMENT)?;
        for (array, required) in [
            (pixels, 2 * PANEL),
            (samples, AUDIO),
            (atlas, MAX_PIXELS as jint),
            (commands, packet::COMMANDS as jint),
            (map, (MAP_WIDTH * MAP_HEIGHT) as jint),
            (info, packet::CAPACITY as jint),
        ] {
            if array.is_null() {
                return Err(BAD_ARGUMENT);
            }
            // SAFETY: The fixed Java signature supplies only local array references.
            let n = unsafe { len(env, array) };
            check()?;
            if n != required {
                return Err(BAD_ARGUMENT);
            }
        }
        let image = t.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
        let pcm = t.SetShortArrayRegion.ok_or(BAD_ARGUMENT)?;
        player(handle, |p| {
            let due = p.pacer.reserved_ns().ok_or(BAD_ARGUMENT)?;
            let live = flags & quick::REALTIME != 0;
            p.quick.moves.set_realtime(live);
            p.stage.observe_relief(flags & RELIEF != 0);
            p.stage
                .move_panel(target.is_some() && flags & quick::RESERVE != 0);
            p.stage.observe_windows(flags & 2 != 0);
            p.stage.lower_map(flags & LOWER_MAP != 0);
            if target.is_none() {
                p.stage.discontinuity();
            }
            let mut advance = |m: &mut Machine, k, t| match target {
                Some(size) => m.frame_present(k, t, &mut p.stage, size),
                None => m.frame(k, t, true),
            };
            if flags & quick::ENABLE != 0 {
                p.quick.moves.frame(
                    &mut p.machine,
                    (keys & 4095) as u16,
                    point,
                    quick::gesture(keys),
                    advance,
                )
            } else {
                p.quick.moves.cancel();
                advance(&mut p.machine, keys as u16, point)
            }
            .map_err(|_| ENGINE)?;
            p.quick.live_dungeon = live && p.quick.moves.in_dungeon(&p.machine);
            if !p.pacer.commit() {
                return Err(ENGINE);
            }
            p.store.after_frame(&p.machine).map_err(|_| STORAGE)?;
            let stage = target.map(|_| &p.stage);
            if !p.packet.encode(stage, due, std::mem::take(&mut p.lost)) {
                return Err(ENGINE);
            }
            if let Some(list) = stage
                && p.packet.visuals(&p.machine, list, &mut p.art).is_none()
            {
                return Err(ENGINE);
            }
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
            if let Some(list) = stage {
                let (texels, _, _) = list.atlas();
                let n = list.quads().len() * 10;
                if !texels.is_empty() {
                    if texels.len() > MAX_PIXELS || n > p.packet.commands.len() {
                        return Err(ENGINE);
                    }
                    // SAFETY: Both source and destination sizes were checked.
                    unsafe { image(env, atlas, 0, texels.len() as jint, texels.as_ptr().cast()) };
                    check()?;
                    // SAFETY: The immutable, initialized command prefix fits both arrays.
                    unsafe { image(env, commands, 0, n as jint, p.packet.commands.as_ptr()) };
                    check()?;
                } else if let Some((under, overlay)) = list.native_layers() {
                    // When there are no wide commands, the spare atlas holds
                    // two unscaled planes. The original panels remain intact.
                    for (at, plane) in [(0, under), (PANEL, overlay)] {
                        if plane.len() != PANEL as usize || (at + PANEL) as usize > MAX_PIXELS {
                            return Err(ENGINE);
                        }
                        // SAFETY: Both spans fit the checked array and plane.
                        unsafe { image(env, atlas, at, PANEL, plane.as_ptr().cast()) };
                        check()?;
                    }
                }
                if let Some(values) = list.readout().map() {
                    if values.len() != MAP_WIDTH * MAP_HEIGHT {
                        return Err(ENGINE);
                    }
                    // SAFETY: This whole checked ARGB slice lives through the copy.
                    unsafe { image(env, map, 0, values.len() as jint, values.as_ptr().cast()) };
                    check()?;
                }
            }
            let data = p.packet.info();
            // SAFETY: Packet::info borrows at most CAPACITY initialized jint words.
            unsafe { image(env, info, 0, data.len() as jint, data.as_ptr()) };
            check()?;
            // SAFETY: Signed 16-bit LR pairs remain alive for the entire call.
            unsafe { pcm(env, samples, 0, stereo.len() as jint, stereo.as_ptr()) };
            check()?;
            Ok((stereo.len() / 2) as jint)
        })
    })
}

// SAFETY: Only PlayerActivity.relief(long, int[]) calls this static signature.
// The engine thread still owns the frame and destination until publication.
// No guest step, persistent reference or cross-thread access occurs here.
#[unsafe(no_mangle)]
unsafe extern "system" fn Java_org_skyfoundation_player_PlayerActivity_relief(
    env: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    words: jintArray,
) -> jint {
    guarded(|| {
        if env.is_null() || words.is_null() {
            return Err(BAD_ARGUMENT);
        }
        player(handle, |p| {
            let Some(data) = p.stage.relief() else {
                return Ok(0);
            };
            let count = jint::try_from(data.len()).map_err(|_| ENGINE)?;
            // SAFETY: The VM table is borrowed on this JNI thread only.
            let t = unsafe { (*env).as_ref() }.ok_or(BAD_ARGUMENT)?;
            let ex = t.ExceptionCheck.ok_or(BAD_ARGUMENT)?;
            let len = t.GetArrayLength.ok_or(BAD_ARGUMENT)?;
            let put = t.SetIntArrayRegion.ok_or(BAD_ARGUMENT)?;
            let check = || {
                // SAFETY: ExceptionCheck is legal with a pending exception.
                if unsafe { ex(env) } != 0 {
                    return Err(MANAGED_EXCEPTION);
                }
                Ok(())
            };
            check()?;
            // SAFETY: The signature and null check establish a live local int[].
            let capacity = unsafe { len(env, words) };
            check()?;
            if count > capacity {
                return Err(BAD_ARGUMENT);
            }
            // SAFETY: u32 and jint share size and alignment. The checked
            // source and destination remain alive for the synchronous copy.
            unsafe { put(env, words, 0, count, data.as_ptr().cast()) };
            check()?;
            Ok(count)
        })
    })
}

#[unsafe(no_mangle)]
extern "system" fn Java_org_skyfoundation_player_PlayerActivity_flush(
    _: *mut JNIEnv,
    _: jclass,
    handle: jlong,
    elapsed: jlong,
) -> jint {
    guarded(|| {
        player(handle, |p| {
            p.pacer
                .pause(u64::try_from(elapsed).map_err(|_| BAD_ARGUMENT)?);
            p.stage.discontinuity();
            p.stage.observe_windows(false);
            p.packet.clear();
            p.quick.moves.cancel();
            p.quick.live_dungeon = false;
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
            if slot.as_ref().is_some_and(|p| p.handle() == handle)
                && let Some(Session::Playing(mut p)) = slot.take()
            {
                let _ = p.store.flush(&p.machine);
            }
        })
    });
}
