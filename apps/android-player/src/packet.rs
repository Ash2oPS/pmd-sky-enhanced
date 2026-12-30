//! Versioned transient transport between the engine owner and its Java hosts.
//! No addresses, file operations or Java references. All offsets are in i32s.
use sky_art::render::{FACE, Portraits};
use sky_nds::machine::Machine;
use sky_nds::video::presentation::{
    DECOR_LEN, DisplayList, Focus, Kind, MAX_QUADS, TextStatus, Transcript, WindowKind,
};

pub const COMMANDS: usize = MAX_QUADS * 10;
pub const CAPACITY: usize = 16384 + 224 * 13 + 24 * FACE + DECOR_LEN;
const HEADER: usize = 64;
const ITEM: usize = 40;
const GLYPH: usize = 7;
const VERSION: i32 = 2;
// Worst-case transcript, font, 20 window faces, 4 board faces and decor.
// The optional 3-word receipt fits inside the existing v2 capacity.
const BODY_LIMIT: usize = HEADER + 20 * ITEM + 2048 * GLYPH + 224 * 13 + 24 * FACE + DECOR_LEN;
const _: () = assert!(BODY_LIMIT + 3 <= CAPACITY);

pub struct Packet {
    pub commands: Box<[i32]>,
    info: Box<[i32]>,
    len: usize,
}

impl Default for Packet {
    fn default() -> Self {
        Self {
            commands: vec![0; COMMANDS].into_boxed_slice(),
            info: vec![0; CAPACITY].into_boxed_slice(),
            len: 0,
        }
    }
}

impl Packet {
    /// Append the requested autosave receipt only after the last visual.
    /// Unmodified readers keep the old packet length and PCM return value.
    pub fn notice(&mut self, status: sky_nds::storage::AutoStatus, revision: u64) -> bool {
        if !(HEADER..=BODY_LIMIT).contains(&self.len) {
            return false;
        }
        let end = self.len + 3;
        let Some(tail) = self.info.get_mut(self.len..end) else {
            return false;
        };
        tail.copy_from_slice(&[
            i32::from(sky_nds::selection::notice::code(status)),
            revision as i32,
            (revision >> 32) as i32,
        ]);
        self.len = end;
        true
    }

    pub fn info(&self) -> &[i32] {
        &self.info[..self.len]
    }

    pub fn clear(&mut self) {
        self.info[..self.len].fill(0);
        self.len = 0;
    }

