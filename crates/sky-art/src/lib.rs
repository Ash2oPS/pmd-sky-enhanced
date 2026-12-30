//! Optional visual resources. A pack never receives a cartridge or save handle.
#![forbid(unsafe_code)]
mod archive;
mod network;
mod package;
pub mod render;
mod store;
#[cfg(test)]
mod tests;
mod transfer;

use package::Result;
pub use package::{Error, write_pack};
use render::{Bundle, Forms};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use store::Installed;
use transfer::Source;

/// Numeric values are also used by the Android pause panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Phase {
    #[default]
    Idle = 0,
    Downloading = 1,
    Paused = 2,
    Interrupted = 3,
    Verifying = 4,
    Current = 5,
    Invalid = 6,
    Storage = 7,
    Saving = 8,
    Installed = 9,
    Loading = 10,
    Importing = 11,
    Imported = 12,
    InvalidZip = 13,
    ImportedPartial = 14,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Snapshot {
    pub phase: Phase,
    pub percent: u8,
    pub has_faces: bool,
    pub has_motions: bool,
    pub faces: u8,
    pub sprites: bool,
    pub credit_lines: usize,
    pub revision: u64,
}

impl Snapshot {
    pub fn installed(&self) -> bool {
        self.has_faces || self.has_motions
    }
}

pub struct Active {
    pub bundle: Option<Bundle>,
    pub faces: u8,
    pub sprites: bool,
}

#[derive(Default)]
struct State {
    ui: Snapshot,
    installed: Option<Installed>,
    pending: Option<network::Address>,
    cancelled: bool,
    stopping: bool,
    transferring: bool,
    saving: bool,
}

impl State {
    fn pause_pending(&mut self, address: network::Address, percent: u8) {
        self.pending = Some(address);
        self.transferring = true;
        self.ui.percent = percent;
        self.set_phase(Phase::Paused);
    }

    fn load(root: &Path, dir: &Path, forms: &Forms) -> Self {
        let mut state = Self::default();
        match store::open(root, dir, forms) {
            Ok(Some(loaded)) => {
                (state.ui.faces, state.ui.sprites) = loaded
                    .activation
                    .unwrap_or_else(|| store::choices(dir, loaded.legacy()));
                state.publish(loaded);
            }
            Ok(None) => {}
            Err(_) => state.ui.phase = Phase::Invalid,
        }
        state
    }

    fn set_phase(&mut self, phase: Phase) {
        self.ui.phase = phase;
        self.ui.revision = self.ui.revision.wrapping_add(1);
    }
    fn publish(&mut self, pack: Installed) {
        self.ui.has_faces = pack.bundle.has_faces();
        self.ui.has_motions = pack.bundle.has_motions();
        if !self.ui.has_faces {
            self.ui.faces = 0;
        }
        self.ui.sprites &= self.ui.has_motions;
        self.ui.credit_lines = pack.credits.len();
        self.installed = Some(pack);
    }
}

