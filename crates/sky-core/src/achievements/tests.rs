use super::*;
use crate::config::{Audience, Preset};

const CONTEXT: Context = Context {
    profile: 1,
    slot: 1,
    branch: 1,
    generation: 1,
    catalog: 1,
};
const RULE: Rule = Rule {
    id: 1,
    version: 3,
    categories: 1,
    availability: Availability::Eligible,
    kind: Kind::Found,
    metric: Metric::Distinct,
    window: Window::Attempt,
    target: 2,
};

fn fact(sequence: u64, kind: Kind, subject: u8) -> Fact {
    Fact {
        context: CONTEXT,
        version: FACT_VERSION,
        sequence,
        step: sequence,
        attempt: 1,
        kind,
        subject,
    }
}

fn observer(rules: &[Rule]) -> Observer {
    Observer::new(Config::preset(Preset::Enhanced), CONTEXT, rules).unwrap()
}

fn refused(observer: &mut Observer, facts: &[Fact], expected: Error) {
    let before = observer.clone();
    assert_eq!(observer.apply(facts), Err(expected));
    assert!(*observer == before);
}

#[test]
fn catalog_limits_and_impossible_thresholds() {
    let config = Config::preset(Preset::Enhanced);
    for invalid in [
        Rule { id: 0, ..RULE },
        Rule { version: 0, ..RULE },
        Rule {
            categories: 0,
            ..RULE
        },
        Rule { target: 0, ..RULE },
        Rule {
            target: 129,
            ..RULE
        },
        Rule {
            kind: Kind::Won,
            ..RULE
        },
    ] {
        assert!(matches!(
            Observer::new(config, CONTEXT, &[invalid]),
            Err(Error::InvalidRule)
        ));
    }
    assert!(matches!(
        Observer::new(config, CONTEXT, &[RULE, Rule { version: 4, ..RULE }]),
        Err(Error::DuplicateRule)
    ));
    assert!(matches!(
        Observer::new(config, CONTEXT, &vec![RULE; MAX_RULES + 1]),
        Err(Error::TooManyRules)
    ));
}

#[test]
fn capacity_and_tie_order_are_stable_even_for_a_burst() {
    let rules: Vec<_> = (1..=MAX_RULES as u32)
        .rev()
        .map(|id| Rule {
            id,
            target: 1,
            ..RULE
        })
        .collect();
    let mut observer = observer(&rules);
    let capacity = observer.reserved_bytes();
    let begin = fact(1, Kind::Started, 0);
    let found = Fact {
        step: begin.step,
        ..fact(2, Kind::Found, 127)
    };
    let receipt = observer.apply(&[begin, found, begin]).unwrap();
    assert_eq!(
        receipt,
        Receipt {
            accepted: 2,
            duplicates: 1,
            visited: MAX_RULES,
            checks: MAX_RULES,
            awards: MAX_RULES
        }
    );
    for (i, award) in observer.awards().unwrap().iter().enumerate() {
        assert_eq!(
            *award,
            Award {
                id: i as u32 + 1,
                version: 3,
                sequence: 2,
                step: 1
            }
        );
    }
    let receipt = observer.apply(&[found, fact(3, Kind::Found, 127)]).unwrap();
    assert_eq!((receipt.checks, receipt.awards), (0, 0));
    assert_eq!(observer.reserved_bytes(), capacity);
}