    pub fn encode(&mut self, stage: Option<&DisplayList>, due: u64, lost: u64) -> bool {
        self.clear();
        let data = &mut self.info;
        data[..HEADER].fill(0);
        data[0] = VERSION;
        data[1] = due as i32;
        data[2] = (due >> 32) as i32;
        data[3] = lost.min(i32::MAX as u64) as i32;
        self.len = HEADER;
        let Some(list) = stage else {
            return true;
        };
        let (_, width, height) = list.atlas();
        let commands = list.quads();
        if commands.len() > MAX_QUADS {
            return false;
        }
        data[4] = width as i32;
        data[5] = height as i32;
        data[6] = commands.len() as i32;
        data[7] = match list.stats().kind {
            Kind::Original => 0,
            Kind::Ground => 1,
            Kind::Dungeon => 2,
        };
        for (quad, to) in commands.iter().zip(self.commands.as_chunks_mut::<10>().0) {
            to.copy_from_slice(&quad.data);
            if to[4..6] != to[6..8] {
                data[8] = 1;
            }
        }
        // The last command remains the window mask. Reposition only the
        // independently proven 8-row HUD, retaining native hit coordinates.
        if let Some((x, y)) = list.hud_anchor() {
            let Some(n) = commands.len().checked_sub(2) else {
                return false;
            };
            let hud = &mut self.commands[n * 10..n * 10 + 10];
            if hud[0] != 264 || hud[2..4] != [248, 8] {
                return false;
            }
            hud[4..8].copy_from_slice(&[x, y, x, y]);
            data[44] = y + hud[9];
        }
        data[9..13].copy_from_slice(&list.original_rect());
        let details = list.readout();
        data[13] = i32::from(details.map().is_some());
        data[40] = i32::from(list.world_map());
        data[41] = i32::from(list.native_layers().is_some());
        data[43] = match list.role() {
            Kind::Original => 0,
            Kind::Ground => 1,
            Kind::Dungeon => 2,
        };
        data[45] = i32::from(list.stats().translucent > 0);
        data[46] = i32::from(list.stats().pending_scroll);
        data[47] = i32::from(list.stats().sprinting);
        let lighting = list.stats();
        data[60] = i32::from(lighting.outlines + lighting.shadows != 0);
        data[61] = lighting.outlines as i32;
        data[62] = lighting.shadows as i32;
        data[63] = lighting.ambient as i32;
        if let Some(rows) = details.team_rows() {
            data[48] = 1 + i32::from(details.secondary_map());
            data[49..53].copy_from_slice(&rows);
        }
        (data[14], data[15]) = details
            .marker()
            .map_or((-1, -1), |(x, y)| (x as i32, y as i32));
        if let Some(party) = details.party() {
            data[16] = i32::from(party.floor);
            for (slot, member) in data[20..40]
                .as_chunks_mut::<5>()
                .0
                .iter_mut()
                .zip(party.members)
            {
                if let Some(p) = member {
                    slot.copy_from_slice(&[
                        i32::from(p.kind),
                        i32::from(p.leader),
                        i32::from(p.level),
                        i32::from(p.hp),
                        i32::from(p.max_hp),
                    ]);
                }
            }
        }
        let Some(end) = encode_windows(list.transcript(), data) else {
            data.fill(0);
            self.len = 0;
            return false;
        };
        self.len = end;
        if let Some(face) = list.transcript().face() {
            let Some(dest) = data.get_mut(end..end + face.len()) else {
                return false;
            };
            for (v, &mask) in dest.iter_mut().zip(face) {
                *v = i32::from(mask);
            }
            data[42] = end as i32;
            self.len += face.len();
        }
        true
    }
    fn append(&mut self, values: &[u32]) -> Option<i32> {
        let start = self.len;
        let end = start.checked_add(values.len())?;
        let dst = self.info.get_mut(start..end)?;
        for (d, v) in dst.iter_mut().zip(values) {
            *d = *v as i32;
        }
        self.len = end;
        Some(start as i32)
    }

    /// The suffix is optional and belongs to this frame, including a complete
    /// room for a consumer that skipped the first frame after a theme change.
    pub fn visuals(
        &mut self,
        machine: &Machine,
        list: &DisplayList,
        art: &mut Portraits,
    ) -> Option<()> {
        let details = list.readout();
        if let Some((expressions, pixels)) = art.sample(machine, details) {
            self.info[53] = self.append(pixels)?;
            self.info[54..58].copy_from_slice(&expressions);
            if let Some((revision, room)) = details.decor() {
                self.info[58] = self.append(room)?;
                self.info[59] = revision as i32;
            }
        }
        for (i, w) in list.transcript().windows().iter().enumerate() {
            if let Some(request) = w.portrait
                && w.replaceable
                && let Some(pixels) = art.replacement(machine, request)
            {
                self.info[HEADER + i * ITEM + 34] = self.append(pixels)?;
            }
        }
        Some(())
    }
}

