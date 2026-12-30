//! The Java fixture uses four different dots, not character artwork.
//! Exercise the managed pack by species, without a team.tsv override.
use super::*;
use crate::render::Form;
use sky_nds::{
    boot::Cartridge,
    machine::Machine,
    video::presentation::{DisplayList, PortraitRequest},
};

fn input(key: &str) -> PathBuf {
    let path = PathBuf::from(std::env::var_os(key).expect("missing local probe input"));
    assert!(path.is_absolute());
    path
}

#[test]
#[ignore = "requires a verified C2SP cartridge and local four-form test package"]
fn exact_keys_across_native_genders_and_all_three_branches() {
    let source = input("SKY_FAMILIES_SOURCE");
    let image = Cartridge::open(
        &source.join("game.nds"),
        fs::read_to_string(source.join("game.sha256"))
            .unwrap()
            .trim(),
    )
    .unwrap();
    let m = Machine::new(image.with_families().unwrap());
    let forms = Forms::from_machine(&m);
    let dir = temp_dir();
    let manager = Manager::new(dir.path(), forms.clone());
    until(&manager, Phase::Idle);
    manager.install(File::open(input("SKY_FAMILIES_MARKERS")).unwrap());
    until(&manager, Phase::Installed);
    assert!(manager.apply(1, true));
    until(&manager, Phase::Idle);
    drop(manager);
    let manager = Manager::new(dir.path(), forms.clone());
    until(&manager, Phase::Idle);
    let mut revision = 0;
    let active = manager.active(&mut revision).unwrap();
    assert!(active.sprites && active.faces == 1);
    let bundle = active.bundle.unwrap();
    let mut stage = DisplayList::new();
    for mode in [0, 1, 2] {
        let mut art = Bundle::apply(Some(&bundle), &forms, mode, true, &mut stage);
        assert_eq!(art.forms().team, [None; 4]);
        for (national, primary, ink) in [
            (656, 543, 60u32),
            (745, 547, 65),
            (745, 548, 70),
            (745, 549, 75),
        ] {
            for kind in [primary, primary + 600] {
                assert_eq!(forms.resolve(kind), Some(Form(national, primary)));
                assert!(m.uses_portrait_standin(kind));
                for (expression, allow_default) in [(0, true), (1, true), (1, false)] {
                    let face = art.replacement(
                        &m,
                        PortraitRequest {
                            kind,
                            expression,
                            mirrored: false,
                            allow_default,
                        },
                    );
                    if mode == 0 {
                        assert!(face.is_none());
                    } else {
                        let face = face.unwrap();
                        assert_eq!(face[20 * 40 + 19], 0xff000000 | (ink << 16));
                        assert_eq!(face.iter().filter(|&&v| v != 0).count(), 1);
                    }
                }
            }
        }
        assert!(
            art.replacement(
                &m,
                PortraitRequest {
                    kind: 286,
                    expression: 0,
                    mirrored: false,
                    allow_default: true
                }
            )
            .is_none()
        );
    }
}
