use super::*;
use std::collections::BTreeSet;

fn custom(enabled: &[Feature], options: Options) -> Result<Config, ConfigError> {
    let doc = Document {
        version: 1,
        preset: Preset::Custom,
        options,
        switches: enabled
            .iter()
            .map(|&feature| Switch {
                feature,
                enabled: true,
            })
            .collect(),
    };
    Config::parse(&serde_json::to_vec(&doc).unwrap(), Audience::Developer)
}

fn dependencies(feature: Feature, seen: u64) -> Vec<Feature> {
    assert_eq!(seen & feature.bit(), 0, "cyclic registry");
    let mut list = vec![feature];
    for &need in feature.descriptor().requires {
        list.extend(dependencies(need, seen | feature.bit()));
    }
    list
}

#[test]
fn every_switch_is_reversible_and_has_a_stable_unique_id() {
    let mut ids = BTreeSet::new();
    for d in REGISTRY {
        assert!(ids.insert(d.id));
        assert_eq!(d.feature.descriptor().id, d.id);
        let mut complete = dependencies(d.feature, 0);
        complete.sort_by_key(|f| f.bit());
        complete.dedup();
        let candidate = custom(&complete, Options::default()).unwrap();
        let serialized = candidate.export().unwrap();
        assert!(std::str::from_utf8(&serialized).unwrap().contains(d.id));
        assert_eq!(
            Config::parse(&serialized, Audience::Developer),
            Ok(candidate)
        );
        let mut current = Config::default();
        current
            .apply(candidate, false, Boundary::Restart, Audience::Developer)
            .unwrap();
        assert!(current.enabled(d.feature));
        current
            .apply(
                Config::default(),
                false,
                Boundary::Restart,
                Audience::Player,
            )
            .unwrap();
        assert_eq!(current, Config::default());
        if !d.requires.is_empty() {
            assert!(matches!(
                custom(&[d.feature], Options::default()),
                Err(ConfigError::Missing(..))
            ));
        }
        for conflict in d.conflicts {
            assert!(conflict.descriptor().conflicts.contains(&d.feature));
        }
    }
}

#[test]
fn every_pair_round_trips_or_returns_a_specific_rejection() {
    for a in REGISTRY {
        for b in REGISTRY {
            let pair = custom(&[a.feature, b.feature], Options::default());
            if a.feature == b.feature {
                assert_eq!(pair, Err(ConfigError::Duplicate(a.feature)));
            } else {
                match pair {
                    Ok(c) => assert_eq!(
                        Config::parse(&c.export().unwrap(), Audience::Developer),
                        Ok(c)
                    ),
                    Err(ConfigError::Conflict(..) | ConfigError::Missing(..)) => {}
                    Err(e) => panic!("unexpected pair failure: {e:?}"),
                }
            }
        }
    }
}

#[test]
fn safe_defaults_and_presets_have_no_rules_content_or_private_tools() {
    for preset in [Preset::Vanilla, Preset::Enhanced, Preset::Custom] {
        let config = Config::preset(preset);
        assert_eq!(
            Config::parse(&config.export().unwrap(), Audience::Player),
            Ok(config)
        );
        for d in REGISTRY {
            assert_eq!(
                config.enabled(d.feature),
                preset == Preset::Enhanced && d.enhanced
            );
            if matches!(d.impact, Impact::Content | Impact::Dev | Impact::Rules) {
                assert!(!config.enabled(d.feature));
            }
        }
    }
}

#[test]
fn supplied_art_is_optional_independent_and_reversible() {
    use Feature::{FillPortraits, Portraits, Sprites};
    for mode in [FillPortraits, Portraits, Sprites] {
        assert!(!Config::preset(Preset::Enhanced).enabled(mode));
        let mut config = Config::default();
        let choices = custom(&[mode], Options::default()).unwrap();
        config
            .apply(choices, true, Boundary::Now, Audience::Player)
            .unwrap();
        assert!(config.enabled(mode));
        config
            .apply(Config::default(), true, Boundary::Now, Audience::Player)
            .unwrap();
        assert!(!config.enabled(mode));
    }
    assert!(custom(&[FillPortraits, Portraits], Options::default()).is_err());
    assert!(custom(&[FillPortraits, Sprites], Options::default()).is_ok());
    assert!(custom(&[Portraits, Sprites], Options::default()).is_ok());
}

