//! Selection runs before any guest instruction. The UI thread never reads
//! the filesystem. A single reusable pair of panels moves to the worker while
//! it processes a decision, leaving the last good client image on screen.
mod input;
mod layout;
mod sleep;
#[cfg(test)]
mod tests;
use super::{Event, FOOTER_HEIGHT, Machine, NativeStore, Painter, Result, Window, opacity, win};
use super::{options, update::Updates};
use input::{Draft, InputState};
use layout::{Arrangement, Layout};
use sky_nds::selection::{BOTTOM_WIDTH, HEIGHT, Input, Menu, Outcome, TOP_WIDTH};
use std::{
    io,
    path::Path,
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
    thread,
    time::Instant,
};
#[cfg(test)]
pub(super) use tests::test_launch;

struct Frame {
    menu: Menu,
    single: bool,
    draft: Option<Draft>,
    sleep: sleep::Animation,
    faces: sleep::Expressions,
    top: Vec<u32>,
    bottom: Vec<u32>,
}

impl Frame {
    fn new(home: &Path, art_root: &Path, machine: &Machine) -> Self {
        Self {
            menu: sky_art::render::player_menu_with_art(home, art_root, machine),
            single: false,
            draft: None,
            sleep: sleep::Animation::default(),
            faces: sleep::Expressions::default(),
            top: vec![0; TOP_WIDTH * HEIGHT],
            bottom: vec![0; BOTTOM_WIDTH * HEIGHT],
        }
    }

    fn paint_name(&mut self) {
        if let Some(editor) = &self.draft {
            self.menu
                .draw_name(&mut self.top, &editor.text, editor.caret, editor.selected);
        }
    }

    fn draw(&mut self, machine: &Machine) -> bool {
        if !self.menu.draw(
            machine,
            self.single,
            win::utc_offset_minutes(),
            &mut self.top,
            &mut self.bottom,
        ) {
            return false;
        }
        match self.menu.editing() {
            Some(label) if self.draft.is_none() => self.draft = Some(Draft::new(label)),
            None => self.draft = None,
            _ => {}
        }
        self.paint_name();
        self.sleep.prepare(&self.menu);
        self.faces.prepare(&self.menu);
        true
    }

    fn input(&mut self, input: Input, machine: &mut Machine) -> Outcome {
        let command = match (input, &self.draft) {
            (Input::Confirm, Some(d)) => Input::Rename(d.text.clone()),
            (other, _) => other,
        };
        self.menu.handle(command, machine)
    }
}

struct Request {
    frame: Box<Frame>,
    input: Option<Input>,
}

enum Reply {
    Drawn(Box<Frame>),
    Exit(Option<NativeStore>),
}

fn engine(
    home: &Path,
    machine: &mut Machine,
    rx: Receiver<Request>,
    tx: SyncSender<Reply>,
    updates: Option<&Updates>,
    settings: &Path,
) {
    let mut frame = Box::new(Frame::new(home, settings, machine));
    let path = settings.join("desktop-options.v1");
    let mut realtime = options::read(&path);
    let mut draft = realtime;
    loop {
        frame.menu.set_realtime(draft);
        if let Some(updates) = updates {
            updates.refresh(&mut frame.menu);
        }
        if !frame.draw(machine) || tx.send(Reply::Drawn(frame)).is_err() {
            return;
        }
        let Ok(next) = rx.recv() else { return };
        frame = next.frame;
        let Some(input) = next.input else { continue };
        let result = match frame.input(input, machine) {
            Outcome::Play(store) => Some(store),
            Outcome::Quit => None,
            Outcome::Stay => {
                if let Some((4, step)) = frame.menu.take_setting() {
                    if step != 0 {
                        draft = !draft;
                    } else if draft != realtime && options::save(&path, draft).is_ok() {
                        realtime = draft;
                    }
                }
                if !frame.menu.in_options() {
                    draft = realtime;
                }
                if let Some(cmd) = frame.menu.take_update_command()
                    && updates.is_some_and(|u| u.act(cmd))
                {
                    None
                } else {
                    continue;
                }
            }
        };
        let _ = tx.send(Reply::Exit(result));
        return;
    }
}

struct Client {
    size: (u16, u16),
    layout: Layout,
    painter: Painter,
}

impl Client {
    fn render(
        frame: &Frame,
        style: Arrangement,
        swap: bool,
        size: (u16, u16),
        client: &mut Option<Self>,
    ) -> Result<()> {
        let w = usize::from(size.0);
        let h = usize::from(size.1.saturating_sub(FOOTER_HEIGHT));
        let layout = style.fit(w, h, swap);
        if client.as_ref().is_none_or(|v| v.size != size) {
            *client = Some(Client {
                size,
                layout,
                painter: Painter::for_selection(size.0, size.1)?,
            })
        }
        if let Some(view) = client {
            view.layout = layout;
            let surface = view.painter.menu_canvas();
            surface.fill(0xff0d121d);
            layout.first.draw(&frame.top, TOP_WIDTH, surface, w);
            if let Some(lower) = layout.second {
                lower.draw(&frame.bottom, BOTTOM_WIDTH, surface, w)
            }
        }
        Ok(())
    }
}