fn encode_windows(model: &Transcript, data: &mut [i32]) -> Option<usize> {
    let count = model.windows().len();
    let mut end = HEADER + count * ITEM;
    if count > 20 || end > data.len() {
        return None;
    }
    data[17] = i32::from(model.complete(0));
    data[18] = i32::from(model.complete(1));
    data[19] = count as i32;
    for (number, w) in model.windows().iter().enumerate() {
        let start = HEADER + number * ITEM;
        let at = &mut data[start..start + ITEM];
        at.fill(0);
        at[0] = i32::from(w.id);
        at[1] = i32::from(w.top);
        at[2] = match w.kind {
            WindowKind::ParentMenu => 1,
            WindowKind::SimpleMenu => 2,
            WindowKind::AdvancedMenu => 3,
            WindowKind::OptionsMenu => 4,
            WindowKind::InventoryMenu => 5,
            WindowKind::TeamSelection => 6,
            WindowKind::ScrollBox => 7,
            WindowKind::Dialogue => 8,
            WindowKind::Portrait => 9,
            WindowKind::Text => 10,
            WindowKind::AreaName => 11,
            WindowKind::Controls => 12,
            WindowKind::Alert => 13,
            WindowKind::AdvancedText => 14,
            WindowKind::Rank => 15,
        };
        at[3] = match w.status {
            TextStatus::Rejected => 0,
            TextStatus::Exact => 1,
            TextStatus::NonText => 2,
        };
        at[4..8].copy_from_slice(&w.frame);
        at[8..12].copy_from_slice(&w.content);
        at[12..16].copy_from_slice(&w.backdrop);
        at[16] = w.parent.map_or(-1, i32::from);
        at[17] = match w.focus {
            Some(Focus::Active) => 1,
            Some(Focus::Parent) => 2,
            None => 0,
        };
        (at[18], at[19]) = w.cursor.unwrap_or((-1, -1));
        if let Some(m) = w.menu {
            at[20..27].copy_from_slice(
                &[
                    m.first_y, m.step_q8, m.selected, m.visible, m.capacity, m.page, m.total,
                ]
                .map(i32::from),
            );
        }
        let glyphs = model.glyphs(w);
        at[27] = end as i32;
        at[28] = glyphs.len() as i32;
        at[29] = w.lines as i32;
        at[30] = w.ink as i32;
        at[31] = w.decorations as i32;
        at[32] = i32::from(w.engine);
        at[33] = i32::from(w.box_type);
        for g in glyphs {
            data.get_mut(end..end + GLYPH)?.copy_from_slice(&[
                g.unicode as i32,
                g.x,
                g.y,
                i32::from(g.advance),
                i32::from(g.color),
                i32::from(g.run),
                g.argb.unwrap_or(0) as i32,
            ]);
            end += GLYPH;
        }
    }
    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_receipt_fits_the_maximum_body_and_preserves_every_original_word() {
        use sky_nds::storage::AutoStatus::{Failed, Idle, Saved, Saving};
        let mut p = Packet::default();
        assert_eq!(CAPACITY - BODY_LIMIT, 1_184);
        assert!(!p.notice(Saved, 10));
        for (n, status) in [Idle, Saving, Saved, Failed].into_iter().enumerate() {
            assert!(p.encode(None, 0, 0));
            let original = p.info().to_vec();
            assert_eq!(original.len(), HEADER);
            assert!(p.notice(status, 0xfedc_ba98_7654_3210));
            assert_eq!(&p.info()[..HEADER], original.as_slice());
            assert_eq!(
                &p.info()[HEADER..],
                &[n as i32, 0x7654_3210, 0xfedc_ba98u32 as i32]
            );
        }
        p.len = BODY_LIMIT;
        p.info[..BODY_LIMIT].fill(123);
        assert!(p.notice(Saved, u64::MAX));
        assert_eq!(p.info().len(), BODY_LIMIT + 3);
        assert!(p.info()[..BODY_LIMIT].iter().all(|&x| x == 123));
        assert_eq!(&p.info()[BODY_LIMIT..], &[2, -1, -1]);
        assert!(!p.notice(Failed, 0));
        p.clear();
        assert!(p.info.iter().all(|&x| x == 0));
        p.len = BODY_LIMIT + 1;
        assert!(!p.notice(Saving, 0));
        p.len = HEADER;
        p.info = vec![0; HEADER + 2].into_boxed_slice();
        assert!(!p.notice(Saved, 1));
        assert_eq!(p.info().len(), HEADER);
    }
    #[test]
    fn versioned_stamp_roundtrips_and_no_panel_metadata_survives_disabling() {
        let mut p = Packet::default();
        let list = DisplayList::new();
        assert_eq!(p.commands.len(), MAX_QUADS * 10);
        let tag = 0x7123_4567_fedc_ba98_u64;
        assert!(p.encode(Some(&list), tag, u64::MAX));
        let data = p.info();
        assert_eq!(data.len(), 64);
        assert_eq!(data[0], VERSION);
        assert_eq!((data[2] as u64) << 32 | u64::from(data[1] as u32), tag);
        assert_eq!(data[3], i32::MAX);
        assert_eq!(&data[14..16], &[-1, -1]);
        assert!(p.encode(None, 0, 0));
        assert!(p.info()[1..].iter().all(|&x| x == 0));
        p.clear();
        assert!(p.info().is_empty());
        assert!(p.info.iter().all(|&x| x == 0));
    }
    #[test]
    fn reject_an_incomplete_destination() {
        let view = Transcript::new();
        assert!(encode_windows(&view, &mut [0; HEADER - 1]).is_none());
        assert_eq!(encode_windows(&view, &mut [0; HEADER]), Some(HEADER));
    }
}
