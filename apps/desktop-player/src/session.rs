//! Session, input, window ownership and simulation run on one foreground thread.
use crate::win::{self, Event, Window};
use sky_core::input::{Arrangement, Layout, Output, Pointer, Role, Token};
use sky_desktop::{
    audio::Audio,
    controls::Controls,
    painter::{FOOTER_HEIGHT, Painter, notice::Notice},
};
use sky_nds::{boot::Cartridge, machine::Machine, pacing::Pacer, storage::NativeStore};
use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MOUSE: Pointer = Pointer { device: 1, id: 0 };
const FADE_MS: u128 = 110;
type Screens<'a> = (&'a [u32], &'a [u32]);

mod moves;
mod options;
mod picker;
#[cfg(test)]
mod tests;
mod update;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Landscape,
    Vertical,
    Detached,
}

impl Mode {
    fn next(self) -> Self {
        match self {
            Self::Landscape => Self::Vertical,
            Self::Vertical => Self::Detached,
            Self::Detached => Self::Landscape,
        }
    }

    fn extent(self) -> (u16, u16) {
        match self {
            Self::Landscape => (512, 192),
            Self::Vertical => (256, 384),
            Self::Detached => (256, 192),
        }
    }

    fn layout(self, size: (u16, u16), bottom_first: bool) -> Option<Layout> {
        let arrangement = match self {
            Self::Landscape => Arrangement::SideBySide,
            Self::Vertical => Arrangement::Stacked,
            Self::Detached => Arrangement::Single,
        };
        let first = if bottom_first { Role::Info } else { Role::Main };
        Layout::fit(
            size.0,
            size.1.checked_sub(FOOTER_HEIGHT)?,
            arrangement,
            first,
        )
    }
}

struct View {
    size: (u16, u16),
    layout: Layout,
    token: Token,
    painter: Painter,
}

struct Displays {
    primary: Window,
    secondary: Option<Window>,
    mode: Mode,
    swapped: bool,
    views: [Option<View>; 2],
    inputs: Controls,
    moves: Option<moves::Moves>,
    notice: Option<Notice>,
    options: Option<options::Options>,
    visible: bool,
}

impl Displays {
    fn new(visible: bool) -> Result<Self> {
        let mut display = Self {
            primary: Window::new(false)?,
            secondary: None,
            mode: Mode::Landscape,
            swapped: false,
            views: [None, None],
            inputs: Controls::default(),
            moves: None,
            notice: None,
            options: None,
            visible,
        };
        display.configure(Mode::Landscape, 2)?;
        Ok(display)
    }

    fn window(&self, i: usize) -> Option<&Window> {
        if i == 0 {
            Some(&self.primary)
        } else {
            self.secondary.as_ref()
        }
    }

    fn active(&self) -> bool {
        self.primary.active() || self.secondary.as_ref().is_some_and(Window::active)
    }

    fn ready(&self) -> bool {
        self.views[0].is_some() && (self.secondary.is_none() || self.views[1].is_some())
    }

    fn configure(&mut self, mode: Mode, scale: u16) -> Result<()> {
        self.mode = mode;
        let split = mode == Mode::Detached;
        if split && self.secondary.is_none() {
            self.secondary = Some(Window::new(true)?);
        } else if !split {
            self.secondary = None;
        }
        self.primary
            .fit(mode.extent(), scale, split.then_some(false))?;
        if let Some(window) = &self.secondary {
            window.fit(mode.extent(), scale, Some(true))?;
        }
        self.refresh()?;
        if self.visible
            && let Some(window) = &self.secondary
        {
            window.opacity(0);
            window.show(false);
        }
        Ok(())
    }

    fn refresh(&mut self) -> Result<bool> {
        let mut changed = false;
        for i in 0..2 {
            let next = self.window(i).and_then(Window::size).and_then(|size| {
                self.mode
                    .layout(size, self.swapped ^ (i == 1))
                    .map(|layout| (size, layout))
            });
            if self.views[i].as_ref().map(|view| (view.size, view.layout)) == next {
                continue;
            }
            if let Some(old) = self.views[i].take() {
                self.inputs
                    .detach(old.token)
                    .map_err(|_| "invalidated output")?;
            }
            changed = true;
        }
        // Detach both old roles first: a swap must never briefly publish two
        // owners of one DS panel.
        for i in 0..2 {
            if self.views[i].is_some() {
                continue;
            }
            let Some(size) = self.window(i).and_then(Window::size) else {
                continue;
            };
            let Some(layout) = self.mode.layout(size, self.swapped ^ (i == 1)) else {
                continue;
            };
            let painter = Painter::new(size.0, size.1)?;
            let slot = if i == 0 {
                Output::Primary
            } else {
                Output::Secondary
            };
            let token = self
                .inputs
                .attach(slot, layout)
                .map_err(|_| "incompatible screen roles")?;
            self.views[i] = Some(View {
                size,
                layout,
                token,
                painter,
            });
        }
        if changed && let Some(menu) = &mut self.moves {
            menu.reset();
        }
        if changed && let Some(options) = &mut self.options {
            options.cancel_contacts();
        }
        Ok(changed)
    }

