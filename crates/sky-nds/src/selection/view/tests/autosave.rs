//! Fictitious rows only. Exercise the actual pre-boot drawing paths at the
//! same size, clock and sample values as the approved two-panel preview.
use super::*;
use crate::selection::{SMILE_DELAY_MS, SMILE_WORDS};

fn member(machine: &Machine, national: u16, level: u8) -> Option<Member> {
    let kind = (1..=599)
        .find(|&v| {
            machine
                .art_identity(v)
                .is_some_and(|id| id.national == national)
        })
        .unwrap();
    Some(Member {
        kind,
        level,
        name: None,
    })
}

fn samples(m: &Machine) -> Vec<Entry> {
    let mut list = examples();
    let auto = &mut list[0];
    auto.automatic = auto.head.take();
    auto.head = sample(1, "Aurore", [155, 25], [20, 20], 211, 728, day(0, 18, 16)).head;
    let v = auto.automatic.as_mut().unwrap();
    v.can_copy = false;
    let s = v.summary.as_mut().unwrap();
    s.interruption = Interruption::Active;
    s.map = None;
    s.location_message = None;
    s.location = Some("Mont Hérissé");
    s.floor = Some(3);
    s.party = summary::party(m, s);
    s.party[2] = member(m, 7, 18);
    s.party[3] = member(m, 1, 19);
    let b = &mut list[2];
    b.automatic = b.head.take();
    let v = b.automatic.as_mut().unwrap();
    v.saved_at = Some(day(1, 16, 8));
    let s = v.summary.as_mut().unwrap();
    s.interruption = Interruption::Normal;
    s.location_message = None;
    s.location = Some("Bourg-Trésor");
    s.party = summary::party(m, s);
    s.party[2] = member(m, 387, 15);
    b.head = sample(3, "Braise", [4, 133], [17, 17], 224, 483, day(1, 15, 50)).head;
    let v = b.head.as_mut().unwrap();
    v.summary.as_mut().unwrap().interruption = Interruption::Normal;
    v.can_copy = true;
    list
}

fn smile(menu: &Menu, proof: &Proof, label: &str, members: usize) -> u64 {
    let pose = menu.smile().unwrap();
    assert_eq!(pose.width, (120 + 18) * members - 6);
    assert_eq!(pose.height, 132);
    assert!(pose.pixels.len() <= SMILE_WORDS);
    let mut top = proof.top.clone();
    let mut changed = [false; 4];
    for (dy, line) in pose.pixels.chunks_exact(pose.width).enumerate() {
        let start = (pose.y + dy) * TOP_WIDTH + pose.x;
        for (x, (a, b)) in top[start..start + pose.width]
            .iter_mut()
            .zip(line)
            .enumerate()
        {
            if a != b {
                assert!((6..126).contains(&dy));
                assert!((6..126).contains(&(x % 138)));
                changed[x / 138] = true;
            }
            *a = *b
        }
    }
    assert!(changed[..members].iter().all(|v| *v));
    dump(&proof.dir, &format!("{label}-sourires-top"), &top);
    dump(
        &proof.dir,
        &format!("{label}-sourires-bottom"),
        &proof.bottom,
    );
    pose.revision
}

// A species with no Happy portrait keeps its own expression even when the
// neighbouring portrait changes. If neither member smiles, no wakeup is due.
fn missing_expression(menu: &mut Menu, m: &Machine, proof: &mut Proof) {
    let mut face = [0; 1600];
    let plain = (1..=599)
        .find(|&id| m.portrait(id, 0, &mut face) && !m.portrait(id, 1, &mut face))
        .unwrap();
    let member = Some(Member {
        kind: plain,
        level: 8,
        name: None,
    });
    {
        let version = menu.active[0].automatic.as_mut().unwrap();
        let s = version.summary.as_mut().unwrap();
        s.party = summary::party(m, s);
        s.party[0] = member.clone();
    }
    proof.capture(menu, m, "neutral-neighbour", false);
    let happy = menu.smile().unwrap();
    let mut changes = 0;
    for (dy, src) in happy.pixels.chunks_exact(happy.width).enumerate() {
        let at = (happy.y + dy) * TOP_WIDTH + happy.x;
        for (x, &p) in src.iter().enumerate() {
            if p != proof.top[at + x] {
                assert!(x >= 180);
                changes += 1;
            }
        }
    }
    assert!(changes > 0);
    menu.active[0]
        .automatic
        .as_mut()
        .unwrap()
        .summary
        .as_mut()
        .unwrap()
        .party[1] = member;
    proof.capture(menu, m, "neutral-only", false);
    assert!(menu.smile().is_none());
}