struct Shared {
    dir: PathBuf,
    forms: Forms,
    data: Mutex<State>,
    control: Condvar,
    generation: AtomicU64,
    #[cfg(test)]
    agent: Option<ureq::Agent>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.data.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn changed(&self) {
        self.generation.fetch_add(1, Ordering::Release);
    }
    fn progress(&self, received: u64, total: u64) {
        let percent = (received * 100 / total).min(99) as u8;
        self.lock().ui.percent = percent;
    }
    /// The condition variable is only used on a worker. Cancellation and
    /// teardown wake a paused transfer without waiting on the UI thread.
    fn check(&self) -> Result<()> {
        let state = self.lock();
        let state = self
            .control
            .wait_while(state, |s| {
                !s.cancelled
                    && !s.stopping
                    && matches!(s.ui.phase, Phase::Paused | Phase::Interrupted)
            })
            .unwrap_or_else(|e| e.into_inner());
        if state.cancelled {
            Err(Error::Cancelled)
        } else if state.stopping {
            Err(Error::Stopped)
        } else {
            Ok(())
        }
    }
    fn interrupt(&self) -> Result<()> {
        let mut s = self.lock();
        if s.ui.phase == Phase::Downloading {
            s.set_phase(Phase::Interrupted);
        }
        drop(s);
        self.check()
    }
    fn verify(&self) -> Result<()> {
        loop {
            self.check()?;
            let mut s = self.lock();
            if !s.cancelled && !s.stopping && s.ui.phase == Phase::Downloading {
                s.set_phase(Phase::Verifying);
                return Ok(());
            }
        }
    }
    fn finish(&self, result: Result<Option<Installed>>) {
        let mut s = self.lock();
        let importing = s.ui.phase == Phase::Importing;
        s.transferring = false;
        let phase = match result {
            Ok(Some(pack)) => {
                if let Some((faces, sprites)) = pack.activation {
                    s.ui.faces = faces;
                    s.ui.sprites = sprites;
                }
                let partial = pack.partial;
                s.publish(pack);
                self.changed();
                if partial {
                    Phase::ImportedPartial
                } else if importing {
                    Phase::Imported
                } else {
                    Phase::Installed
                }
            }
            Ok(None) => Phase::Current,
            Err(Error::Cancelled | Error::Stopped) => Phase::Idle,
            Err(Error::Storage) => Phase::Storage,
            Err(_) if importing => Phase::InvalidZip,
            Err(_) => Phase::Invalid,
        };
        s.ui.percent = if matches!(
            phase,
            Phase::Installed | Phase::Imported | Phase::ImportedPartial | Phase::Current
        ) {
            100
        } else {
            0
        };
        s.set_phase(phase);
    }
}

/// One session owns the controller. An installer may outlive its owner for a
/// bounded network read, but cannot access the machine, renderer or JNI tables.
pub struct Manager(Arc<Shared>);

impl Manager {
    pub fn new(root: &Path, forms: Forms) -> Self {
        Self::open(
            root,
            forms,
            #[cfg(test)]
            None,
        )
    }

    fn open(root: &Path, forms: Forms, #[cfg(test)] agent: Option<ureq::Agent>) -> Self {
        let dir = root.join("visuals");
        let pending = store::pending(&dir);
        let background = store::needs_worker(root, &dir);
        let state = if background {
            State {
                ui: Snapshot {
                    phase: Phase::Loading,
                    ..Snapshot::default()
                },
                ..State::default()
            }
        } else {
            State::load(root, &dir, &forms)
        };
        let manager = Self(Arc::new(Shared {
            dir,
            forms,
            data: Mutex::new(state),
            control: Condvar::new(),
            generation: AtomicU64::new(1),
            #[cfg(test)]
            agent,
        }));
        if background {
            let work = manager.0.clone();
            let root = root.to_owned();
            let result = thread::Builder::new()
                .name("art-open".into())
                .spawn(move || {
                    let mut loaded = State::load(&root, &work.dir, &work.forms);
                    let mut state = work.lock();
                    if state.stopping {
                        return;
                    }
                    if let Some((address, percent)) = pending {
                        loaded.pause_pending(address, percent);
                    }
                    *state = loaded;
                    work.changed();
                });
            if result.is_err() {
                manager.0.lock().set_phase(Phase::Storage);
            }
        } else if let Some((address, percent)) = pending {
            manager.0.lock().pause_pending(address, percent);
        }
        manager
    }

    pub fn snapshot(&self) -> Snapshot {
        let state = self.0.lock();
        let mut ui = state.ui;
        if state.saving {
            ui.phase = Phase::Saving;
        }
        ui
    }
    pub fn credit_line(&self, index: usize) -> Option<String> {
        self.0.lock().installed.as_ref()?.credits.line(index)
    }
    /// No lock, I/O or allocation on unchanged frames. If publication is in
    /// progress, the last complete generation remains visible for this frame.
    pub fn active(&self, seen: &mut u64) -> Option<Active> {
        let generation = self.0.generation.load(Ordering::Acquire);
        if *seen == generation {
            return None;
        }
        let state = self.0.data.try_lock().ok()?;
        *seen = self.0.generation.load(Ordering::Acquire);
        Some(Active {
            bundle: state.installed.as_ref().map(|p| p.bundle.clone()),
            faces: state.ui.faces,
            sprites: state.ui.sprites,
        })
    }

