//! Synthetic, offline comparison of bounded event reduction with a full scan.
//! The oracle uses ordered sets and a full ledger, never the observer's index.
use sky_core::achievements::{
    Availability, Award, Completion, Context, Counts, Fact, Kind, Metric, Observer, Receipt, Rule,
    Window,
};
use sky_core::config::{Audience, Config, Preset};
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::time::Instant;

const TYPES: [Kind; 9] = [
    Kind::Started,
    Kind::Encountered,
    Kind::Recruited,
    Kind::Found,
    Kind::Used,
    Kind::Milestone,
    Kind::Won,
    Kind::Lost,
    Kind::Abandoned,
];
const BATCHES: [usize; 4] = [1, 8, 64, 128];
const SAMPLES: usize = 9;

fn custom(switches: &str) -> Config {
    Config::parse(
        format!(r#"{{"version":1,"preset":"custom","switches":[{switches}]}}"#).as_bytes(),
        Audience::Player,
    )
    .unwrap()
}

fn fixture(profile: u32) -> (Context, Vec<Rule>, Vec<Fact>) {
    let context = Context {
        profile,
        slot: 1,
        branch: 1,
        generation: 1,
        catalog: profile,
    };
    let rules = (0..1024)
        .rev()
        .map(|i: usize| {
            let rank = i / TYPES.len();
            let kind = TYPES[i % TYPES.len()];
            let window = if rank.is_multiple_of(3) {
                Window::Attempt
            } else {
                Window::Branch
            };
            let target = match (window, kind) {
                (Window::Attempt, Kind::Started | Kind::Won | Kind::Lost | Kind::Abandoned) => 1,
                (Window::Attempt, _) => rank as u64 % 17 + 1,
                _ => rank as u64 + 1,
            };
            let availability = if profile == 2 && i.is_multiple_of(5) {
                Availability::Excluded
            } else if profile == 2 && i.is_multiple_of(11) {
                Availability::Unknown
            } else {
                Availability::Eligible
            };
            Rule {
                id: i as u32 + 1,
                version: 1 + (i % 3) as u16,
                categories: 1 << (i % 4) | if i.is_multiple_of(3) { 16 } else { 0 },
                kind,
                window,
                target,
                availability,
                metric: if rank.is_multiple_of(2) {
                    Metric::Distinct
                } else {
                    Metric::Occurrences
                },
            }
        })
        .collect();
    let mut originals = Vec::new();
    let mut stream = Vec::new();
    for i in 0..768_usize {
        let attempt = i / 64;
        let offset = i % 64;
        let dungeon = (attempt % 7) as u8;
        let (kind, subject) = match offset {
            0 => (Kind::Started, dungeon),
            63 => (TYPES[6 + attempt % 3], dungeon),
            _ => (
                TYPES[1 + offset % 5],
                ((attempt * 17 + offset / 7) % 128) as u8,
            ),
        };
        let fact = Fact {
            context,
            version: 1,
            sequence: i as u64 + 1,
            step: i as u64 / 3,
            attempt: attempt as u32 + 1,
            kind,
            subject,
        };
        originals.push(fact);
        stream.push(fact);
        if i >= 7 && i.is_multiple_of(7) {
            stream.push(originals[i - 7]);
        }
    }
    (context, rules, stream)
}

#[derive(Default)]
struct Tally {
    counts: BTreeMap<u8, u64>,
    unique: BTreeMap<u8, BTreeSet<u8>>,
}

impl Tally {
    fn record(&mut self, fact: Fact) {
        *self.counts.entry(fact.kind as u8).or_default() += 1;
        self.unique
            .entry(fact.kind as u8)
            .or_default()
            .insert(fact.subject);
    }

    fn verify(&self, counts: &Counts) {
        for kind in TYPES {
            let mask = self
                .unique
                .get(&(kind as u8))
                .into_iter()
                .flatten()
                .fold(0_u128, |mask, id| mask | (1_u128 << id));
            assert_eq!(counts.subjects(kind), mask);
            assert_eq!(
                counts.value(kind, Metric::Occurrences),
                self.counts.get(&(kind as u8)).copied().unwrap_or(0)
            );
            assert_eq!(
                counts.value(kind, Metric::Distinct),
                u64::from(mask.count_ones())
            );
        }
    }
}

#[derive(Default)]
struct Oracle {
    totals: Tally,
    attempt: Tally,
    earned: BTreeSet<u32>,
    history: Vec<Award>,
    receipt: Receipt,
}

impl Oracle {
    // This second implementation is for well-formed fixture streams only.
    // It orders simultaneous awards after the fact, independent of input order.
    fn full_scan(rules: &[Rule], stream: &[Fact]) -> Self {
        let mut state = Self::default();
        let mut ledger = BTreeMap::new();
        for &fact in stream {
            if let Some(previous) = ledger.insert(fact.sequence, fact) {
                assert_eq!(previous, fact);
                state.receipt.duplicates += 1;
                continue;
            }
            assert_eq!(fact.sequence, ledger.len() as u64);
            state.receipt.accepted += 1;
            if fact.kind == Kind::Started {
                state.attempt = Tally::default();
            }
            state.totals.record(fact);
            state.attempt.record(fact);
            for rule in rules {
                if rule.kind != fact.kind || rule.availability != Availability::Eligible {
                    continue;
                }
                state.receipt.visited += 1;
                if state.earned.contains(&rule.id) {
                    continue;
                }
                state.receipt.checks += 1;
                let tally = if rule.window == Window::Attempt {
                    &state.attempt
                } else {
                    &state.totals
                };
                let k = rule.kind as u8;
                let progress = match rule.metric {
                    Metric::Occurrences => tally.counts[&k],
                    Metric::Distinct => tally.unique[&k].len() as u64,
                };
                if progress >= rule.target {
                    state.earned.insert(rule.id);
                    state.history.push(Award {
                        id: rule.id,
                        version: rule.version,
                        sequence: fact.sequence,
                        step: fact.step,
                    });
                }
            }
        }
        state.history.sort_by_key(|a| (a.sequence, a.id));
        state.receipt.awards = state.history.len();
        state
    }

    // Expand categories separately and take an explicit union by stable ID.
    fn completion(&self, rules: &[Rule], mask: u64) -> Completion {
        let mut eligible = BTreeSet::new();
        let mut unknown = false;
        for category in [1, 2, 4, 8, 16] {
            if mask & category == 0 {
                continue;
            }
            for rule in rules {
                if rule.categories & category != 0 {
                    match rule.availability {
                        Availability::Eligible => {
                            eligible.insert(rule.id);
                        }
                        Availability::Unknown => unknown = true,
                        Availability::Excluded => {}
                    }
                }
            }
        }
        Completion {
            confirmed: self.earned.intersection(&eligible).count(),
            total: (!unknown).then_some(eligible.len()),
        }
    }

    fn verify(&self, observer: &Observer, rules: &[Rule], count: Receipt, mode: Mode) {
        let mut expected = self.receipt;
        if mode == Mode::Off {
            assert_eq!(count, Receipt::default());
            assert!(observer.last_sequence().is_none());
        } else {
            if mode == Mode::Statistics {
                expected.checks = 0;
                expected.visited = 0;
                expected.awards = 0;
            }
            assert_eq!(count, expected);
            assert_eq!(observer.last_sequence(), Some(expected.accepted as u64));
        }
        if matches!(mode, Mode::All | Mode::Statistics) {
            let stats = observer.statistics().unwrap();
            self.totals.verify(&stats.branch);
            self.attempt.verify(&stats.attempt);
        } else {
            assert!(observer.statistics().is_none());
        }
        if matches!(mode, Mode::All | Mode::Awards) {
            assert_eq!(observer.awards().unwrap(), self.history);
            for mask in [1, 2, 3, 8, 16, 17, 32, u64::MAX] {
                assert_eq!(
                    observer.completion(mask),
                    Some(self.completion(rules, mask))
                );
            }
        } else {
            assert!(observer.awards().is_none());
            assert!(observer.completion(u64::MAX).is_none());
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    All,
    Awards,
    Statistics,
    Off,
}

impl Mode {
    fn config(self, profile: u32) -> Config {
        match self {
            Self::All if profile == 1 => Config::preset(Preset::Enhanced),
            Self::All => custom(
                r#"{"feature":"progress.statistics","enabled":true},{"feature":"progress.achievements","enabled":true}"#,
            ),
            Self::Awards => custom(r#"{"feature":"progress.achievements","enabled":true}"#),
            Self::Statistics => custom(r#"{"feature":"progress.statistics","enabled":true}"#),
            Self::Off => Config::preset(Preset::Vanilla),
        }
    }
}

fn deliver(observer: &mut Observer, stream: &[Fact], batch: usize) -> Receipt {
    let mut total = Receipt::default();
    for facts in stream.chunks(batch) {
        let part = black_box(&mut *observer).apply(black_box(facts)).unwrap();
        total.accepted += part.accepted;
        total.duplicates += part.duplicates;
        total.visited += part.visited;
        total.checks += part.checks;
        total.awards += part.awards;
    }
    total
}

fn timings(mut samples: [u128; SAMPLES]) -> String {
    samples.sort_unstable();
    format!(
        "samples={SAMPLES} min_ns={} median_ns={} max_ns={}",
        samples[0],
        samples[SAMPLES / 2],
        samples[SAMPLES - 1]
    )
}

fn measure(profile: u32) {
    let (context, rules, stream) = fixture(profile);
    let reference = Oracle::full_scan(&rules, &stream);
    let mut samples = [0; SAMPLES];
    for time in &mut samples {
        let start = Instant::now();
        let check = black_box(Oracle::full_scan(black_box(&rules), black_box(&stream)));
        *time = start.elapsed().as_nanos();
        assert_eq!(check.history, reference.history);
    }
    let report = reference.receipt;
    let summary = reference.completion(&rules, u64::MAX);
    let order_sum: u64 = reference
        .history
        .iter()
        .enumerate()
        .map(|(i, a)| (i as u64 + 1) * a.sequence * u64::from(a.id))
        .sum();
    println!(
        "profile={profile} facts={} duplicates={} full_visits={} index_visits={} checks={} awards={} \
         total={:?} order_sum={order_sum} oracle {}",
        report.accepted,
        report.duplicates,
        report.accepted * rules.len(),
        report.visited,
        report.checks,
        report.awards,
        summary.total,
        timings(samples)
    );
    for mode in [Mode::All, Mode::Awards, Mode::Statistics, Mode::Off] {
        let config = mode.config(profile);
        for batch in BATCHES {
            let mut observer = Observer::new(config, context, &rules).unwrap();
            let bytes = observer.reserved_bytes();
            let count = deliver(&mut observer, &stream, batch);
            reference.verify(&observer, &rules, count, mode);
            for time in &mut samples {
                let mut observer = Observer::new(config, context, &rules).unwrap();
                let start = Instant::now();
                let count = black_box(deliver(&mut observer, &stream, batch));
                *time = start.elapsed().as_nanos();
                assert_eq!(observer.reserved_bytes(), bytes);
                reference.verify(&observer, &rules, count, mode);
            }
            println!(
                "profile={profile} mode={mode:?} batch={batch} reserved_bytes={bytes} {}",
                timings(samples)
            );
        }
    }
}

fn main() {
    for profile in [1, 2] {
        measure(profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_attempt_boundary_matches_the_reference_before_reset() {
        let (context, rules, stream) = fixture(2);
        let mut observer = Observer::new(Mode::All.config(2), context, &rules).unwrap();
        let mut count = Receipt::default();
        let mut completed = 0;
        for (i, fact) in stream.iter().enumerate() {
            let part = observer.apply(std::slice::from_ref(fact)).unwrap();
            count.accepted += part.accepted;
            count.duplicates += part.duplicates;
            count.visited += part.visited;
            count.checks += part.checks;
            count.awards += part.awards;
            if part.accepted == 1 && matches!(fact.kind, Kind::Won | Kind::Lost | Kind::Abandoned) {
                let expected = Oracle::full_scan(&rules, &stream[..=i]);
                expected.verify(&observer, &rules, count, Mode::All);
                completed += 1;
            }
        }
        assert_eq!(completed, 12);
    }

    #[test]
    fn separate_oracle_agrees_for_all_batches_profiles_and_settings() {
        for profile in [1, 2] {
            let (context, rules, stream) = fixture(profile);
            let oracle = Oracle::full_scan(&rules, &stream);
            assert_eq!(
                (oracle.receipt.accepted, oracle.receipt.duplicates),
                (768, 109)
            );
            assert_eq!(
                oracle.completion(&rules, u64::MAX).total,
                (profile == 1).then_some(1024)
            );
            for mode in [Mode::All, Mode::Awards, Mode::Statistics, Mode::Off] {
                for batch in BATCHES {
                    let mut observer =
                        Observer::new(mode.config(profile), context, &rules).unwrap();
                    let receipt = deliver(&mut observer, &stream, batch);
                    oracle.verify(&observer, &rules, receipt, mode);
                }
            }
        }
    }
}