#[test]
fn conflict_after_multiple_facts_is_atomic_and_retryable() {
    let mut observer = observer(&[RULE]);
    let begin = fact(1, Kind::Started, 2);
    let first = fact(2, Kind::Found, 2);
    let next = fact(3, Kind::Found, 3);
    observer.apply(&[begin]).unwrap();
    refused(
        &mut observer,
        &[
            first,
            next,
            Fact {
                subject: 4,
                ..first
            },
        ],
        Error::Conflict,
    );
    refused(
        &mut observer,
        &[first, next, Fact { step: 5, ..begin }],
        Error::Conflict,
    );
    refused(
        &mut observer,
        &[first, next, fact(5, Kind::Won, 2)],
        Error::Gap,
    );
    refused(
        &mut observer,
        &[
            first,
            next,
            Fact {
                step: 1,
                ..fact(4, Kind::Won, 2)
            },
        ],
        Error::ReversedStep,
    );
    let accepted = observer.apply(&[first, next, begin, first]).unwrap();
    assert_eq!(
        (accepted.accepted, accepted.duplicates, accepted.awards),
        (2, 2, 1)
    );
    assert_eq!(observer.apply(&[next, first, begin]).unwrap().duplicates, 3);
}

#[test]
fn rolling_window_expires_without_accepting_ambiguous_replays() {
    let mut observer = observer(&[RULE]);
    let begin = fact(1, Kind::Started, 0);
    let mut batch = vec![begin];
    batch.extend((2..=MAX_BATCH as u64).map(|i| fact(i, Kind::Encountered, i as u8 % 128)));
    refused(&mut observer, &[begin; MAX_BATCH + 1], Error::BatchTooLarge);
    assert_eq!(observer.apply(&batch).unwrap().accepted, MAX_BATCH);
    let boundary = MAX_BATCH - HISTORY;
    assert_eq!(observer.apply(&[batch[boundary]]).unwrap().duplicates, 1);
    refused(&mut observer, &[batch[boundary - 1]], Error::Expired);
    let next = fact(MAX_BATCH as u64 + 1, Kind::Found, 0);
    refused(&mut observer, &[next, batch[boundary]], Error::Expired);
    assert_eq!(observer.apply(&[batch[boundary]]).unwrap().duplicates, 1);
}

#[test]
fn profile_branch_generation_and_catalog_are_part_of_identity() {
    let mut observer = observer(&[RULE]);
    let begin = fact(1, Kind::Started, 0);
    for context in [
        Context {
            profile: 2,
            ..CONTEXT
        },
        Context { slot: 2, ..CONTEXT },
        Context {
            branch: 2,
            ..CONTEXT
        },
        Context {
            generation: 2,
            ..CONTEXT
        },
        Context {
            catalog: 2,
            ..CONTEXT
        },
    ] {
        refused(
            &mut observer,
            &[begin, Fact { context, ..begin }],
            Error::ForeignContext,
        );
    }
    refused(
        &mut observer,
        &[Fact {
            version: 2,
            ..begin
        }],
        Error::UnsupportedVersion,
    );
    refused(
        &mut observer,
        &[Fact {
            sequence: 0,
            ..begin
        }],
        Error::InvalidSequence,
    );
    refused(
        &mut observer,
        &[Fact {
            subject: 128,
            ..begin
        }],
        Error::InvalidSubject,
    );
    refused(
        &mut observer,
        &[Fact {
            sequence: u64::MAX,
            ..begin
        }],
        Error::Gap,
    );
    assert_eq!(observer.apply(&[]).unwrap(), Receipt::default());
}

#[test]
fn attempt_reset_changes_only_attempt_conditions() {
    let mut observer = observer(&[
        RULE,
        Rule {
            id: 2,
            window: Window::Branch,
            ..RULE
        },
    ]);
    observer
        .apply(&[
            fact(1, Kind::Started, 8),
            fact(2, Kind::Found, 4),
            fact(3, Kind::Lost, 8),
        ])
        .unwrap();
    let second = |sequence, kind, subject| Fact {
        attempt: 2,
        ..fact(sequence, kind, subject)
    };
    observer
        .apply(&[
            second(4, Kind::Started, 8),
            second(5, Kind::Found, 5),
            second(6, Kind::Found, 5),
        ])
        .unwrap();
    let stats = observer.statistics().unwrap();
    assert_eq!(stats.attempt.value(Kind::Found, Metric::Occurrences), 2);
    assert_eq!(stats.attempt.value(Kind::Found, Metric::Distinct), 1);
    assert_eq!(stats.branch.value(Kind::Found, Metric::Distinct), 2);
    assert_eq!(stats.attempt.value(Kind::Lost, Metric::Occurrences), 0);
    assert_eq!(
        observer.awards().unwrap(),
        [Award {
            id: 2,
            version: 3,
            sequence: 5,
            step: 5
        }]
    );
    observer
        .apply(&[second(7, Kind::Found, 6), second(8, Kind::Won, 8)])
        .unwrap();
    assert_eq!(observer.awards().unwrap()[1].sequence, 7);
}

