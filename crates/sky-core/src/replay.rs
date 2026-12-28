//! A private, bounded input journal. No host paths, slot handles or machine
//! snapshots. All numbers are little endian. Observations never drive playback.
use sha2::{Digest, Sha256};

#[cfg(test)]
mod tests;
mod wire;

pub const FORMAT: u16 = 1;
pub const MAX_EVENTS: usize = 65_536;
pub const MAX_BYTES: usize = wire::HEADER + (MAX_EVENTS + 1) * wire::ROW + 32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Fresh,
    /// Identity of a validated, isolated normal save. No storage authority.
    Native {
        generation: u64,
        digest: [u8; 32],
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Context {
    pub engine: u32,
    /// Resolved logical options and ordered mods, including boot policy.
    pub profile: [u8; 32],
    /// Content revision, region and language.
    pub content: [u8; 32],
    pub origin: Origin,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp {
    pub tick: u64,
    pub phase: Phase,
    pub rank: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum External {
    ClockSeconds(u32),
    Entropy(u32),
    StorageFailure,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Complete resolved button mask, including releases.
    Buttons(u16),
    Touch {
        x: u8,
        y: u8,
    },
    Lift,
    Cancel,
    Decision {
        target: u32,
        choice: u16,
    },
    RepeatTicks(u8),
    Response {
        request: u32,
        result: External,
    },
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Limit,
    Incomplete,
    Signature,
    Version,
    Profile,
    Content,
    Origin,
    Seed,
    Integrity,
    Order(Stamp),
    Request(Stamp),
    Invalid(Stamp),
    Input(Stamp),
    Effect(Stamp),
}

#[derive(Default)]
struct Cursor {
    previous: Option<Stamp>,
    requests: u32,
}

impl Cursor {
    fn admit(&mut self, rank: u32, at: Stamp, action: Action) -> Result<(), Error> {
        if at.rank != rank || self.previous.is_some_and(|last| last >= at) {
            return Err(Error::Order(at));
        }
        if let Action::Response { request, .. } = action {
            if request != self.requests + 1 {
                return Err(Error::Request(at));
            }
            self.requests = request;
        }
        self.previous = Some(at);
        Ok(())
    }
}

/// One preallocation. Any refused admission permanently invalidates this capture.
pub struct Recorder {
    bytes: Vec<u8>,
    limit: usize,
    cursor: Cursor,
    incomplete: bool,
}

impl Recorder {
    pub fn new(context: Context, limit: usize) -> Result<Self, Error> {
        if limit > MAX_EVENTS {
            return Err(Error::Limit);
        }
        let header = wire::header(context)?;
        let mut bytes = Vec::with_capacity(wire::HEADER + (limit + 1) * wire::ROW + 32);
        bytes.extend(header);
        Ok(Self {
            bytes,
            limit,
            cursor: Cursor::default(),
            incomplete: false,
        })
    }

    fn rank(&self) -> u32 {
        ((self.bytes.len() - wire::HEADER) / wire::ROW) as u32
    }

    pub fn push(&mut self, at: Stamp, action: Action, effect: u64) -> Result<(), Error> {
        if self.incomplete {
            return Err(Error::Incomplete);
        }
        self.incomplete = true;
        if self.rank() as usize >= self.limit {
            return Err(Error::Limit);
        }
        if action == Action::End {
            return Err(Error::Invalid(at));
        }
        self.cursor.admit(self.rank(), at, action)?;
        self.bytes.extend(wire::encode(at, action, effect)?);
        self.incomplete = false;
        Ok(())
    }

    pub fn finish(mut self, tick: u64, effect: u64) -> Result<Vec<u8>, Error> {
        if self.incomplete {
            return Err(Error::Incomplete);
        }
        let at = Stamp {
            tick,
            phase: Phase::After,
            rank: self.rank(),
        };
        self.cursor.admit(self.rank(), at, Action::End)?;
        self.bytes.extend(wire::encode(at, Action::End, effect)?);
        let digest = Sha256::digest(&self.bytes);
        self.bytes.extend(digest);
        Ok(self.bytes)
    }
}

/// A session may only be created after the full journal has been admitted.
pub struct Replay<'a> {
    header: &'a [u8],
    rows: &'a [[u8; wire::ROW]],
}

impl<'a> Replay<'a> {
    pub fn open(bytes: &'a [u8], expected: Context) -> Result<Self, Error> {
        if bytes.len() > MAX_BYTES {
            return Err(Error::Limit);
        }
        if bytes.len() < wire::HEADER + wire::ROW + 32 {
            return Err(Error::Incomplete);
        }
        let (body, digest) = bytes.split_at(bytes.len() - 32);
        let (header, data) = body.split_at(wire::HEADER);
        wire::check(header, &wire::header(expected)?)?;
        if Sha256::digest(body)[..] != *digest {
            return Err(Error::Integrity);
        }
        let (rows, rest) = data.as_chunks::<{ wire::ROW }>();
        if !rest.is_empty() {
            return Err(Error::Incomplete);
        }
        let mut cursor = Cursor::default();
        for (i, row) in rows.iter().enumerate() {
            let (at, action, _) = wire::decode(row)?;
            cursor.admit(i as u32, at, action)?;
            if (action == Action::End) != (i + 1 == rows.len()) {
                return Err(Error::Incomplete);
            }
        }
        Ok(Self { header, rows })
    }

    /// Apply to a newly initialized isolated model. Return None for a missing
    /// request, late input, or unconsumed external demand at the end.
    pub fn verify(&self, mut apply: impl FnMut(Stamp, Action) -> Option<u64>) -> Result<(), Error> {
        for row in self.rows {
            let (at, action, effect) = wire::decode(row)?;
            let observed = apply(at, action).ok_or(Error::Input(at))?;
            if observed != effect {
                return Err(Error::Effect(at));
            }
        }
        Ok(())
    }

    /// Compare two complete captures, reporting the earliest affected instant.
    pub fn compare(&self, other: &Self) -> Result<(), Error> {
        wire::check(self.header, other.header)?;
        for (a, b) in self.rows.iter().zip(other.rows) {
            if a != b {
                let (at, action, _) = wire::decode(a)?;
                let (bt, other_action, _) = wire::decode(b)?;
                return Err(if at != bt || action != other_action {
                    Error::Input(at.min(bt))
                } else {
                    Error::Effect(at)
                });
            }
        }
        // A proper prefix is impossible: both streams have exactly one final End.
        Ok(())
    }
}
