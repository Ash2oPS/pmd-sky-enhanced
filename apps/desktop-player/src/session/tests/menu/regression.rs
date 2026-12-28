//! A versioned, private observation journal. Recording and verification are
//! separate tests: an absent or divergent baseline is never silently replaced.
use super::*;
use sky_core::replay::{Action, Context, Error, MAX_BYTES, Origin, Phase, Recorder, Replay, Stamp};
use std::io::Write;

const PROFILE: &str = concat!(
    "sky-desktop/",
    env!("CARGO_PKG_VERSION"),
    "/eu0/fr/normal/fresh/step32/menu-v1"
);

fn context(content: [u8; 32]) -> Context {
    Context {
        engine: 1,
        profile: Sha256::digest(PROFILE).into(),
        content,
        origin: Origin::Fresh,
        seed: 0,
    }
}

fn logic(s: &Logic) -> u64 {
    let mut hash = Sha256::new();
    for v in [s.cycles, s.words, s.audio] {
        hash.update(v.to_le_bytes());
    }
    for i in 0..2 {
        let (mask, flags, master, sleep) = s.irq[i];
        for word in s.cores[i].into_iter().chain([s.cpsr[i], mask, flags]) {
            hash.update(word.to_le_bytes());
        }
        hash.update(s.retired[i].to_le_bytes());
        hash.update(s.interrupts[i].to_le_bytes());
        hash.update([u8::from(master), u8::from(sleep)]);
    }
    short_hash(hash)
}

fn stamp(frame: usize, lane: u32) -> Stamp {
    Stamp {
        tick: (frame - 1) as u64,
        phase: Phase::Before,
        rank: 2 * (frame as u32 - 1) + lane,
    }
}

// Each tick admits two complete inputs before the guest step. Their observation
// slots hold respectively post-step machine/audio state and ordered panel data.
fn journal(run: &Run, reverse: Option<usize>) -> std::result::Result<Vec<u8>, Error> {
    let mut rec = Recorder::new(context(run.content), run.effects.len() * 2)?;
    for e in &run.effects {
        let mut actions = [
            Action::Buttons(e.sample.buttons),
            match e.sample.point {
                Some((x, y)) => Action::Touch { x, y },
                None => Action::Lift,
            },
        ];
        if reverse == Some(e.frame) {
            actions.reverse();
        }
        rec.push(stamp(e.frame, 0), actions[0], logic(&e.logic))?;
        let mut pixels = Sha256::new();
        for panel in e.pixels {
            pixels.update(panel.to_le_bytes());
        }
        rec.push(stamp(e.frame, 1), actions[1], short_hash(pixels))?;
    }
    rec.finish(run.effects.len() as u64, run.effects.len() as u64)
}

fn path() -> Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("SKY_MENU_JOURNAL").ok_or("missing private journal location")?,
    ))
}

fn load() -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path()?)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err("oversized journal".into());
    }
    Ok(bytes)
}