    fn draw(&mut self, screens: Screens<'_>) -> Result<()> {
        self.draw_at(screens, Instant::now())
    }

    fn draw_at(&mut self, screens: Screens<'_>, now: Instant) -> Result<()> {
        let screens = self
            .options
            .as_ref()
            .map_or(screens, |menu| menu.overlay(screens));
        for (window, view) in [Some(&self.primary), self.secondary.as_ref()]
            .into_iter()
            .zip(&mut self.views)
        {
            if let (Some(w), Some(v)) = (window, view) {
                v.painter.draw(v.layout, screens)?;
                if let Some(notice) = &self.notice {
                    notice.draw(&mut v.painter, now);
                }
                if let Some(menu) = &mut self.moves {
                    menu.draw(&mut v.painter, now);
                }
                if let Some(options) = &self.options {
                    options.draw(&mut v.painter);
                }
                w.present(v.size, v.painter.pixels())?;
            }
        }
        Ok(())
    }

    fn opacity(&self, alpha: u8) {
        self.primary.opacity(alpha);
        if let Some(window) = &self.secondary {
            window.opacity(alpha);
        }
    }

    fn focus(&mut self, active: bool) {
        self.inputs.focus(active);
        if !active && let Some(menu) = &mut self.moves {
            menu.reset();
        }
        if !active && let Some(options) = &mut self.options {
            options.cancel_contacts();
        }
    }

    fn step(&mut self, machine: &mut Machine, now: Instant) -> Result<()> {
        let compact = self.views.iter().flatten().any(|v| {
            v.layout
                .viewport(Role::Info)
                .is_some_and(|view| view.scale == 1)
        });
        self.moves
            .get_or_insert_with(|| moves::Moves::new(machine))
            .step(
                machine,
                &mut self.inputs,
                now,
                compact,
                self.options.as_mut(),
            )
    }

    fn input(&mut self, index: usize, event: Event) {
        // A detached, minimised panel may be the only view of the draft.
        // Do not let a key in its sibling confirm a now-invisible setting.
        if !self.ready() || !self.inputs.ready() {
            return;
        }
        if matches!(event, Event::Mouse(sky_core::input::Phase::Down(_))) {
            self.inputs.using_mouse();
        }
        if self.intercept(index, event) {
            return;
        }
        let Some(view) = &self.views[index] else {
            return;
        };
        match event {
            Event::Key(code, pressed) => {
                if pressed
                    && (code >> 16) & 0x1ff == 1
                    && code & (1 << 30) == 0
                    && self.moves.as_mut().is_some_and(moves::Moves::dismiss)
                {
                    return;
                }
                self.inputs.key(view.token, code, pressed);
            }
            Event::Mouse(phase) => {
                if let Some(menu) = &mut self.moves
                    && menu.pointer(view.token, view.layout, phase)
                {
                    return;
                }
                let _ = self.inputs.pointer(view.token, MOUSE, phase);
            }
            _ => {}
        }
    }
}

fn storage_root() -> Result<PathBuf> {
    let binary = env::current_exe()?;
    let dir = binary.parent().ok_or("missing player directory")?;
    // Keep checkout profiles in place. A portable release reads only its
    // own adjacent private directory, regardless of the working directory.
    if let Some(target) = dir.parent()
        && target.file_name().is_some_and(|name| name == "target")
        && matches!(
            dir.file_name().and_then(|p| p.to_str()),
            Some("debug" | "release" | "thin")
        )
    {
        return Ok(target
            .parent()
            .ok_or("missing project root")?
            .join("private"));
    }
    Ok(dir.join("private"))
}

fn opacity(elapsed: Duration) -> u8 {
    (elapsed.as_millis().min(FADE_MS) * 255 / FADE_MS) as u8
}