#[test]
fn dungeon_pace_is_an_opt_in_session_setting() {
    let enabled = custom(&[Feature::Realtime], Options::default()).unwrap();
    assert!(!Config::preset(Preset::Enhanced).enabled(Feature::Realtime));
    let mut cfg = Config::default();
    cfg.apply(enabled, true, Boundary::Now, Audience::Player)
        .unwrap();
    assert!(cfg.enabled(Feature::Realtime));
    assert_eq!(cfg.speed(false), crate::clock::Speed::Normal);
    let rules = custom(&[Feature::Difficulty], Options::default()).unwrap();
    assert_eq!(cfg.boundary(rules, true), Err(ConfigError::SlotLocked));
    cfg.apply(Config::default(), true, Boundary::Now, Audience::Player)
        .unwrap();
    assert!(!cfg.enabled(Feature::Realtime));
}

#[test]
fn dynamic_switches_do_not_reprice_or_drop_owed_ticks() {
    use crate::clock::{BUS_HZ, Clock, FRAME_CYCLES};
    use std::time::Duration;
    let mut cfg = Config::default();
    let mut clock = Clock::default();
    assert_eq!(clock.due(Duration::from_secs(1), cfg.speed(true), 0), 0);
    let next = custom(
        &[Feature::FastForward, Feature::TextSpeed],
        Options {
            fast: Speed::Eightfold,
            cap: Speed::Eightfold,
            text: TextPace::Instant,
            ..Options::default()
        },
    )
    .unwrap();
    cfg.apply(next, true, Boundary::Now, Audience::Player)
        .unwrap();
    assert_eq!(cfg.text(), TextPace::Instant);
    assert_eq!(clock.due(Duration::from_secs(1), cfg.speed(true), 0), 0);
    cfg.apply(Config::default(), true, Boundary::Now, Audience::Player)
        .unwrap();
    assert_eq!(cfg.speed(true), Speed::Normal);
    assert_eq!(cfg.text(), TextPace::Original);
    assert_eq!(
        u128::from(clock.due(Duration::ZERO, cfg.speed(false), 1000)),
        9 * BUS_HZ / FRAME_CYCLES
    );
}

#[test]
fn changes_are_all_or_nothing_even_when_switching_off() {
    let mut c = Config::default();
    let candidate = custom(
        &[Feature::Randomizer, Feature::FastForward],
        Options::default(),
    )
    .unwrap();
    assert_eq!(
        c.apply(candidate, true, Boundary::Restart, Audience::Player),
        Err(ConfigError::SlotLocked)
    );
    assert_eq!(
        c.apply(candidate, false, Boundary::Scene, Audience::Player),
        Err(ConfigError::TooEarly(Boundary::Reload))
    );
    assert_eq!(c, Config::default());
    c.apply(candidate, false, Boundary::Reload, Audience::Player)
        .unwrap();
    assert_eq!(
        c.apply(Config::default(), true, Boundary::Restart, Audience::Player),
        Err(ConfigError::SlotLocked)
    );
    assert_eq!(c, candidate);
    let inspector = custom(&[Feature::Inspector], Options::default()).unwrap();
    assert_eq!(
        c.apply(inspector, false, Boundary::Restart, Audience::Player),
        Err(ConfigError::PrivateTool(Feature::Inspector))
    );
    assert_eq!(c, candidate);
}

#[test]
fn reject_ambiguous_documents_options_and_mutually_exclusive_audio() {
    for invalid in [
        r#"{"version":1,"preset":"custom","preset":"vanilla"}"#,
        r#"{"version":2,"preset":"custom"}"#,
        r#"{"version":1,"preset":"custom","path":"file"}"#,
        r#"{"version":1,"preset":"custom","switches":[{"feature":"unknown","enabled":true}]}"#,
        r#"{"version":1,"preset":"vanilla","options":{"text":"instant"}}"#,
        r#"{"version":1,"preset":"custom","options":{"fast":"eightfold","cap":"double"}}"#,
        r#"{"version":1,"preset":"custom","options":{"vibration_percent":101}}"#,
    ] {
        assert!(Config::parse(invalid.as_bytes(), Audience::Player).is_err());
    }
    assert_eq!(
        Config::parse(&vec![0; MAX_JSON + 1], Audience::Player),
        Err(ConfigError::TooLarge)
    );
    assert!(matches!(
        custom(
            &[Feature::FastForward, Feature::Pitch, Feature::MuteFast],
            Options::default()
        ),
        Err(ConfigError::Conflict(..))
    ));
}
