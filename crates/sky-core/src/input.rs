//! Headless native-screen geometry and touch capture. Coordinates are local
//! physical pixels after host rotation and insets. One router owns a session.

const WIDTH: u16 = 256;
const HEIGHT: u16 = 192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Main,
    Info,
}

const ROLES: [Role; 2] = [Role::Main, Role::Info];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrangement {
    Single,
    SideBySide,
    Stacked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    pub left: u16,
    pub top: u16,
    pub scale: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    views: [Option<Viewport>; 2],
}

impl Layout {
    /// Center the whole composition. An odd spare pixel stays on the right or bottom.
    /// Return None if the native image cannot fit at an integer scale.
    pub fn fit(width: u16, height: u16, arrangement: Arrangement, first: Role) -> Option<Self> {
        let (cols, rows) = match arrangement {
            Arrangement::Single => (1, 1),
            Arrangement::SideBySide => (2, 1),
            Arrangement::Stacked => (1, 2),
        };
        let w = WIDTH * cols;
        let h = HEIGHT * rows;
        let scale = (width / w).min(height / h);
        if scale == 0 {
            return None;
        }
        let left = (width - w * scale) / 2;
        let top = (height - h * scale) / 2;
        let mut views = [None; 2];
        views[first as usize] = Some(Viewport { left, top, scale });
        if arrangement != Arrangement::Single {
            views[1 - first as usize] = Some(Viewport {
                left: left + (cols - 1) * WIDTH * scale,
                top: top + (rows - 1) * HEIGHT * scale,
                scale,
            });
        }
        Some(Self { views })
    }

    pub fn viewport(&self, role: Role) -> Option<Viewport> {
        self.views[role as usize]
    }