#[test]
fn attempt_must_start_once_and_end_in_its_own_dungeon() {
    let mut observer = observer(&[]);
    let start = fact(1, Kind::Started, 4);
    let end = fact(2, Kind::Abandoned, 4);
    for facts in [
        vec![fact(1, Kind::Found, 1)],
        vec![start, fact(2, Kind::Started, 4)],
        vec![start, Fact { attempt: 2, ..end }],
        vec![start, Fact { subject: 3, ..end }],
        vec![start, end, fact(3, Kind::Won, 4)],
        vec![start, end, fact(3, Kind::Started, 4)],
    ] {
        refused(&mut observer, &facts, Error::InvalidAttempt);
    }
    observer.apply(&[start, end]).unwrap();
    assert_eq!(
        observer
            .statistics()
            .unwrap()
            .branch
            .subjects(Kind::Abandoned),
        1 << 4
    );
}

#[test]
fn overlapping_categories_count_once_and_unknowns_stay_unknown() {
    let rule = Rule {
        categories: 3,
        target: 1,
        ..RULE
    };
    let mut observer = observer(&[
        rule,
        Rule {
            id: 2,
            categories: 1,
            target: 3,
            ..rule
        },
        Rule {
            id: 3,
            categories: 2,
            availability: Availability::Excluded,
            ..rule
        },
        Rule {
            id: 4,
            categories: 4,
            availability: Availability::Unknown,
            ..rule
        },
    ]);
    observer
        .apply(&[fact(1, Kind::Started, 0), fact(2, Kind::Found, 0)])
        .unwrap();
    for (categories, confirmed, total) in [
        (1, 1, Some(2)),
        (2, 1, Some(1)),
        (3, 1, Some(2)),
        (4, 0, None),
        (8, 0, Some(0)),
        (u64::MAX, 1, None),
    ] {
        assert_eq!(
            observer.completion(categories),
            Some(Completion { confirmed, total })
        );
    }
    assert_eq!(observer.awards().unwrap().len(), 1);
}

#[test]
fn independent_options_do_not_create_partial_or_phantom_awards() {
    let config = |name| {
        Config::parse(
        format!(r#"{{"version":1,"preset":"custom","switches":[{{"feature":"progress.{name}","enabled":true}}]}}"#).as_bytes(),
        Audience::Player,
    ).unwrap()
    };
    let facts = [
        fact(1, Kind::Started, 0),
        fact(2, Kind::Found, 1),
        fact(3, Kind::Found, 2),
    ];
    let mut disabled =
        Observer::new(Config::preset(Preset::Vanilla), CONTEXT, &[RULE, RULE]).unwrap();
    assert_eq!(disabled.reserved_bytes(), size_of::<Observer>());
    assert_eq!(disabled.apply(&facts).unwrap(), Receipt::default());
    assert_eq!(disabled.last_sequence(), None);
    assert!(disabled.statistics().is_none() && disabled.awards().is_none());
    let mut stats = Observer::new(config("statistics"), CONTEXT, &[RULE, RULE]).unwrap();
    assert_eq!(stats.apply(&facts).unwrap().checks, 0);
    assert!(stats.statistics().is_some() && stats.awards().is_none());
    let mut awards = Observer::new(config("achievements"), CONTEXT, &[RULE]).unwrap();
    assert_eq!(awards.apply(&facts).unwrap().awards, 1);
    assert!(awards.statistics().is_none() && awards.awards().is_some());
}
