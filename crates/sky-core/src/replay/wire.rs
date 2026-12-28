use super::*;

pub(super) const HEADER: usize = 132;
pub(super) const ROW: usize = 30;
const ACTIONS: u16 = 1;
const TIME: u16 = 1;
const RANDOM: u16 = 1;
const OBSERVATIONS: u16 = 1;

pub(super) fn header(context: Context) -> Result<[u8; HEADER], Error> {
    let mut bytes = [0; HEADER];
    bytes[..6].copy_from_slice(b"SKYRPL");
    for (dst, version) in bytes[6..16].as_chunks_mut::<2>().0.iter_mut().zip([
        FORMAT,
        ACTIONS,
        TIME,
        RANDOM,
        OBSERVATIONS,
    ]) {
        dst.copy_from_slice(&version.to_le_bytes());
    }
    if context.engine == 0 {
        return Err(Error::Version);
    }
    if context.profile == [0; 32] {
        return Err(Error::Profile);
    }
    if context.content == [0; 32] {
        return Err(Error::Content);
    }
    bytes[16..20].copy_from_slice(&context.engine.to_le_bytes());
    bytes[20..52].copy_from_slice(&context.profile);
    bytes[52..84].copy_from_slice(&context.content);
    if let Origin::Native { generation, digest } = context.origin {
        if generation == 0 || digest == [0; 32] {
            return Err(Error::Origin);
        }
        bytes[84..92].copy_from_slice(&generation.to_le_bytes());
        bytes[92..124].copy_from_slice(&digest);
    }
    bytes[124..].copy_from_slice(&context.seed.to_le_bytes());
    Ok(bytes)
}

pub(super) fn check(left: &[u8], right: &[u8]) -> Result<(), Error> {
    for (range, error) in [
        (0..6, Error::Signature),
        (6..20, Error::Version),
        (20..52, Error::Profile),
        (52..84, Error::Content),
        (84..124, Error::Origin),
        (124..132, Error::Seed),
    ] {
        if left[range.clone()] != right[range] {
            return Err(error);
        }
    }
    Ok(())
}

pub(super) fn encode(at: Stamp, action: Action, effect: u64) -> Result<[u8; ROW], Error> {
    let (tag, a, b) = match action {
        Action::Buttons(mask) if mask < 4096 => (1, u32::from(mask), 0),
        Action::Touch { x, y } if y < 192 => (2, u32::from(x), u32::from(y)),
        Action::Lift => (3, 0, 0),
        Action::Cancel => (4, 0, 0),
        Action::Decision { target, choice } if target != 0 => (5, target, u32::from(choice)),
        Action::RepeatTicks(value) if value != 0 => (6, u32::from(value), 0),
        Action::Response { request, result } => match result {
            External::ClockSeconds(seconds) => (7, request, seconds),
            External::Entropy(value) => (8, request, value),
            External::StorageFailure => (9, request, 0),
        },
        Action::End if at.phase == Phase::After => (255, 0, 0),
        _ => return Err(Error::Invalid(at)),
    };
    let mut bytes = [0; ROW];
    bytes[..8].copy_from_slice(&at.tick.to_le_bytes());
    bytes[8] = u8::from(at.phase == Phase::After);
    bytes[9..13].copy_from_slice(&at.rank.to_le_bytes());
    bytes[13] = tag;
    bytes[14..18].copy_from_slice(&a.to_le_bytes());
    bytes[18..22].copy_from_slice(&b.to_le_bytes());
    bytes[22..].copy_from_slice(&effect.to_le_bytes());
    Ok(bytes)
}

pub(super) fn decode(row: &[u8; ROW]) -> Result<(Stamp, Action, u64), Error> {
    // Every offset is constant and applies to an exact-size row.
    let at = Stamp {
        tick: u64::from_le_bytes(row[..8].try_into().unwrap()),
        phase: if row[8] == 0 {
            Phase::Before
        } else {
            Phase::After
        },
        rank: u32::from_le_bytes(row[9..13].try_into().unwrap()),
    };
    let a = u32::from_le_bytes(row[14..18].try_into().unwrap());
    let b = u32::from_le_bytes(row[18..22].try_into().unwrap());
    let effect = u64::from_le_bytes(row[22..].try_into().unwrap());
    let action = match row[13] {
        1 => Action::Buttons(a as u16),
        2 => Action::Touch {
            x: a as u8,
            y: b as u8,
        },
        3 => Action::Lift,
        4 => Action::Cancel,
        5 => Action::Decision {
            target: a,
            choice: b as u16,
        },
        6 => Action::RepeatTicks(a as u8),
        7 => Action::Response {
            request: a,
            result: External::ClockSeconds(b),
        },
        8 => Action::Response {
            request: a,
            result: External::Entropy(b),
        },
        9 => Action::Response {
            request: a,
            result: External::StorageFailure,
        },
        255 => Action::End,
        _ => return Err(Error::Invalid(at)),
    };
    // Reject discarded high bits, unknown phases and nonzero unused fields.
    if encode(at, action, effect)? != *row {
        return Err(Error::Invalid(at));
    }
    Ok((at, action, effect))
}