#[test]
#[ignore = "explicit private journal creation, requires a new file"]
fn private_record_reference() -> Result<()> {
    let dest = path()?;
    if dest.exists() {
        return Err("choose a new journal file".into());
    }
    let capture = run(0)?;
    let bytes = journal(&capture, None).unwrap();
    Replay::open(&bytes, context(capture.content)).unwrap();
    let mut f = fs::File::create_new(dest)?;
    f.write_all(&bytes)?;
    f.sync_all()?;
    drop(f);
    assert!(load()? == bytes);
    println!(
        "recorded steps={} bytes={}",
        capture.effects.len(),
        bytes.len()
    );
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum PixelDrift {
    DescriptionInk(usize),
    Color { panel: usize, offset: usize },
}

// ROM-005 independently qualifies the white foreground of the lower help
// region. Distinguish a changed glyph mask from a changed background color.
pub(super) fn pixel_drift(expected: &[u32], actual: Screens<'_>) -> Option<PixelDrift> {
    let (panel, offset) = compare_frame(expected, actual)?;
    if panel == 1
        && (17..238).contains(&(offset % 256))
        && (144..172).contains(&(offset / 256))
        && (expected[PIXELS + offset] == u32::MAX) != (actual.1[offset] == u32::MAX)
    {
        Some(PixelDrift::DescriptionInk(offset))
    } else {
        Some(PixelDrift::Color { panel, offset })
    }
}

fn compare(
    accepted: &Replay<'_>,
    actual: &Run,
    reverse: Option<usize>,
) -> std::result::Result<(), Error> {
    let bytes = journal(actual, reverse)?;
    accepted.compare(&Replay::open(&bytes, context(actual.content))?)
}

fn inject(reference: &Replay<'_>, run: &mut Run) -> Result<()> {
    // Both actions still have the same guest date and the same final state.
    // Only the order of the two admissions changes.
    let press = run
        .effects
        .iter()
        .find(|e| e.sample.point.is_some())
        .unwrap()
        .frame;
    assert_eq!(
        compare(reference, run, Some(press)),
        Err(Error::Input(stamp(press, 0)))
    );
    let frame = 1302;
    let mut pixels = super::reference(frame)?;
    let original = pixels.clone();
    let previous = run.effects[frame - 1].pixels;
    assert!(
        previous
            == [
                fingerprint(&pixels[..PIXELS]),
                fingerprint(&pixels[PIXELS..])
            ]
    );
    let ink = (144..172)
        .flat_map(|y| (17..238).map(move |x| 256 * y + x))
        .find(|&at| pixels[PIXELS + at] == u32::MAX)
        .unwrap();
    for (index, want) in [
        (
            PIXELS - 1,
            PixelDrift::Color {
                panel: 0,
                offset: PIXELS - 1,
            },
        ),
        (PIXELS + ink, PixelDrift::DescriptionInk(ink)),
    ] {
        pixels[index] ^= 1;
        assert_eq!(pixel_drift(&original, pixels.split_at(PIXELS)), Some(want));
        let panel = index / PIXELS;
        run.effects[frame - 1].pixels[panel] =
            fingerprint(&pixels[panel * PIXELS..(panel + 1) * PIXELS]);
        assert_eq!(
            compare(reference, run, None),
            Err(Error::Effect(stamp(frame, 1)))
        );
        run.effects[frame - 1].pixels = previous;
        pixels[index] ^= 1;
    }
    run.effects[frame - 1].logic.retired[0] ^= 1;
    assert_eq!(
        compare(reference, run, None),
        Err(Error::Effect(stamp(frame, 0)))
    );
    run.effects[frame - 1].logic.retired[0] ^= 1;
    compare(reference, run, None).unwrap();
    println!(
        "first_order_step={press} first_logic_step={frame} first_pixel_step={frame} restored=true"
    );
    Ok(())
}

#[test]
fn replay_catches_reordering_logic_pixels_and_truncation() {
    let mut run = Run {
        content: [7; 32],
        effects: (1..=4)
            .map(|frame| Effect {
                frame,
                sample: Sample {
                    buttons: 1,
                    point: Some((10, 20)),
                },
                logic: Logic::default(),
                pixels: [5, 9],
            })
            .collect(),
    };
    let bytes = journal(&run, None).unwrap();
    let settings = context(run.content);
    let replay = Replay::open(&bytes, settings).unwrap();
    assert_eq!(
        compare(&replay, &run, Some(2)),
        Err(Error::Input(stamp(2, 0)))
    );
    run.effects[2].pixels.swap(0, 1);
    assert_eq!(
        compare(&replay, &run, None),
        Err(Error::Effect(stamp(3, 1)))
    );
    run.effects[1].logic.cycles += 1;
    assert_eq!(
        compare(&replay, &run, None),
        Err(Error::Effect(stamp(2, 0)))
    );
    assert!(matches!(
        Replay::open(&bytes[..bytes.len() - 1], settings),
        Err(Error::Integrity)
    ));
    assert!(matches!(
        Replay::open(&bytes, context([8; 32])),
        Err(Error::Content)
    ));
}

#[test]
#[ignore = "private menu journal, EU image, inputs and reference pairs"]
fn private_replay_and_detect_first_difference() -> Result<()> {
    let digest = env::var("SKY_MENU_SHA")?;
    assert!(digest.len() == 64 && digest.bytes().all(|c| c.is_ascii_hexdigit()));
    let content =
        std::array::from_fn(|i| u8::from_str_radix(&digest[2 * i..2 * i + 2], 16).unwrap());
    let bytes = load()?;
    let accepted = Replay::open(&bytes, context(content)).expect("invalid private menu reference");
    let clean = drive(0, false)?;
    for outputs in 0..=2 {
        let mut current = run(outputs)?;
        assert!(
            current.effects.last() == clean.effects.last(),
            "end state diverged from uninstrumented run"
        );
        let start = Instant::now();
        compare(&accepted, &current, None).expect("private menu divergence");
        println!(
            "outputs={outputs} encode_compare_us={}",
            start.elapsed().as_micros()
        );
        if outputs == 0 {
            inject(&accepted, &mut current)?;
        }
    }
    Ok(())
}
