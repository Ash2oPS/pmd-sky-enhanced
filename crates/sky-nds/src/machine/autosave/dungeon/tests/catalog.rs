//! A new local game must be selectable before it reaches its first bed.
use super::*;
use crate::{
    selection::{BOTTOM_WIDTH, HEIGHT, Input, Menu, Outcome, Smile, TOP_WIDTH},
    storage::{AutoStatus, NativeStore, catalog::Catalog},
};
use sky_saves::Slot;
use tempfile::TempDir;

pub(super) fn scratch() -> TempDir {
    let lab = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/autosave-dungeon");
    std::fs::create_dir_all(&lab).unwrap();
    tempfile::tempdir_in(lab.canonicalize().unwrap()).unwrap()
}

fn check_portraits(m: &Machine, details: &SaveDetails, top: &[u32], smile: Smile<'_>) {
    let [Some(partner), Some(hero), None, None] = &details.party else {
        panic!("missing starting pair")
    };
    let scale = (smile.height - 12) / 40;
    assert!(matches!(scale, 3 | 4));
    let step = smile.width - 12 - 40 * scale;
    for (n, member) in [partner, hero].into_iter().enumerate() {
        for expression in [0, 1] {
            let mut face = [0; 1600];
            assert!(m.portrait(member.kind, expression, &mut face));
            for (i, pixel) in face.into_iter().enumerate() {
                if pixel >> 24 == 0 {
                    continue;
                }
                let x = 6 + n * step + (i % 40) * scale;
                let y = 6 + (i / 40) * scale;
                let actual = if expression == 0 {
                    top[(smile.y + y) * TOP_WIDTH + smile.x + x]
                } else {
                    smile.pixels[y * smile.width + x]
                };
                assert!(actual == pixel, "wrong portrait or expression");
            }
        }
    }
}

pub(super) struct FreshSlot {
    // Drop the writer's file handles first, even if an assertion fails.
    store: Option<NativeStore>,
    catalog: Catalog,
    root: TempDir,
}

impl FreshSlot {
    pub(super) fn new(machine: &mut Machine) -> Self {
        let root = scratch();
        let catalog = Catalog::new(root.path(), machine.fingerprint());
        assert!(catalog.list().unwrap().entries.is_empty());
        let store = Some(catalog.open(None, machine).unwrap());
        Self {
            store,
            catalog,
            root,
        }
    }

    pub(super) fn observe(&mut self, machine: &Machine) {
        let Some(active) = self.store.as_mut() else {
            return;
        };
        active.after_frame(machine).unwrap();
        if !ready(machine) {
            return;
        }
        assert_eq!(floor(machine), Some((1, 1)));
        active.flush(machine).unwrap();
        assert!(machine.save().iter().all(|&b| b == 255));
        assert_eq!(active.generation(), 0);
        assert_eq!(active.auto_status(), AutoStatus::Saved);
        // Continue the input route separately. Leave the first automatic
        // point as it was when the player gained control of this floor.
        self.store = None;
    }

    fn check_bank(&self, machine: &Machine, point: &Point) -> u64 {
        let slot = Slot::open(
            self.root.path(),
            "local",
            "main",
            storage::context(machine.fingerprint()),
        )
        .unwrap();
        assert!(slot.history().unwrap().is_empty());
        let bank = slot.automatic().unwrap().unwrap();
        assert_eq!(bank.parent, 0);
        assert!(bank.image.raw() == point.image.raw());
        assert!(SaveDetails::decode(&bank.details).as_ref() == Some(&point.report));
        bank.sequence
    }

    pub(super) fn check(self, mut cart: Cartridge, point: &Point) -> Cartridge {
        assert!(self.store.is_none());
        for single in [false, true] {
            let mut m = Machine::new(cart);
            let sequence = self.check_bank(&m, point);
            let list = self.catalog.list().unwrap();
            let [row] = list.entries.as_slice() else {
                panic!("one visible playthrough")
            };
            assert_eq!(list.selected, Some(1));
            assert!(row.head.is_none() && row.manual().is_none() && !row.needs_choice());
            let auto = row.automatic.as_ref().unwrap();
            assert_eq!(auto.generation, sequence);
            let info = auto.summary.as_ref().unwrap();
            assert_eq!(info.floor, Some(-1));
            assert_eq!(info.location_message, Some(16567));
            assert!(summary::party(&m, info) == point.report.party);
            let mut menu = Menu::new(self.root.path(), &m);
            let mut top = vec![0; TOP_WIDTH * HEIGHT];
            let mut bottom = vec![0; BOTTOM_WIDTH * HEIGHT];
            assert!(menu.draw(&m, single, 0, &mut top, &mut bottom));
            let smile = menu.smile().expect("two actual starter portraits");
            check_portraits(&m, &point.report, &top, smile);
            assert_eq!(m.frames(), 0);
            let Outcome::Play(mut active) = menu.handle(Input::Confirm, &mut m) else {
                panic!("an automatic point alone opens directly");
            };
            assert!(active.initial_auto() == Some(&point.report));
            assert!(m.save() == point.image.raw());
            for _ in 0..3200 {
                m.frame(0, None, false).unwrap();
                active.after_frame(&m).unwrap();
                if ready(&m) {
                    break;
                }
            }
            assert!(
                ready(&m) && floor(&m) == Some(point.place),
                "automatic Continue"
            );
            point.play.compare(&m);
            active.flush(&m).unwrap();
            assert_eq!(active.generation(), 0);
            assert!(m.save() != point.image.raw());
            drop(active);
            assert_eq!(self.check_bank(&m, point), sequence);
            println!(
                "automatic-only selection resumed after {} frames (single={single})",
                m.frames()
            );
            cart = m.into_cartridge();
        }
        cart
    }
}