#[test]
#[ignore = "verified EU image, fresh private output under target"]
fn private_autosave_panels() {
    let root = tempfile::tempdir().unwrap();
    let mut m = lab();
    let mut proof = Proof::new();
    let mut menu = Menu::new(root.path(), &m);
    menu.active = samples(&m);
    menu.index_names();
    assert!(menu.wide);
    assert_eq!(SMILE_DELAY_MS, 552);
    proof.capture(&mut menu, &m, "liste", false);
    let list = smile(&menu, &proof, "liste", 4);
    let action = |menu: &mut Menu, m: &mut Machine, input| {
        assert!(matches!(menu.handle(input, m), Outcome::Stay));
        assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    };
    action(&mut menu, &mut m, Input::Up);
    proof.capture(&mut menu, &m, "liste-repeat", false);
    assert_eq!(menu.smile().unwrap().revision, list);
    action(&mut menu, &mut m, Input::Confirm);
    assert_eq!(menu.page(), Page::Versions);
    assert_eq!(menu.choice(), 0);
    proof.capture(&mut menu, &m, "choix", false);
    let auto = smile(&menu, &proof, "choix", 4);
    assert_ne!(list, auto);
    assert!(menu.target(86, 246).is_none());
    action(&mut menu, &mut m, Input::Tap { x: 370, y: 641 });
    assert_eq!(menu.page(), Page::Versions);
    assert_eq!(menu.choice(), 1);
    proof.capture(&mut menu, &m, "manuelle", false);
    let manual = smile(&menu, &proof, "manuelle", 2);
    assert_ne!(auto, manual);
    // Consuming a separate voluntary quicksave does not turn its native
    // head into a manual choice. The last real save still owns this sheet.
    let before = (proof.top.clone(), proof.bottom.clone());
    let row = &mut menu.active[0];
    row.recovery = row.head.take();
    row.head = sample(1, "Aurore", [1, 7], [30, 30], 224, 749, day(0, 18, 37)).head;
    let native = row.head.as_mut().unwrap();
    native.can_copy = false;
    native.summary.as_mut().unwrap().interruption = Interruption::Consumed;
    assert!(menu.enabled(1));
    proof.capture(&mut menu, &m, "consommee", false);
    assert!(before.0 == proof.top && before.1 == proof.bottom);
    action(&mut menu, &mut m, Input::Scroll(-2));
    assert_eq!(menu.choice(), 0);
    proof.capture(&mut menu, &m, "simple", true);
    assert_ne!(manual, menu.smile().unwrap().revision);
    {
        let auto = menu.active[0]
            .automatic
            .as_mut()
            .unwrap()
            .summary
            .as_mut()
            .unwrap();
        auto.location = Some("Un lieu au nom suffisamment long pour les deux panneaux");
        auto.floor = Some(-99);
        proof.capture(&mut menu, &m, "nom-etendu", true);
        let mut label = vec![0; TOP_WIDTH * HEIGHT];
        let mut c = Canvas::new(&mut label, TOP_WIDTH, menu.font_rows().unwrap());
        c.right("Étage -99", 1498, 462, 4, WHITE, 220);
        assert!(label.contains(&0xffff_ffff));
        assert!(
            label
                .iter()
                .zip(&proof.top)
                .all(|(&p, &actual)| p == 0 || p == actual)
        );
        menu.active = samples(&m);
    }
    action(&mut menu, &mut m, Input::Back);
    proof.capture(&mut menu, &m, "liste-mono", true);
    action(&mut menu, &mut m, Input::Tap { x: 1610, y: 765 });
    proof.capture(&mut menu, &m, "fiche-mono", true);
    assert_eq!(menu.page(), Page::Details);
    assert!(menu.smile().is_none());
    action(&mut menu, &mut m, Input::Back);
    action(&mut menu, &mut m, Input::Right);
    action(&mut menu, &mut m, Input::Confirm);
    proof.capture(&mut menu, &m, "ville", false);
    smile(&menu, &proof, "ville", 3);
    action(&mut menu, &mut m, Input::Back);
    action(&mut menu, &mut m, Input::Left);
    menu.active[0] = sample(1, "Aurore", [155, 25], [20, 21], 211, 759, day(0, 18, 47));
    proof.capture(&mut menu, &m, "manuelle-recente", false);
    smile(&menu, &proof, "directe", 2);
    menu.active = samples(&m);
    let v = menu.active[0].automatic.as_mut().unwrap();
    v.saved_at = Some(day(0, 21, 6));
    let s = v.summary.as_mut().unwrap();
    s.interruption = Interruption::Normal;
    s.location = Some("Bourg-Trésor");
    s.floor = None;
    s.play_minutes = Some(866);
    s.party = [member(&m, 25, 22), None, None, None];
    proof.capture(&mut menu, &m, "un-membre", false);
    smile(&menu, &proof, "solo", 1);
    menu.active = samples(&m);
    let mut long = sample(
        5,
        "Étoiles du crépuscule",
        [286, 152],
        [63, 62],
        211,
        6472,
        day(9, 19, 12),
    );
    long.automatic = long.head.take();
    let s = long.automatic.as_mut().unwrap().summary.as_mut().unwrap();
    s.location_message = None;
    s.location = Some("Bourg-Trésor");
    long.head = sample(
        5,
        "Étoiles",
        [286, 152],
        [63, 62],
        222,
        6438,
        day(9, 18, 38),
    )
    .head;
    let mut busy = sample(6, "Brume", [158, 428], [11, 12], 224, 238, day(14, 12, 40));
    busy.state = State::Busy;
    menu.active.extend([
        sample(4, "Éclipse", [155, 25], [17, 18], 224, 553, day(4, 10, 4)),
        long,
        busy,
    ]);
    for n in 7..=10 {
        menu.active
            .push(Entry::sample(n, "Test", State::Incompatible, None, None))
    }
    menu.index_names();
    menu.select(5);
    menu.select(4);
    proof.capture(&mut menu, &m, "defilement", false);
    menu.select(0);
    proof.capture(&mut menu, &m, "debut-defilement", false);
    let mut first = sample(1, "Partie 1", [155, 25], [5, 5], 12, 9, day(0, 18, 42));
    first.automatic = first.head.take();
    let v = first.automatic.as_mut().unwrap();
    v.can_copy = false;
    let s = v.summary.as_mut().unwrap();
    s.interruption = Interruption::Active;
    s.team = None;
    s.rest = Some(summary::Rest::Beach);
    s.chapter = Some(1);
    s.location = Some("Grotte Littorale");
    s.floor = Some(-1);
    menu.active = vec![first];
    menu.index_names();
    proof.capture(&mut menu, &m, "premiere", false);
    assert!(!menu.wide);
    assert!(menu.smile().is_some());
    assert!(!menu.enabled(1));
    missing_expression(&mut menu, &m, &mut proof);
    assert!(root.path().read_dir().unwrap().next().is_none());
}

