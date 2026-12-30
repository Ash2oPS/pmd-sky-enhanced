//! Offline artwork supplied alongside a profile. No path is taken from a pack.
//! Build the form index and validate complete files once, before the first tick.
#![forbid(unsafe_code)]
use sky_nds::machine::{ArtIdentity, Machine};
use std::io::Read;
use std::path::Path;

pub const FACE: usize = 40 * 40;
const ENTRY: usize = 8 + FACE * 4;
const MAX_COUNT: usize = crate::package::LOCAL_FACES;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Form(pub u16, pub u16);

#[derive(Clone)]
pub struct Forms {
    primary: [u16; 600],
    unique: [u16; 493],
    pub team: [Option<Form>; 4],
}

impl Forms {
    pub fn from_machine(machine: &Machine) -> Self {
        let mut result = Self {
            primary: [0; 600],
            unique: [0; 493],
            team: [None; 4],
        };
        for n in 1..600 {
            if let Some(id) = machine.art_identity(n) {
                result.insert(id);
            }
        }
        result
    }

    fn insert(&mut self, id: ArtIdentity) {
        self.primary[usize::from(id.primary)] = id.national;
        if let Some(slot) = self.unique.get_mut(usize::from(id.national)) {
            *slot = if *slot == 0 { id.primary } else { u16::MAX };
        }
    }

    // A preview never changes a native identity. Only the two artwork
    // consumers with a validated party position can opt into this lookup.
    fn preview(&self, bytes: &[u8]) -> Option<[Option<Form>; 4]> {
        let mut team = [None; 4];
        let input = std::str::from_utf8(bytes).ok()?;
        for line in input.lines() {
            let mut fields = line.split('\t');
            let mut number = || {
                let s = fields.next()?;
                if s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                s.parse::<u16>().ok()
            };
            let index = usize::from(number()?.checked_sub(1)?);
            let form = Form(number()?, number()?);
            let existing = *self.primary.get(usize::from(form.1))?;
            if fields.next().is_some()
                || !(493..=1025).contains(&form.0)
                || !(537..=551).contains(&form.1)
                || (existing != 0 && existing != form.0)
                || team
                    .iter()
                    .flatten()
                    .any(|&Form(n, p)| p == form.1 && n != form.0)
                || team.get_mut(index)?.replace(form).is_some()
            {
                return None;
            }
        }
        team.iter().any(Option::is_some).then_some(team)
    }

    pub(super) fn load_preview(&mut self, root: &Path) -> Option<()> {
        self.team = self.preview(&read_art(root, "team.tsv", 64)?)?;
        Some(())
    }

    pub fn valid(&self, form: Form) -> bool {
        let Form(n, p) = form;
        if n > 492 {
            return (493..=1025).contains(&n)
                && (537..=551).contains(&p)
                && (self.primary[usize::from(p)] == n || self.team.contains(&Some(form)));
        }
        n != 0
            && if p == 0 {
                (1..600).contains(&self.unique[usize::from(n)])
            } else {
                self.primary.get(usize::from(p)) == Some(&n)
            }
    }

    pub fn resolve(&self, kind: u16) -> Option<Form> {
        let p = match kind {
            1..=599 => kind,
            601..=1154 => kind - 600,
            _ => return None,
        };
        let n = self.primary[usize::from(p)];
        (n != 0).then_some(Form(n, p))
    }

    pub fn actor(&self, kind: u16, member: Option<u8>) -> Option<Form> {
        let native = self.resolve(kind)?;
        Some(
            member
                .and_then(|m| self.team.get(usize::from(m)).copied().flatten())
                .unwrap_or(native),
        )
    }
}

pub fn read_art(root: &Path, file: &str, limit: usize) -> Option<Vec<u8>> {
    let dir = root.join("art");
    if !dir.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let path = dir.join(file);
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > limit as u64 {
        return None;
    }
    let len = meta.len() as usize;
    let mut result = Vec::new();
    result.try_reserve_exact(len).ok()?;
    let mut input = std::fs::File::open(path).ok()?;
    result.resize(len, 0);
    input.read_exact(&mut result).ok()?;
    (input.read(&mut [0]).ok()? == 0).then_some(result)
}

fn key(record: &[u8]) -> (Form, u8) {
    (
        Form(
            u16::from_le_bytes([record[0], record[1]]),
            u16::from_le_bytes([record[2], record[3]]),
        ),
        record[4],
    )
}

pub struct Faces(Vec<u8>);