pub(super) fn choose(
    window: &Window,
    home: &Path,
    machine: &mut Machine,
    updates: &Updates,
    settings: &Path,
) -> Result<Option<NativeStore>> {
    thread::scope(|scope| {
        let (send, requests) = mpsc::sync_channel(1);
        let (post, replies) = mpsc::sync_channel(1);
        let worker = thread::Builder::new()
            .name("sky-selector".into())
            .spawn_scoped(scope, move || {
                engine(home, machine, requests, post, Some(updates), settings)
            })?;
        let result = run(window, send, replies, updates);
        worker
            .join()
            .map_err(|_| io::Error::other("selector stopped"))?;
        result
    })
}

// Reuse the window's normal ramp for entering and leaving the version
// sheet, with the same 78% lower bound as the Android selection overlay.
fn ramp_value(start: u8, opening: bool, progress: u8) -> u8 {
    let start = u16::from(start);
    let step = u16::from(progress);
    if opening {
        (start + (255 - start) * step / 255) as u8
    } else {
        (start - start * step / 255) as u8
    }
}

fn run(
    window: &Window,
    send: SyncSender<Request>,
    replies: Receiver<Reply>,
    updates: &Updates,
) -> Result<Option<NativeStore>> {
    let wake = win::Wake::new();
    let mut style = Arrangement::Pair;
    let mut swap = false;
    window.opacity(0);
    window.fit(style.size(), 2, None)?;
    let mut client: Option<Client> = None;
    let mut ready: Option<Box<Frame>> = None;
    let mut ramp = None;
    let mut page = (false, false, false);
    let mut from = 0;
    let mut last_alpha = 0;
    let mut leaving = None;
    let mut input = InputState::default();
    let mut dirty = true;
    loop {
        let mut redraw = false;
        if ready.is_none() && leaving.is_none() {
            match replies.try_recv() {
                Ok(Reply::Drawn(frame)) => {
                    let next = (
                        frame.menu.choosing_version(),
                        frame.menu.in_options(),
                        frame.menu.in_update(),
                    );
                    if page != next {
                        page = next;
                        from = last_alpha.min(199);
                        ramp = Some(Instant::now());
                    }
                    ready = Some(frame);
                    dirty = true
                }
                Ok(Reply::Exit(store)) => {
                    leaving = Some(store);
                    from = last_alpha;
                    ramp = Some(Instant::now())
                }
                Err(TryRecvError::Disconnected) => {
                    return Err("unable to draw save selection".into());
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let mut command = None;
        for _ in 0..128 {
            let editing = ready.as_ref().is_some_and(|f| f.draft.is_some());
            let Some(event) = win::selection(window, editing) else {
                break;
            };
            if matches!(event, Event::Close) {
                return Ok(None);
            }
            if leaving.is_some() {
                continue;
            }
            match event {
                Event::Redraw => redraw = true,
                Event::Resize => {
                    input.cancel();
                    dirty = true
                }
                Event::Lost => {
                    input.cancel();
                    command = None
                }
                Event::Cycle if window.active() => {
                    style = style.next();
                    window.fit(style.size(), 2, None)?;
                    input.cancel();
                    command = None;
                    dirty = true
                }
                Event::Swap if window.active() => {
                    swap = !swap;
                    input.cancel();
                    command = None;
                    dirty = true
                }
                e if window.active() && !dirty && command.is_none() => {
                    if let (Some(panel), Some(view)) = (&mut ready, &client) {
                        command = input.input(e, view.layout.first, panel);
                        if editing && matches!(e, Event::MenuKey(_) | Event::Character(_)) {
                            dirty = true;
                            break;
                        }
                    }
                }
                _ => {}
            }
            if command.is_some() {
                break;
            }
        }
        if leaving.is_none() {
            if window.active() {
                let pad = input.gamepad();
                if ready.is_some() && !dirty && command.is_none() {
                    command = pad
                }
            } else {
                input.cancel();
                command = None
            }
            if let Some(frame) = &mut ready {
                let single = style == Arrangement::Single;
                let interaction = frame.single != single || command.is_some();
                if interaction || (updates.changed() && !input.pressing()) {
                    frame.single = single;
                    let outgoing = ready.take().ok_or("lost selector ownership")?;
                    send.send(Request {
                        frame: outgoing,
                        input: command,
                    })
                    .map_err(|_| "selector worker closed")?;
                    if interaction {
                        input.cancel()
                    }
                } else {
                    let now = Instant::now();
                    let active = window.active();
                    dirty |= frame
                        .faces
                        .advance(&frame.menu, now, active, &mut frame.top);
                    dirty |= frame.sleep.advance(
                        &frame.menu,
                        now,
                        active,
                        frame.single,
                        &mut frame.top,
                        &mut frame.bottom,
                    );
                    if dirty && let Some(size) = window.size() {
                        Client::render(frame, style, swap, size, &mut client)?;
                        redraw = true;
                        dirty = false
                    }
                }
            }
        }
        if redraw && let Some(view) = &client {
            window.present(view.size, view.painter.pixels())?;
            if ramp.is_none() {
                window.show(true);
                ramp = Some(Instant::now());
            }
        }
        if let Some(start) = ramp {
            let alpha = opacity(start.elapsed());
            let next = ramp_value(from, leaving.is_none(), alpha);
            if next != last_alpha {
                window.opacity(next);
                last_alpha = next
            }
            if alpha == 255
                && let Some(result) = leaving.take()
            {
                return Ok(result);
            }
        }
        // Render work and keyboard repeat wake this loop independently.
        let delay = if ready.is_none() {
            2_000_000
        } else if last_alpha < 255 {
            8_000_000
        } else if window.active() {
            16_000_000
        } else {
            100_000_000
        };
        wake.wait(delay)
    }
}