fn run(
    mut display: Displays,
    machine: &mut Machine,
    store: &mut NativeStore,
    root: &std::path::Path,
) -> Result<bool> {
    display.visible = true;
    display.configure(Mode::Landscape, 2)?;
    display.prepare(machine, root)?;
    display.notice = Notice::new(machine);
    display.draw(machine.screens())?;
    display.opacity(0);
    display.primary.show(true);
    let mut audio = Audio::open(sky_nds::sound::AudioProfile::default().rate() as u32);
    let wake = win::Wake::new();
    let start = Instant::now();
    let nanos = || start.elapsed().as_nanos() as u64;
    let mut pacer = Pacer::new(0);
    pacer.pause(0);
    let mut transition = Instant::now();
    let mut last_alpha = 0;
    let mut closing = false;
    let mut choose_again = false;
    let mut running = false;
    loop {
        let mut repaint = false;
        for _ in 0..256 {
            let Some((index, event)) = win::next(&display.primary, display.secondary.as_ref())
            else {
                break;
            };
            if closing {
                continue;
            }
            match event {
                Event::Close if index == 0 => {
                    closing = true;
                    transition = Instant::now();
                }
                Event::Close | Event::Cycle => {
                    let mode = if index == 1 && matches!(event, Event::Close) {
                        Mode::Landscape
                    } else {
                        display.mode.next()
                    };
                    display.configure(mode, 2)?;
                    transition = Instant::now();
                    last_alpha = 0;
                    repaint = true;
                }
                Event::Swap => {
                    display.swapped = !display.swapped;
                    display.refresh()?;
                    repaint = true;
                }
                Event::Resize => {
                    repaint |= display.refresh()?;
                }
                Event::Lost => {
                    display.focus(false);
                    repaint = true;
                    if let Some(out) = &mut audio {
                        out.clear();
                    }
                    pacer.pause(nanos());
                    running = false;
                }
                Event::Redraw => repaint = true,
                event => {
                    if display.active() {
                        display.inputs.focus(true);
                        display.input(index, event);
                    }
                }
            }
        }
        let active = !closing && display.active() && display.ready();
        if active && display.paused() {
            // The UI can still receive gamepad input with the guest paused.
            display.inputs.focus(true);
            display.inputs.poll_pads();
            display.pad_options(machine, Instant::now());
            repaint |= display.update_options(Instant::now());
        }
        let playing = active && !display.paused();
        if playing != running {
            display.focus(active);
            repaint |= !playing;
            if playing {
                pacer.resume(nanos());
            } else {
                pacer.pause(nanos());
                if let Some(out) = &mut audio {
                    out.clear();
                }
            }
            running = playing;
        }
        let mut wait = if active { 16_000_000 } else { 100_000_000 };
        if running {
            let pulse = pacer.poll(nanos());
            for _ in 0..pulse.steps {
                display.inputs.poll_pads();
                if display.pad_options(machine, Instant::now()) {
                    // The chord or a live controller loss wins over any
                    // simultaneous guest action, including a root-menu exit.
                    pacer.pause(nanos());
                    if let Some(out) = &mut audio {
                        out.clear();
                    }
                    running = false;
                    repaint = true;
                    break;
                }
                if display.inputs.back_pressed() && !store.dirty() && machine.at_main_menu() {
                    choose_again = true;
                    closing = true;
                    transition = Instant::now();
                    break;
                }
                display.step(machine, Instant::now())?;
                if !pacer.commit() {
                    return Err("unexpected frame reservation".into());
                }
                store.after_frame(machine)?;
                if let Some(notice) = &mut display.notice {
                    notice.update(store.auto_revision(), store.auto_status(), Instant::now());
                }
                if let Some(out) = &mut audio {
                    out.submit(machine.samples());
                }
                repaint = true;
            }
            wait = pulse.wait_ns;
        }
        if repaint {
            display.draw(machine.screens())?;
        }
        let alpha = opacity(transition.elapsed());
        let target = if closing { 255 - alpha } else { alpha };
        if target != last_alpha {
            display.opacity(target);
            last_alpha = target;
        }
        if alpha != 255 {
            wait = wait.min(8_000_000);
        } else if closing {
            break;
        }
        wake.wait(wait);
    }
    Ok(choose_again)
}

pub fn play() -> Result<()> {
    if env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--apply-release")
    {
        return Ok(update::apply()?);
    }
    let mut args = env::args_os().skip(1);
    let families = match (args.next(), args.next()) {
        (None, None) => false,
        (Some(flag), None) if flag == "--families" => true,
        _ => return Err("usage: sky-desktop [--families]".into()),
    };
    let root = storage_root()?;
    let expected = fs::read_to_string(root.join("game.sha256"))?;
    let game = Cartridge::open(&root.join("game.nds"), expected.trim())?;
    let (game, home) = if families {
        (game.with_families()?, root.join("desktop-families"))
    } else {
        (game, root.join("desktop"))
    };
    let mut machine = Machine::new(game);
    fs::create_dir_all(&home)?;
    if !home.symlink_metadata()?.is_dir() {
        return Err("invalid player directory".into());
    }
    let updates = update::Updates::start(&root);
    let art_root = if families { &home } else { &root };
    loop {
        let display = Displays::new(false)?;
        let Some(mut store) =
            picker::choose(&display.primary, &home, &mut machine, &updates, art_root)?
        else {
            return Ok(());
        };
        // A pack containing additional form keys is not valid for the
        // original roster. Keep those installations independent too.
        let result = run(display, &mut machine, &mut store, art_root);
        store.flush(&machine)?;
        drop(store);
        if !result? {
            return Ok(());
        }
        machine = Machine::new(machine.into_cartridge());
    }
}