    /// False means the host must ask its system picker for a user source.
    /// No address is bundled, scraped from credits or contacted on launch.
    pub fn start(&self) -> bool {
        let state = self.0.lock();
        if state.transferring || state.saving || state.ui.phase == Phase::Loading {
            return true;
        }
        let Some(address) = state.installed.as_ref().and_then(|v| v.address.clone()) else {
            return false;
        };
        drop(state);
        self.begin(Source::Online(address));
        true
    }
    pub fn install(&self, file: File) {
        self.begin(Source::Selected(file));
    }
    /// The archive is local, never followed as a URL or a source descriptor.
    pub fn install_zip(&self, file: File) {
        self.begin(Source::Zip(file));
    }
    fn begin(&self, source: Source) {
        let mut s = self.0.lock();
        if s.transferring || s.saving || s.stopping || s.ui.phase == Phase::Loading {
            return;
        }
        s.transferring = true;
        s.cancelled = false;
        s.ui.percent = 0;
        s.set_phase(if matches!(source, Source::Zip(_)) {
            Phase::Importing
        } else {
            Phase::Downloading
        });
        drop(s);
        self.launch(source);
    }
    fn launch(&self, source: Source) {
        let work = self.0.clone();
        let result = thread::Builder::new()
            .name("art-transfer".into())
            .spawn(move || {
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    transfer::run(&work, source)
                }));
                work.finish(outcome.unwrap_or(Err(Error::Storage)));
            });
        if result.is_err() {
            self.0.finish(Err(Error::Storage));
        }
    }
    pub fn pause(&self) {
        let mut s = self.0.lock();
        if s.ui.phase == Phase::Downloading && !s.cancelled {
            s.set_phase(Phase::Paused);
        }
    }
    pub fn resume(&self) {
        let mut s = self.0.lock();
        if matches!(s.ui.phase, Phase::Paused | Phase::Interrupted) && !s.cancelled {
            s.set_phase(Phase::Downloading);
            if let Some(address) = s.pending.take() {
                drop(s);
                self.launch(Source::Resume(address));
            } else {
                self.0.control.notify_all();
            }
        }
    }
    pub fn cancel(&self) {
        let mut s = self.0.lock();
        if s.transferring && s.ui.phase != Phase::Verifying {
            s.cancelled = true;
            if let Some(address) = s.pending.take() {
                // A cold cancellation only runs the locked staging cleanup.
                drop(s);
                self.launch(Source::Resume(address));
            } else {
                self.0.control.notify_all();
            }
        }
    }
    pub fn apply(&self, faces: u8, sprites: bool) -> bool {
        let mut s = self.0.lock();
        if s.stopping
            || s.saving
            || s.ui.phase == Phase::Importing
            || !s.ui.installed()
            || faces > 2
            || (faces != 0 && !s.ui.has_faces)
            || (sprites && !s.ui.has_motions)
        {
            return false;
        }
        if (s.ui.faces, s.ui.sprites) == (faces, sprites) {
            return true;
        }
        s.saving = true;
        if !s.transferring {
            s.set_phase(Phase::Saving);
        }
        drop(s);
        let work = self.0.clone();
        let queued = thread::Builder::new()
            .name("art-choices".into())
            .spawn(move || {
                let saved = store::save_choices(&work.dir, faces, sprites).is_ok();
                let mut s = work.lock();
                s.saving = false;
                if saved {
                    s.ui.faces = if s.ui.has_faces { faces } else { 0 };
                    s.ui.sprites = sprites && s.ui.has_motions;
                    s.ui.revision = s.ui.revision.wrapping_add(1);
                    work.changed();
                }
                if !s.transferring {
                    s.set_phase(if saved { Phase::Idle } else { Phase::Storage });
                }
            });
        if queued.is_err() {
            let mut s = self.0.lock();
            s.saving = false;
            if !s.transferring {
                s.set_phase(Phase::Storage);
            }
            return false;
        }
        true
    }
}

impl Drop for Manager {
    fn drop(&mut self) {
        self.0.lock().stopping = true;
        self.0.control.notify_all();
    }
}