    /// Reject margins and negative positions. Never clamp onto an edge button.
    pub fn hit(&self, point: (i32, i32)) -> Option<(Role, (u8, u8))> {
        let x = u16::try_from(point.0).ok()?;
        let y = u16::try_from(point.1).ok()?;
        ROLES.into_iter().find_map(|role| {
            let view = self.viewport(role)?;
            let x = x.checked_sub(view.left)? / view.scale;
            let y = y.checked_sub(view.top)? / view.scale;
            (x < WIDTH && y < HEIGHT).then_some((role, (x as u8, y as u8)))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    Primary,
    Secondary,
}

/// Stamp events at capture time. Never refresh an old event's token on delivery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    output: Output,
    generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointer {
    /// Host-defined connection identity, renewed on device reconnection.
    pub device: u64,
    /// Stable contact ID during the gesture, not the current array index.
    pub id: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase<P> {
    Down(P),
    Move(P),
    Up(P),
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    pub role: Role,
    pub pointer: Pointer,
    pub phase: Phase<(u8, u8)>,
}

struct Panel {
    token: Token,
    layout: Layout,
    held: [Option<Pointer>; 2],
}

impl Panel {
    fn cancel(&mut self, role: Role) -> Option<Touch> {
        let pointer = self.held[role as usize].take()?;
        Some(Touch {
            role,
            pointer,
            phase: Phase::Cancel,
        })
    }

    fn route(&mut self, pointer: Pointer, phase: Phase<(i32, i32)>) -> Option<Touch> {
        let captured = ROLES
            .into_iter()
            .find(|&r| self.held[r as usize] == Some(pointer));
        let (role, phase) = match phase {
            Phase::Down(point) => {
                if captured.is_some() {
                    return None; // repeated press
                }
                let (role, native) = self.layout.hit(point)?;
                if let Some(active) = self.held[role as usize] {
                    if active.device != pointer.device {
                        return None; // Another device cannot steal this capture.
                    }
                    // A second finger cancels the tentative single-pointer click.
                    return self.cancel(role);
                }
                self.held[role as usize] = Some(pointer);
                (role, Phase::Down(native))
            }
            Phase::Move(point) | Phase::Up(point) => {
                let role = captured?;
                let Some((_, native)) = self.layout.hit(point).filter(|(hit, _)| *hit == role)
                else {
                    return self.cancel(role);
                };
                if matches!(phase, Phase::Up(_)) {
                    self.held[role as usize] = None;
                    (role, Phase::Up(native))
                } else {
                    (role, Phase::Move(native))
                }
            }
            Phase::Cancel => return self.cancel(captured?),
        };
        Some(Touch {
            role,
            pointer,
            phase,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    Occupied,
    Stale,
    GenerationExhausted,
}

/// Two independent outputs, at most one owner and one native pointer per role.
#[derive(Default)]
pub struct Router {
    panels: [Option<Panel>; 2],
    generation: u64,
}

impl Router {
    /// Detach before replacing or swapping a layout. Even identical dimensions
    /// on the same output receive a new token. Never wrap an old generation.
    pub fn attach(&mut self, output: Output, layout: Layout) -> Result<Token, InputError> {
        for active in self.panels.iter().flatten() {
            if active.token.output == output
                || ROLES.into_iter().any(|role| {
                    active.layout.viewport(role).is_some() && layout.viewport(role).is_some()
                })
            {
                return Err(InputError::Occupied);
            }
        }
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or(InputError::GenerationExhausted)?;
        let token = Token {
            output,
            generation: self.generation,
        };
        self.panels[output as usize] = Some(Panel {
            token,
            layout,
            held: [None; 2],
        });
        Ok(token)
    }

    fn panel(&mut self, token: Token) -> Result<&mut Panel, InputError> {
        self.panels[token.output as usize]
            .as_mut()
            .filter(|panel| panel.token == token)
            .ok_or(InputError::Stale)
    }

    /// Submit ordered events from a live connection. None means ignored.
    /// A competing finger can cancel the first, so use the returned pointer.
    pub fn route(
        &mut self,
        token: Token,
        pointer: Pointer,
        phase: Phase<(i32, i32)>,
    ) -> Result<Option<Touch>, InputError> {
        Ok(self.panel(token)?.route(pointer, phase))
    }

    /// A platform gesture cancel applies to all of its pointers. Use None for
    /// loss of focus on this output. Consume the returned cancellations once.
    pub fn cancel(
        &mut self,
        token: Token,
        device: Option<u64>,
    ) -> Result<[Option<Touch>; 2], InputError> {
        let panel = self.panel(token)?;
        Ok(ROLES.map(|role| {
            let pointer = panel.held[role as usize]?;
            if device.is_some_and(|id| pointer.device != id) {
                return None;
            }
            panel.cancel(role)
        }))
    }

    pub fn detach(&mut self, token: Token) -> Result<[Option<Touch>; 2], InputError> {
        let cancelled = self.cancel(token, None)?;
        self.panels[token.output as usize] = None;
        Ok(cancelled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Arrangement::*;
    use InputError::*;
    use Output::*;
    use Phase::*;
    use Role::*;

    const FINGER: Pointer = Pointer { device: 1, id: 8 };

    #[test]
    fn thor_and_composite_views_round_trip_every_native_pixel_in_both_orders() {
        for (w, h, kind, left, top, scale) in [
            (1920, 1080, Single, 320, 60, 5),
            (1240, 1080, Single, 108, 156, 4),
            (1920, 1080, SideBySide, 192, 252, 3),
            (1240, 1080, SideBySide, 108, 348, 2),
            (1080, 1920, Stacked, 28, 192, 4),
            (1080, 1240, Stacked, 156, 44, 3),
        ] {
            for first in ROLES {
                let layout = Layout::fit(w, h, kind, first).unwrap();
                for role in ROLES {
                    if kind == Single && role != first {
                        assert_eq!(layout.viewport(role), None);
                        continue;
                    }
                    let mut x0 = left;
                    let mut y0 = top;
                    if first != role {
                        if kind == SideBySide {
                            x0 += 256 * scale;
                        }
                        if kind == Stacked {
                            y0 += 192 * scale;
                        }
                    }
                    assert_eq!(
                        layout.viewport(role),
                        Some(Viewport {
                            left: x0,
                            top: y0,
                            scale
                        })
                    );
                    for y in 0..192 {
                        for x in 0..256 {
                            let center = (
                                i32::from(x0 + x * scale + scale / 2),
                                i32::from(y0 + y * scale + scale / 2),
                            );
                            assert_eq!(layout.hit(center), Some((role, (x as u8, y as u8))));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn half_open_edges_odd_margins_and_extreme_sizes() {
        let single = Layout::fit(1921, 1081, Single, Main).unwrap();
        assert_eq!(single.hit((320, 60)), Some((Main, (0, 0))));
        assert_eq!(single.hit((1599, 1019)), Some((Main, (255, 191))));
        for point in [
            (319, 60),
            (320, 59),
            (1600, 60),
            (320, 1020),
            (i32::MIN, 0),
            (i32::MAX, 75),
        ] {
            assert_eq!(single.hit(point), None);
        }
        assert!(Layout::fit(255, 192, Single, Main).is_none());
        assert!(Layout::fit(511, 192, SideBySide, Main).is_none());
        assert!(Layout::fit(256, 383, Stacked, Main).is_none());
        assert!(Layout::fit(0, 0, Single, Info).is_none());
        for kind in [Single, Stacked, SideBySide] {
            assert!(Layout::fit(u16::MAX, u16::MAX, kind, Main).is_some());
        }
    }

    #[test]
    fn replacement_rejects_stale_events_and_keeps_other_panel_alive() {
        let mut r = Router::default();
        let top = r
            .attach(Primary, Layout::fit(1920, 1080, Single, Main).unwrap())
            .unwrap();
        let layout = Layout::fit(1240, 1080, Single, Info).unwrap();
        let old = r.attach(Secondary, layout).unwrap();
        for token in [top, old] {
            assert!(r.route(token, FINGER, Down((620, 540))).unwrap().is_some());
        }
        assert_eq!(r.attach(Secondary, layout), Err(Occupied));
        let stopped = r.detach(old).unwrap();
        assert_eq!(
            stopped,
            [
                None,
                Some(Touch {
                    role: Info,
                    pointer: FINGER,
                    phase: Cancel
                })
            ]
        );
        assert_eq!(r.route(old, FINGER, Down((620, 540))), Err(Stale));
        let new = r.attach(Secondary, layout).unwrap();
        assert_ne!(new, old);
        r.route(new, FINGER, Down((620, 540))).unwrap();
        assert_eq!(r.detach(old), Err(Stale));
        assert_eq!(r.cancel(old, None), Err(Stale));
        assert_eq!(r.route(old, FINGER, Up((620, 540))), Err(Stale));
        for (token, role) in [(top, Main), (new, Info)] {
            assert_eq!(
                r.route(token, FINGER, Up((620, 540)))
                    .unwrap()
                    .unwrap()
                    .role,
                role
            );
            assert_eq!(r.route(token, FINGER, Up((620, 540))), Ok(None));
        }
    }

    #[test]
    fn crossing_the_seam_cancels_without_activating_the_neighbor() {
        let mut r = Router::default();
        let token = r
            .attach(Primary, Layout::fit(512, 192, SideBySide, Info).unwrap())
            .unwrap();
        let mut send = |phase| r.route(token, FINGER, phase).unwrap();
        assert_eq!(send(Down((255, 1))).unwrap().phase, Down((255, 1)));
        assert_eq!(send(Down((256, 1))), None);
        assert_eq!(
            send(Move((256, 1))),
            Some(Touch {
                role: Info,
                pointer: FINGER,
                phase: Cancel
            })
        );
        assert_eq!(send(Up((256, 1))), None);
        assert_eq!(send(Down((256, 1))).unwrap().role, Main);
        assert_eq!(send(Move((265, 5))).unwrap().phase, Move((9, 5)));
        assert_eq!(send(Up((-1, 1))).unwrap().phase, Cancel);
        assert_eq!(send(Up((260, 1))), None);
    }

    #[test]
    fn device_and_pointer_identity_scope_repeats_and_cancellations() {
        let mut r = Router::default();
        let layout = Layout::fit(256, 384, Stacked, Main).unwrap();
        let token = r.attach(Primary, layout).unwrap();
        assert_eq!(r.attach(Secondary, layout), Err(Occupied));
        let other = Pointer {
            device: 2,
            ..FINGER
        };
        let second = Pointer { id: 7, ..FINGER };
        r.route(token, FINGER, Down((0, 191))).unwrap();
        r.route(token, other, Down((0, 192))).unwrap();
        assert_eq!(r.route(token, second, Up((0, 191))), Ok(None));
        assert_eq!(
            r.cancel(token, Some(1)).unwrap().map(|t| t.map(|e| e.role)),
            [Some(Main), None]
        );
        assert_eq!(
            r.route(token, other, Up((0, 192))).unwrap().unwrap().phase,
            Up((0, 0))
        );
        r.route(token, FINGER, Down((1, 1))).unwrap();
        r.route(token, second, Down((2, 193))).unwrap();
        assert!(
            r.cancel(token, Some(1))
                .unwrap()
                .iter()
                .all(Option::is_some)
        );
        assert_eq!(r.cancel(token, None), Ok([None; 2]));
        r.route(token, FINGER, Down((0, 0))).unwrap();
        let pinch = r.route(token, second, Down((1, 1))).unwrap().unwrap();
        assert_eq!(
            pinch,
            Touch {
                role: Main,
                pointer: FINGER,
                phase: Cancel
            }
        );
        assert_eq!(r.route(token, FINGER, Up((0, 0))), Ok(None));
        assert_eq!(r.route(token, second, Up((1, 1))), Ok(None));
    }

    #[test]
    fn another_device_cannot_steal_a_capture_and_cancel_is_idempotent() {
        let mut r = Router::default();
        let token = r
            .attach(Primary, Layout::fit(1920, 1080, Single, Main).unwrap())
            .unwrap();
        let mouse = Pointer {
            device: 19,
            ..FINGER
        };
        assert_eq!(r.route(token, FINGER, Down((319, 60))), Ok(None));
        assert_eq!(r.route(token, FINGER, Move((320, 60))), Ok(None));
        r.route(token, FINGER, Down((320, 60))).unwrap();
        assert_eq!(r.route(token, mouse, Down((320, 60))), Ok(None));
        assert_eq!(r.route(token, mouse, Cancel), Ok(None));
        assert_eq!(
            r.route(token, FINGER, Cancel).unwrap().unwrap().phase,
            Cancel
        );
        assert_eq!(r.route(token, FINGER, Cancel), Ok(None));
        assert_eq!(r.route(token, FINGER, Up((320, 60))), Ok(None));
        assert!(r.route(token, mouse, Down((320, 60))).unwrap().is_some());
        assert!(r.cancel(token, None).unwrap()[0].is_some());
    }

    #[test]
    fn two_surfaces_can_fall_back_to_one_and_reopen_in_reverse() {
        let mut r = Router::default();
        let single = |role| Layout::fit(1920, 1080, Single, role).unwrap();
        let upper = r.attach(Primary, single(Main)).unwrap();
        let lower = r
            .attach(Secondary, Layout::fit(1240, 1080, Single, Info).unwrap())
            .unwrap();
        r.route(lower, FINGER, Down((960, 540))).unwrap();
        assert!(r.detach(lower).unwrap()[1].is_some());
        r.detach(upper).unwrap();
        let joined = r
            .attach(Primary, Layout::fit(1920, 1080, SideBySide, Main).unwrap())
            .unwrap();
        assert_eq!(r.route(lower, FINGER, Up((960, 540))), Err(Stale));
        assert_eq!(
            r.route(joined, FINGER, Down((960, 540)))
                .unwrap()
                .unwrap()
                .role,
            Info
        );
        assert!(r.detach(joined).unwrap()[1].is_some());
        let inverted = r.attach(Primary, single(Info)).unwrap();
        r.attach(Secondary, Layout::fit(1240, 1080, Single, Main).unwrap())
            .unwrap();
        assert_eq!(r.route(joined, FINGER, Up((960, 540))), Err(Stale));
        assert_eq!(r.route(inverted, FINGER, Up((960, 540))), Ok(None));
        let touch = r
            .route(inverted, FINGER, Down((960, 540)))
            .unwrap()
            .unwrap();
        assert_eq!((touch.role, touch.phase), (Info, Down((128, 96))));
    }

    #[test]
    fn generation_never_wraps() {
        let mut r = Router {
            generation: u64::MAX,
            ..Router::default()
        };
        assert_eq!(
            r.attach(Primary, Layout::fit(256, 192, Single, Main).unwrap()),
            Err(GenerationExhausted)
        );
    }
}