impl Faces {
    pub fn has_neutral(&self, form: Form) -> bool {
        self.lookup(form, 0).is_some()
    }

    pub fn open(root: &Path, forms: &Forms) -> Option<Self> {
        Self::parse(read_art(root, "faces.sky", 12 + MAX_COUNT * ENTRY)?, forms)
    }

    fn parse(bytes: Vec<u8>, forms: &Forms) -> Option<Self> {
        if !bytes.starts_with(b"SKYFACE1") {
            return None;
        }
        let count = u32::from_le_bytes(*bytes[8..].first_chunk::<4>()?) as usize;
        if !(1..=MAX_COUNT).contains(&count) || bytes.len() != 12 + count * ENTRY {
            return None;
        }
        let mut last = None;
        for entry in bytes[12..].as_chunks::<ENTRY>().0 {
            let code = key(entry);
            if !forms.valid(code.0)
                || code.1 >= 40
                || last.is_some_and(|p| p >= code)
                || !(1..=3).contains(&entry[5])
                || entry[6..8] != [0, 0]
            {
                return None;
            }
            let mut opaque = false;
            for pixel in entry[8..].as_chunks::<4>().0 {
                if pixel[3] == 255 {
                    opaque = true;
                } else if *pixel != [0; 4] {
                    return None;
                }
            }
            if !opaque {
                return None;
            }
            last = Some(code);
        }
        Some(Self(bytes))
    }

    fn lookup(&self, form: Form, index: u8) -> Option<&[u8]> {
        let records = self.0[12..].as_chunks::<ENTRY>().0;
        for id in [form, Form(form.0, 0)] {
            if let Ok(at) = records.binary_search_by_key(&(id, index), |r| key(r)) {
                return Some(&records[at]);
            }
        }
        None
    }

    /// An artist's hand-drawn reverse is preferred at equal rank. A higher
    /// ranked front still wins over a lower ranked reverse of another style.
    pub fn draw(&self, form: Form, expression: u8, mirrored: bool, out: &mut [u32]) -> bool {
        if expression >= 20 || out.len() != FACE {
            return false;
        }
        let front = self.lookup(form, expression);
        let back = if mirrored {
            self.lookup(form, expression + 20)
        } else {
            None
        };
        let (entry, flip) = match (front, back) {
            (None, None) => return false,
            (Some(f), Some(b)) if f[5] > b[5] => (f, true),
            (_, Some(b)) => (b, false),
            (Some(f), _) => (f, mirrored),
        };
        for (src, dst) in entry[8..].as_chunks::<4>().0.iter().zip(out.iter_mut()) {
            *dst = u32::from_le_bytes(*src);
        }
        if flip {
            for row in out.as_chunks_mut::<40>().0 {
                row.reverse();
            }
        }
        true
    }
}

#[cfg(test)]
pub(crate) fn test_forms() -> Forms {
    let mut forms = Forms {
        primary: [0; 600],
        unique: [0; 493],
        team: [None; 4],
    };
    for (n, p) in [(39, 39), (201, 201), (201, 202), (492, 535)] {
        forms.insert(ArtIdentity {
            national: n,
            primary: p,
            kind: p,
        });
    }
    forms
}

#[cfg(test)]
mod tests {
    use super::{test_forms as index, *};
    fn sample(elements: &[(u8, u8)]) -> Vec<u8> {
        let mut data = b"SKYFACE1".to_vec();
        data.extend_from_slice(&(elements.len() as u32).to_le_bytes());
        for &(emotion, rank) in elements {
            data.extend_from_slice(&[39, 0, 39, 0, emotion, rank, 0, 0]);
            data.extend_from_slice(&[emotion, 0, 0, 255]);
            data.resize(data.len() + 4 * (FACE - 1), 0);
        }
        data
    }

