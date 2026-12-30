use super::{Action, ArtFile, Menu, Outcome, Phase, Sheet, Target};

impl Menu {
    pub(super) fn action(&mut self, mut target: Target) -> Action {
        use Target::*;
        if target == Options {
            return Action::Host(Outcome::Close(false));
        }
        if self.pending {
            return Action::Stay;
        }
        if self.sheet == Sheet::Credits {
            match target {
                Apply | Down | Next if self.page + 1 < self.pages() => self.page += 1,
                Apply | Cancel if self.zip_focus.is_some() => self.open(Sheet::Packs, 4),
                Apply | Cancel => self.open(Sheet::Visuals, 5),
                Up | Previous => self.page = self.page.saturating_sub(1),
                _ => {}
            }
            return Action::Stay;
        }
        if matches!(self.sheet, Sheet::Visuals | Sheet::Packs) && target != Source {
            self.fresh = false;
        }
        if let Row { index, previous } = target {
            if !self.rows().contains(&index) {
                return Action::Stay;
            }
            self.focus = index;
            target = match (self.sheet, index) {
                (Sheet::Main, 4) | (Sheet::Visuals | Sheet::Packs, 1..=2) => {
                    if previous {
                        Previous
                    } else {
                        Next
                    }
                }
                _ => Apply,
            };
        }
        if matches!(target, Up | Down) {
            let rows = self.rows();
            if let Some(i) = rows.iter().position(|&n| n == self.focus) {
                self.focus = rows[if target == Up {
                    (i + rows.len() - 1) % rows.len()
                } else {
                    (i + 1) % rows.len()
                }];
            }
            return Action::Stay;
        }
        match (self.sheet, target, self.focus) {
            (Sheet::Main, Cancel, _) => return Action::Host(Outcome::Close(false)),
            (Sheet::Main, Apply, 4) => return Action::Host(Outcome::Close(true)),
            (Sheet::Main, Previous | Next, 4) => return Action::Host(Outcome::ToggleRhythm),
            (Sheet::Main, Apply | Next, 5) => self.first_choice(),
            (Sheet::Visuals, Cancel, _) => self.open(Sheet::Main, 5),
            (Sheet::Visuals | Sheet::Packs, Previous | Next, 1) => {
                self.setting_error = false;
                self.faces = (self.faces + if target == Previous { 2 } else { 1 }) % 3;
            }
            (Sheet::Visuals | Sheet::Packs, Previous | Next, 2) => {
                self.setting_error = false;
                self.sprites = !self.sprites;
            }
            (Sheet::Visuals | Sheet::Packs, Apply, 1..=2) => return Action::Apply,
            (Sheet::Visuals, Source, _) => {
                self.zip_focus = Some(self.focus);
                self.open(Sheet::Packs, 3);
            }
            (Sheet::Packs, Cancel, _) => {
                let previous = self.zip_focus.take().unwrap_or(3);
                self.open(Sheet::Visuals, previous);
                if !self.rows().contains(&self.focus) {
                    self.first_choice();
                }
            }
            (Sheet::Visuals, Apply, 3) => return Action::Browse,
            (Sheet::Visuals, Apply, 4) | (Sheet::Packs, Apply, 3) if self.transfer().is_some() => {
                self.progress();
            }
            (Sheet::Visuals, Apply, 4) | (Sheet::Packs, Apply | Source, 3)
                if !matches!(self.state.phase, Phase::Saving | Phase::Loading)
                    && self.transfer().is_none() =>
            {
                return if self.sheet == Sheet::Visuals {
                    Action::Install(ArtFile::Zip)
                } else if target == Source {
                    Action::Install(ArtFile::Pack)
                } else {
                    Action::Update
                };
            }
            (Sheet::Visuals, Apply, 5) | (Sheet::Packs, Apply, 4) => self.open(Sheet::Credits, 0),
            (Sheet::Transfer, Cancel, _) => self.back_from_transfer(),
            (Sheet::Transfer, Apply, _) if self.state.phase == Phase::Verifying => {
                self.back_from_transfer();
            }
            (Sheet::Transfer, Apply, 2) if self.state.phase == Phase::Downloading => {
                return Action::Pause;
            }
            (Sheet::Transfer, Apply, 2) => return Action::Resume,
            (Sheet::Transfer, Apply, 3) => return Action::Cancel,
            _ => {}
        }
        Action::Stay
    }
}
