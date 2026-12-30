//! One worker per player, independent of the picker lifetime. An update can
//! finish in the background but only an explicit action in the picker installs.
mod github;
mod install;
#[cfg(test)]
mod tests;

use github::Release;
pub(super) use install::apply;
use sky_nds::selection::{Menu, Update, UpdateCommand, UpdateState};
use std::{
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
};

struct Snapshot {
    view: Update,
    release: Option<Release>,
}

struct Status {
    latest: Mutex<Snapshot>,
    changed: AtomicBool,
    pause: AtomicBool,
}

impl Status {
    fn new() -> Self {
        Self {
            latest: Mutex::new(Snapshot {
                view: Update {
                    current: current().into(),
                    version: String::new(),
                    notes: Default::default(),
                    percent: 0,
                    state: UpdateState::Checking,
                },
                release: None,
            }),
            changed: AtomicBool::new(true),
            pause: AtomicBool::new(false),
        }
    }

    fn show(&self, state: UpdateState, percent: u8) {
        let mut now = self.latest.lock().unwrap();
        now.view.state = state;
        now.view.percent = percent;
        self.changed.store(true, Ordering::Release);
    }

    fn checked(&self, result: io::Result<Option<Release>>) {
        let mut now = self.latest.lock().unwrap();
        now.view.state = match result {
            Ok(Some(release)) => {
                now.view.version.clone_from(&release.version);
                now.view.notes.clone_from(&release.notes);
                now.release = Some(release);
                UpdateState::Available
            }
            Ok(None) => {
                now.release = None;
                now.view.version.clear();
                now.view.notes = Default::default();
                UpdateState::Current
            }
            Err(_) => UpdateState::Offline,
        };
        self.changed.store(true, Ordering::Release);
    }
}

fn current() -> &'static str {
    sky_desktop::release()["version"]
        .as_str()
        .expect("release version")
}

pub(super) struct Updates {
    status: Arc<Status>,
    commands: SyncSender<UpdateCommand>,
    cache: PathBuf,
}

impl Updates {
    pub fn start(root: &Path) -> Self {
        let (commands, requests) = mpsc::sync_channel(1);
        let status = Arc::new(Status::new());
        let cache = root.join("updates");
        let worker = status.clone();
        let directory = cache.clone();
        let result = thread::Builder::new()
            .name("sky-updates".into())
            .spawn(move || {
                let client = github::client();
                worker.checked(github::check(&client));
                while let Ok(command) = requests.recv() {
                    match command {
                        UpdateCommand::Check => worker.checked(github::check(&client)),
                        UpdateCommand::Download => {
                            let release = worker.latest.lock().unwrap().release.clone();
                            if let Some(release) = release {
                                let path = release.partial(&directory);
                                if github::transfer(&client, &release, &path, &worker).is_err() {
                                    worker.show(UpdateState::Interrupted, 0)
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });
        if result.is_err() {
            status.show(UpdateState::Offline, 0);
        }
        Self {
            status,
            commands,
            cache,
        }
    }

    pub fn changed(&self) -> bool {
        self.status.changed.load(Ordering::Acquire)
    }

    pub fn refresh(&self, menu: &mut Menu) {
        let now = self.status.latest.lock().unwrap();
        self.status.changed.store(false, Ordering::Release);
        menu.set_update(now.view.clone());
    }

    /// Return true only after a verified replacement has launched.
    pub fn act(&self, command: UpdateCommand) -> bool {
        match command {
            UpdateCommand::Pause => self.status.pause.store(true, Ordering::Release),
            UpdateCommand::Install => {
                let latest = self.status.latest.lock().unwrap();
                if !matches!(latest.view.state, UpdateState::Ready) {
                    return false;
                }
                let release = latest.release.clone();
                drop(latest);
                if let Some(release) = release
                    && install::start(&release.partial(&self.cache), &release).is_ok()
                {
                    return true;
                }
                self.status.show(UpdateState::Failed, 0);
            }
            cmd => {
                self.status.pause.store(false, Ordering::Release);
                self.status.show(
                    if matches!(cmd, UpdateCommand::Download) {
                        UpdateState::Downloading
                    } else {
                        UpdateState::Checking
                    },
                    0,
                );
                if self.commands.try_send(cmd).is_err() {
                    self.status.show(UpdateState::Failed, 0);
                }
            }
        }
        false
    }
}