#[test]
#[ignore = "verified EU image, fresh private output under target"]
fn private_update_panels() {
    use crate::selection::{Update, UpdateCommand, UpdateState};
    let root = tempfile::tempdir().unwrap();
    let mut m = lab();
    let mut proof = Proof::new();
    let mut menu = Menu::new(root.path(), &m);
    menu.active = samples(&m);
    menu.index_names();
    // Sample labels from the approved proposal, independent of the actual
    // release channel and installed package. Never start a transfer here.
    let mut status = Update {
        current: "0.4.1-local".into(),
        version: "0.4.2".into(),
        notes: [
            "Sauvegarde automatique en donjon.".into(),
            "Reprise au début de l'étage.".into(),
        ],
        state: UpdateState::Available,
        percent: 62,
    };
    menu.set_update(status.clone());
    proof.capture(&mut menu, &m, "list", false);
    let touch = |menu: &mut Menu, m: &mut Machine, x, y| {
        assert!(menu.target(x, y).is_some());
        assert!(matches!(menu.handle(Input::Tap { x, y }, m), Outcome::Stay));
    };
    touch(&mut menu, &mut m, 1812, 108);
    assert!(menu.in_options() && !menu.in_update());
    proof.capture(&mut menu, &m, "options", false);
    assert!(menu.smile().is_none());
    touch(&mut menu, &mut m, 895, 611);
    assert!(menu.in_update());
    assert_eq!(menu.take_update_command(), None);
    proof.capture(&mut menu, &m, "offer", true);
    touch(&mut menu, &mut m, 582, 989);
    assert_eq!(menu.take_update_command(), Some(UpdateCommand::Download));
    for (state, name, expected) in [
        (
            UpdateState::Downloading,
            "download",
            Some(UpdateCommand::Pause),
        ),
        (
            UpdateState::Interrupted,
            "interrupted",
            Some(UpdateCommand::Download),
        ),
        (UpdateState::Verifying, "verify", None),
        (UpdateState::Ready, "ready", Some(UpdateCommand::Install)),
        (UpdateState::Current, "current", Some(UpdateCommand::Check)),
        (UpdateState::Offline, "offline", Some(UpdateCommand::Check)),
    ] {
        status.state = state;
        menu.set_update(status.clone());
        proof.capture(&mut menu, &m, name, true);
        assert_eq!(menu.target(582, 989).is_some(), expected.is_some());
        menu.handle(Input::Confirm, &mut m);
        assert_eq!(menu.take_update_command(), expected);
        assert_eq!(menu.take_update_command(), None);
    }
    menu.handle(Input::Back, &mut m);
    menu.handle(Input::Back, &mut m);
    assert!(!menu.in_options());
    proof.capture(&mut menu, &m, "no-badge", false);
    // The host may refresh the snapshot between input and drawing. The
    // published Pause button must not turn into an install confirmation.
    status.state = UpdateState::Downloading;
    status.current = "0.1.0".into();
    status.version = "0.1.1".into();
    status.notes = [
        "Amélioration de la fluidité dans les grands donjons. ".repeat(20),
        "Vérification des fichiers\n et du téléchargement. ".repeat(20),
    ];
    status.percent = u8::MAX;
    menu.set_update(status.clone());
    menu.set_options(["Enhanced+", "Adaptatif", "120 Hz", "Oui", "Temps réel"].map(String::from));
    menu.handle(Input::Options, &mut m);
    proof.capture(&mut menu, &m, "settings", false);
    menu.handle(Input::Down, &mut m);
    menu.handle(Input::Right, &mut m);
    assert_eq!(menu.take_setting(), Some((0, 1)));
    menu.handle(Input::Up, &mut m);
    menu.handle(Input::Confirm, &mut m);
    proof.capture(&mut menu, &m, "long-notes", false);
    status.state = UpdateState::Ready;
    menu.set_update(status);
    menu.handle(Input::Confirm, &mut m);
    assert_eq!(menu.take_update_command(), None);
    proof.capture(&mut menu, &m, "before-back", true);
    touch(&mut menu, &mut m, 1200, 990);
    assert!(!menu.in_update() && menu.in_options());
    proof.capture(&mut menu, &m, "after-back", true);
    touch(&mut menu, &mut m, 1200, 990);
    assert!(!menu.in_options() && menu.take_setting().is_none());
    assert_eq!(menu.take_update_command(), None);
    assert_eq!((m.frames(), m.cycles(), m.revision()), (0, 0, 0));
    assert_eq!(menu.index, 0);
    assert!(root.path().read_dir().unwrap().next().is_none());
}
