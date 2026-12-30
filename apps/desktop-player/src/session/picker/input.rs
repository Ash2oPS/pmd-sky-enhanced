use super::{Event, Frame, Input, layout::Box2};
use sky_core::input::Phase;
use sky_desktop::controls::Controls;

#[derive(Default)]
pub(super) struct InputState {
    press: Option<Press>,
    wheel: i32,
    pads: Controls,
    held: u16,
}
struct Press {
    from: (u32, u32),
    low: u32,
    high: u32,
    left: u32,
    right: u32,
    target: Option<usize>,
    bounds: Box2,
}

pub(super) struct Draft {
    pub text: String,
    pub caret: usize,
    pub selected: bool,
}
impl Draft {
    pub fn new(label: &str) -> Self {
        Self {
            text: label.to_owned(),
            caret: label.len(),
            selected: true,
        }
    }
    fn previous(&self) -> usize {
        self.text[..self.caret]
            .char_indices()
            .next_back()
            .map_or(0, |(at, _)| at)
    }
    fn next(&self) -> usize {
        self.caret
            + self.text[self.caret..]
                .chars()
                .next()
                .map_or(0, char::len_utf8)
    }
    fn clear_selection(&mut self) -> bool {
        if !self.selected {
            return false;
        }
        self.selected = false;
        self.caret = 0;
        self.text.clear();
        true
    }
    fn key(&mut self, event: Event) {
        match event {
            Event::Character(c)
                if c == 'œ' || c == 'Œ' || c == '’' || c == 'Ÿ' || (' '..='ÿ').contains(&c) =>
            {
                self.clear_selection();
                if self.text.chars().count() < 24 {
                    self.text.insert(self.caret, c);
                    self.caret += c.len_utf8();
                }
            }
            Event::MenuKey(code @ (8 | 46)) => {
                if !self.clear_selection() {
                    if code == 8 && self.caret != 0 {
                        self.caret = self.previous();
                        self.text.remove(self.caret);
                    } else if code == 46 && self.caret < self.text.len() {
                        self.text.remove(self.caret);
                    }
                }
            }
            Event::MenuKey(code @ (35..=37 | 39)) => {
                self.caret = match code {
                    35 => self.text.len(),
                    36 => 0,
                    37 if self.selected => 0,
                    37 => self.previous(),
                    _ => self.next(),
                };
                self.selected = false
            }
            _ => {}
        }
    }
}

impl InputState {
    pub fn pressing(&self) -> bool {
        self.press.is_some()
    }

    pub fn cancel(&mut self) {
        self.press = None;
        self.wheel = 0;
        self.held = 0;
        self.pads.focus(false);
    }

    pub fn gamepad(&mut self) -> Option<Input> {
        self.pads.focus(true);
        self.pads.poll_pads();
        let now = self.pads.sample().buttons;
        let edge = now & !self.held;
        self.held = now;
        if self.press.is_some() {
            return None;
        }
        match edge {
            1 => Some(Input::Confirm),
            2 => Some(Input::Back),
            8 => Some(Input::Options),
            16 => Some(Input::Right),
            32 => Some(Input::Left),
            64 => Some(Input::Up),
            128 => Some(Input::Down),
            256 => Some(Input::Details),
            1024 => Some(Input::Manage),
            2048 => Some(Input::New),
            _ => None,
        }
    }

    pub fn input(&mut self, event: Event, area: Box2, screen: &mut Frame) -> Option<Input> {
        match event {
            Event::MenuKey(13) => Some(Input::Confirm),
            Event::MenuKey(27) => Some(Input::Back),
            Event::MenuKey(_) | Event::Character(_) if screen.draft.is_some() => {
                if let Some(field) = &mut screen.draft {
                    field.key(event)
                }
                screen.paint_name();
                None
            }
            Event::MenuKey(code) => match code {
                38 => Some(Input::Up),
                40 => Some(Input::Down),
                37 | 33 => Some(Input::Left),
                39 | 34 => Some(Input::Right),
                32 | 65 => Some(Input::Confirm),
                66 => Some(Input::Back),
                88 => Some(Input::Manage),
                89 => Some(Input::New),
                82 => Some(Input::Details),
                112 => Some(Input::Options),
                _ => None,
            },
            Event::Wheel(by) => {
                self.press = None;
                self.wheel = self.wheel.saturating_add(by);
                let lines = (self.wheel / 120).clamp(-3, 3);
                self.wheel %= 120;
                (lines != 0).then_some(Input::Scroll(lines))
            }
            Event::Mouse(Phase::Down(point)) => {
                self.press = area.pixel(point).map(|from| Press {
                    from,
                    low: from.1,
                    high: from.1,
                    left: from.0,
                    right: from.0,
                    target: screen.menu.target(from.0, from.1),
                    bounds: area,
                });
                None
            }
            Event::Mouse(Phase::Cancel) => {
                self.press = None;
                None
            }
            Event::Mouse(Phase::Move(point)) => {
                if let Some(p) = &mut self.press {
                    if let Some((x, y)) = area.pixel(point) {
                        p.high = p.high.max(y);
                        p.low = p.low.min(y);
                        p.left = p.left.min(x);
                        p.right = p.right.max(x);
                        if p.target != screen.menu.target(x, y) {
                            p.target = None;
                        }
                    } else {
                        self.press = None
                    }
                }
                None
            }
            Event::Mouse(Phase::Up(point)) => {
                let press = self.press.take()?;
                if press.bounds != area {
                    return None;
                }
                let (x, y) = area.pixel(point)?;
                let (a, b) = press.from;
                if b < 888 && b.abs_diff(y) > 64 && a.abs_diff(x) < b.abs_diff(y) {
                    let distance = b as i32 - y as i32;
                    let steps = ((distance.unsigned_abs() + 104) / 208).clamp(1, 3);
                    return Some(Input::Scroll(distance.signum() * steps as i32));
                }
                if press.high - press.low > 48
                    || press.right - press.left > 48
                    || a.abs_diff(x) > 48
                    || b.abs_diff(y) > 48
                    || press.target.is_none()
                    || press.target != screen.menu.target(x, y)
                {
                    return None;
                }
                if screen.menu.rename_at(x, y) {
                    Some(Input::Confirm)
                } else {
                    Some(Input::Tap { x, y })
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_handles_french_and_limits_characters_not_bytes() {
        let mut d = Draft::new("Autre partie");
        for c in "Été".chars() {
            d.key(Event::Character(c))
        }
        assert_eq!(d.text, "Été");
        d.key(Event::MenuKey(37));
        d.key(Event::MenuKey(8));
        d.key(Event::Character('œ'));
        assert_eq!(d.text, "Éœé");
        d.key(Event::MenuKey(46));
        assert_eq!(d.text, "Éœ");
        d.key(Event::MenuKey(36));
        d.key(Event::MenuKey(8));
        d.key(Event::MenuKey(35));
        for _ in 0..28 {
            d.key(Event::Character('à'))
        }
        assert_eq!(d.text.chars().count(), 24);
        assert!(d.text.is_char_boundary(d.caret));
    }
}