    #[test]
    fn exact_form_or_unambiguous_species_only() {
        let forms = index();
        assert_eq!(forms.resolve(639), Some(Form(39, 39)));
        assert_eq!(forms.resolve(1135), Some(Form(492, 535)));
        assert_eq!(forms.resolve(0), None);
        assert!(forms.valid(Form(39, 0)));
        assert!(forms.valid(Form(201, 202)));
        for f in [
            Form(201, 0),
            Form(201, 39),
            Form(39, 201),
            Form(0, 0),
            Form(493, 1),
            Form(39, 600),
        ] {
            assert!(!forms.valid(f));
        }
    }
    #[test]
    fn preview_is_exact_by_party_position_and_never_steals_a_native_slot() {
        let mut forms = index();
        forms.insert(ArtIdentity {
            national: 1025,
            primary: 551,
            kind: 551,
        });
        assert!(forms.valid(Form(1025, 551)));
        assert_eq!(forms.resolve(1151), Some(Form(1025, 551)));
        assert!(!forms.valid(Form(1025, 0)));
        assert!(!forms.valid(Form(493, 537)));
        forms.team = forms
            .preview(b"1\t493\t537\r\n2\t493\t538\n4\t493\t537\n")
            .unwrap();
        assert_eq!(forms.actor(39, Some(0)), Some(Form(493, 537)));
        assert_eq!(forms.actor(639, Some(1)), Some(Form(493, 538)));
        assert_eq!(forms.actor(39, Some(2)), Some(Form(39, 39)));
        assert_eq!(forms.actor(39, Some(3)), Some(Form(493, 537)));
        assert_eq!(forms.actor(39, None), Some(Form(39, 39)));
        assert_eq!(forms.actor(0, Some(0)), None);
        assert_eq!(forms.resolve(537), None);
        assert!(!forms.valid(Form(493, 0)) && !forms.valid(Form(493, 539)));
        for bad in [
            "",
            "1\t493\t536",
            "1\t493\t552",
            "1\t492\t537",
            "1\t1026\t537",
            "1\t499\t551",
            "0\t493\t537",
            "5\t493\t537",
            "1\t493\t537\n1\t493\t538",
            "1\t493\t537\n2\t494\t537",
            "1\t493\t537\n\n",
            "1\t493\t537\t1",
            "1\t493\t0",
        ] {
            assert!(forms.preview(bad.as_bytes()).is_none());
        }
    }

    #[test]
    fn extended_portraits_do_not_fall_back_to_a_sibling() {
        let mut forms = index();
        forms.team = forms.preview(b"1\t493\t537\n2\t493\t538").unwrap();
        let mut bytes = sample(&[(0, 1), (0, 1)]);
        for (i, p) in [537u16, 538].into_iter().enumerate() {
            let offset = 12 + i * ENTRY;
            bytes[offset..offset + 2].copy_from_slice(&493u16.to_le_bytes());
            bytes[offset + 2..offset + 4].copy_from_slice(&p.to_le_bytes());
            bytes[offset + 8] = 4 + i as u8;
        }
        let faces = Faces::parse(bytes.clone(), &forms).unwrap();
        let mut out = [0; FACE];
        for (i, id) in forms.team.iter().flatten().enumerate() {
            assert!(faces.has_neutral(*id) && faces.draw(*id, 0, true, &mut out));
            assert_eq!(out[39], 0xff000004 + i as u32);
        }
        assert!(!faces.has_neutral(Form(493, 539)));
        bytes[14..16].fill(0);
        assert!(Faces::parse(bytes, &forms).is_none());
    }

    #[test]
    fn honor_variant_rank_before_mirrored_fallback() {
        let faces = Faces::parse(
            sample(&[(2, 3), (4, 2), (22, 1), (24, 2), (25, 1)]),
            &index(),
        )
        .unwrap();
        let mut d = [3u32; FACE];
        let f = Form(39, 39);
        assert!(faces.draw(f, 2, true, &mut d));
        assert_eq!((d[0], d[39]), (0, 0xff000002));
        assert!(faces.draw(f, 4, true, &mut d));
        assert_eq!((d[0], d[39]), (0xff000018, 0));
        assert!(faces.draw(f, 5, true, &mut d));
        assert_eq!(d[0], 0xff000019);
        assert!(!faces.draw(f, 5, false, &mut d));
        assert!(!faces.draw(f, 7, true, &mut d));
        assert!(!faces.draw(Form(39, 40), 4, false, &mut d));
        assert_eq!(d[0], 0xff000019);
    }
    #[test]
    fn refuse_corrupt_unsorted_or_ambiguous_pack() {
        for data in [
            sample(&[]),
            sample(&[(1, 1), (0, 1)]),
            sample(&[(0, 1), (0, 2)]),
            sample(&[(40, 1)]),
            sample(&[(0, 4)]),
        ] {
            assert!(Faces::parse(data, &index()).is_none());
        }
        let mut data = sample(&[(2, 3)]);
        for n in [0, 8, 11, 12, data.len() - 1] {
            assert!(Faces::parse(data[..n].to_vec(), &index()).is_none());
        }
        for at in [0, 8, 12, 14, 18, 23, 24] {
            data[at] ^= 1;
            assert!(Faces::parse(data.clone(), &index()).is_none());
            data[at] ^= 1;
        }
    }
}
