//! Bounded, in-memory observation of synthetic domain facts. No file, time,
//! network, rendering or simulation callback. A new observer starts at sequence 1.
use crate::config::{Config, Feature};

#[cfg(test)]
mod tests;

pub const MAX_RULES: usize = 4096;
pub const MAX_BATCH: usize = 128;
pub const HISTORY: usize = 32;
pub const FACT_VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Context {
    pub profile: u32,
    pub slot: u32,
    pub branch: u32,
    pub generation: u64,
    pub catalog: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Kind {
    Started,
    Encountered,
    Recruited,
    Found,
    Used,
    Milestone,
    Won,
    Lost,
    Abandoned,
}

const KINDS: usize = Kind::Abandoned as usize + 1;

impl Kind {
    fn ends_attempt(self) -> bool {
        matches!(self, Self::Won | Self::Lost | Self::Abandoned)
    }
}

/// Subjects are synthetic catalog positions 0..127. Start and end identify
/// the same dungeon. Other facts use their own domain's positions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fact {
    pub context: Context,
    pub version: u8,
    pub sequence: u64,
    pub step: u64,
    pub attempt: u32,
    pub kind: Kind,
    pub subject: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Availability {
    Eligible,
    Excluded,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Metric {
    Occurrences,
    Distinct,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Window {
    Branch,
    Attempt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rule {
    pub id: u32,
    pub version: u16,
    pub categories: u64,
    pub availability: Availability,
    pub kind: Kind,
    pub metric: Metric,
    pub window: Window,
    pub target: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Award {
    pub id: u32,
    pub version: u16,
    pub sequence: u64,
    pub step: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Completion {
    pub confirmed: usize,
    /// None means unknown. Some(0) means no eligible objectives.
    pub total: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Receipt {
    pub accepted: usize,
    pub duplicates: usize,
    /// Matched subscriptions, including previously awarded objectives.
    pub visited: usize,
    /// Threshold comparisons after removing previously awarded objectives.
    pub checks: usize,
    pub awards: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    TooManyRules,
    InvalidRule,
    DuplicateRule,
    BatchTooLarge,
    ForeignContext,
    UnsupportedVersion,
    InvalidSequence,
    Conflict,
    Expired,
    Gap,
    ReversedStep,
    InvalidSubject,
    InvalidAttempt,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Counts {
    occurrences: [u64; KINDS],
    subjects: [u128; KINDS],
}

impl Counts {
    pub fn value(&self, kind: Kind, metric: Metric) -> u64 {
        match metric {
            Metric::Occurrences => self.occurrences[kind as usize],
            Metric::Distinct => u64::from(self.subjects[kind as usize].count_ones()),
        }
    }

    pub fn subjects(&self, kind: Kind) -> u128 {
        self.subjects[kind as usize]
    }

    fn record(&mut self, fact: &Fact) {
        // A counter cannot exceed the validated, contiguous u64 sequence.
        self.occurrences[fact.kind as usize] += 1;
        self.subjects[fact.kind as usize] |= 1_u128 << fact.subject;
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Statistics {
    pub branch: Counts,
    /// The current or last closed attempt. Reset only by a new start.
    pub attempt: Counts,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Cursor {
    context: Context,
    last: u64,
    step: u64,
    attempt: u32,
    active_dungeon: Option<u8>,
    recent: [Option<Fact>; HISTORY],
}

impl Cursor {
    // All fallible checks run on a private candidate, including the duplicate
    // window. A late contradiction cannot displace an earlier proof.
    fn admit(&mut self, fact: &Fact) -> Result<bool, Error> {
        if fact.context != self.context {
            return Err(Error::ForeignContext);
        }
        if fact.version != FACT_VERSION {
            return Err(Error::UnsupportedVersion);
        }
        if fact.sequence == 0 {
            return Err(Error::InvalidSequence);
        }
        let entry = &mut self.recent[(fact.sequence % HISTORY as u64) as usize];
        if fact.sequence <= self.last {
            return match entry {
                Some(known) if known == fact => Ok(false),
                Some(known) if known.sequence == fact.sequence => Err(Error::Conflict),
                _ => Err(Error::Expired),
            };
        }
        // The strictly greater sequence proves that last + 1 fits.
        if fact.sequence != self.last + 1 {
            return Err(Error::Gap);
        }
        if fact.step < self.step {
            return Err(Error::ReversedStep);
        }
        if fact.subject >= 128 {
            return Err(Error::InvalidSubject);
        }
        if fact.kind == Kind::Started {
            if self.active_dungeon.is_some() || fact.attempt <= self.attempt {
                return Err(Error::InvalidAttempt);
            }
            self.attempt = fact.attempt;
            self.active_dungeon = Some(fact.subject);
        } else {
            if fact.attempt != self.attempt || self.active_dungeon.is_none() {
                return Err(Error::InvalidAttempt);
            }
            if fact.kind.ends_attempt() {
                if self.active_dungeon != Some(fact.subject) {
                    return Err(Error::InvalidAttempt);
                }
                self.active_dungeon = None;
            }
        }
        *entry = Some(*fact);
        self.last = fact.sequence;
        self.step = fact.step;
        Ok(true)
    }
}

#[derive(Clone, Eq, PartialEq)]
struct Index {
    rules: Vec<Rule>,
    subscriptions: [Vec<usize>; KINDS],
    earned: Vec<bool>,
    history: Vec<Award>,
}

impl Index {
    fn compile(rules: &[Rule]) -> Result<Self, Error> {
        if rules.len() > MAX_RULES {
            return Err(Error::TooManyRules);
        }
        let mut rules = rules.to_vec();
        rules.sort_unstable_by_key(|r| r.id);
        let mut subscriptions: [Vec<usize>; KINDS] = std::array::from_fn(|_| Vec::new());
        for (i, r) in rules.iter().enumerate() {
            if r.id == 0
                || r.version == 0
                || r.categories == 0
                || r.target == 0
                || (r.metric == Metric::Distinct && r.target > 128)
                || (r.window == Window::Attempt
                    && (r.kind == Kind::Started || r.kind.ends_attempt())
                    && r.target > 1)
            {
                return Err(Error::InvalidRule);
            }
            if i > 0 && rules[i - 1].id == r.id {
                return Err(Error::DuplicateRule);
            }
            if r.availability == Availability::Eligible {
                subscriptions[r.kind as usize].push(i);
            }
        }
        Ok(Self {
            subscriptions,
            earned: vec![false; rules.len()],
            history: Vec::with_capacity(rules.len()),
            rules,
        })
    }

    fn observe(&mut self, fact: &Fact, stats: &Statistics, receipt: &mut Receipt) {
        receipt.visited += self.subscriptions[fact.kind as usize].len();
        for &i in &self.subscriptions[fact.kind as usize] {
            if self.earned[i] {
                continue;
            }
            receipt.checks += 1;
            let rule = &self.rules[i];
            let counts = match rule.window {
                Window::Branch => &stats.branch,
                Window::Attempt => &stats.attempt,
            };
            if counts.value(rule.kind, rule.metric) >= rule.target {
                self.earned[i] = true;
                receipt.awards += 1;
                self.history.push(Award {
                    id: rule.id,
                    version: rule.version,
                    sequence: fact.sequence,
                    step: fact.step,
                });
            }
        }
    }

    fn completion(&self, categories: u64) -> Completion {
        let mut result = Completion {
            confirmed: 0,
            total: Some(0),
        };
        for (rule, &earned) in self.rules.iter().zip(&self.earned) {
            if rule.categories & categories == 0 {
                continue;
            }
            match rule.availability {
                Availability::Unknown => result.total = None,
                Availability::Eligible => {
                    result.confirmed += usize::from(earned);
                    result.total = result.total.map(|n| n + 1);
                }
                Availability::Excluded => {}
            }
        }
        result
    }
}

#[cfg_attr(test, derive(Clone, Eq, PartialEq))]
struct State {
    cursor: Cursor,
    statistics: Statistics,
    expose_statistics: bool,
    index: Option<Index>,
}

/// A disabled observer holds no catalog or counters and ignores even malformed
/// input. A fresh context is needed after a period without observation.
#[cfg_attr(test, derive(Clone, Eq, PartialEq))]
pub struct Observer(Option<Box<State>>);

impl Observer {
    pub fn new(config: Config, context: Context, rules: &[Rule]) -> Result<Self, Error> {
        let expose_statistics = config.enabled(Feature::Statistics);
        let achievements = config.enabled(Feature::Achievements);
        if !achievements && !expose_statistics {
            return Ok(Self(None));
        }
        let index = if achievements {
            Some(Index::compile(rules)?)
        } else {
            None
        };
        Ok(Self(Some(Box::new(State {
            cursor: Cursor {
                context,
                last: 0,
                step: 0,
                attempt: 0,
                active_dungeon: None,
                recent: [None; HISTORY],
            },
            statistics: Statistics::default(),
            expose_statistics,
            index,
        }))))
    }

    /// Reject the whole batch on error. No allocations occur after construction.
    pub fn apply(&mut self, facts: &[Fact]) -> Result<Receipt, Error> {
        let Some(state) = self.0.as_mut() else {
            return Ok(Receipt::default());
        };
        if facts.len() > MAX_BATCH {
            return Err(Error::BatchTooLarge);
        }
        let mut next = state.cursor.clone();
        let mut fresh = 0_u128;
        for (i, fact) in facts.iter().enumerate() {
            if next.admit(fact)? {
                fresh |= 1_u128 << i;
            }
        }
        let accepted = fresh.count_ones() as usize;
        let mut receipt = Receipt {
            accepted,
            duplicates: facts.len() - accepted,
            ..Receipt::default()
        };
        for (i, fact) in facts.iter().enumerate() {
            if fresh & (1_u128 << i) == 0 {
                continue;
            }
            if fact.kind == Kind::Started {
                state.statistics.attempt = Counts::default();
            }
            state.statistics.branch.record(fact);
            state.statistics.attempt.record(fact);
            if let Some(index) = &mut state.index {
                index.observe(fact, &state.statistics, &mut receipt);
            }
        }
        state.cursor = next;
        Ok(receipt)
    }

    pub fn last_sequence(&self) -> Option<u64> {
        self.0.as_ref().map(|s| s.cursor.last)
    }

    pub fn statistics(&self) -> Option<&Statistics> {
        let state = self.0.as_ref()?;
        state.expose_statistics.then_some(&state.statistics)
    }

    pub fn awards(&self) -> Option<&[Award]> {
        Some(self.0.as_ref()?.index.as_ref()?.history.as_slice())
    }

    /// Count a union of category bits. Pass u64::MAX for the full catalog.
    pub fn completion(&self, categories: u64) -> Option<Completion> {
        Some(self.0.as_ref()?.index.as_ref()?.completion(categories))
    }

    /// Inline storage and reserved element bytes. Excludes allocator overhead.
    pub fn reserved_bytes(&self) -> usize {
        let mut bytes = size_of::<Self>();
        if let Some(state) = &self.0 {
            bytes += size_of::<State>();
            if let Some(index) = &state.index {
                bytes += index.rules.capacity() * size_of::<Rule>()
                    + index.earned.capacity() * size_of::<bool>()
                    + index.history.capacity() * size_of::<Award>()
                    + index
                        .subscriptions
                        .iter()
                        .map(|v| v.capacity() * size_of::<usize>())
                        .sum::<usize>();
            }
        }
        bytes
    }
}
