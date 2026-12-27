//! Generate one translation unit per language, with a matching external ABI.
use std::fmt::Write;

pub struct Corpus {
    pub rust: String,
    pub c: String,
    pub input: Vec<u8>,
    pub answers: Vec<u64>,
}

fn keys(index: u32) -> (u32, u32) {
    (
        (index + 1).wrapping_mul(0x9e37_79b9),
        0x7fa4_91dd ^ (index << 16),
    )
}

fn programs(blocks: u32) -> (String, String) {
    let mut rs = String::from("#![no_std]\n");
    let mut c = String::from(
        "typedef __UINT32_TYPE__ U;\ntypedef __UINT64_TYPE__ W;\n\
         _Static_assert(sizeof(U) == 4 && sizeof(W) == 8, \"width\");\n",
    );
    for index in 0..blocks {
        let (k, m) = keys(index);
        writeln!(
            rs,
            r#"// SAFETY: One generated object per executable, unique, value-only symbols.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn scale_block_{index}(s: u64, t: u32) -> u64 {{
    let mut a = s as u32;
    let mut b = (s >> 32) as u32;
    if (a ^ t ^ {k}) & 1 != 0 {{
        a = a.wrapping_add({k}).rotate_left(5) ^ b;
        b = b.wrapping_add(a) ^ t;
    }} else {{
        b = (b ^ {m}).rotate_right(7).wrapping_add(a);
        a = a.wrapping_sub(b) ^ t;
    }}
    (u64::from(b) << 32) | u64::from(a)
}}"#
        )
        .unwrap();
        writeln!(
            c,
            r#"__attribute__((noinline)) W scale_block_{index}(W s, U t) {{
    U a = (U)s, b = (U)(s >> 32);
    if ((a ^ t ^ {k}u) & 1u) {{
        a += {k}u;
        a = ((a << 5) | (a >> 27)) ^ b;
        b = (b + a) ^ t;
    }} else {{
        b ^= {m}u;
        b = ((b >> 7) | (b << 25)) + a;
        a = (a - b) ^ t;
    }}
    return ((W)b << 32) | a;
}}"#
        )
        .unwrap();
    }
    rs.push_str("// SAFETY: One generated object per executable, value-only ABI.\n\
        #[unsafe(no_mangle)]\npub extern \"C\" fn scale_run(i: u32, t: u32, s: u64) -> u64 {\nmatch i {\n");
    c.push_str("W scale_run(U i, U t, W s) {\nswitch(i) {\n");
    for i in 0..blocks {
        writeln!(rs, "{i} => scale_block_{i}(s, t),").unwrap();
        writeln!(c, "case {i}u: return scale_block_{i}(s, t);").unwrap();
    }
    rs.push_str("_ => s,\n}\n}\n");
    c.push_str("default: return s;\n}\n}\n");
    (rs, c)
}

// Use wider arithmetic, parity of a sum, and explicit halves for the oracle.
// This oracle shares the constants but neither emitter nor compiled code.
fn reference(index: u32, token: u32, state: u64) -> u64 {
    const MOD: u64 = 1 << 32;
    const MASK: u64 = MOD - 1;
    let (k, m) = keys(index);
    let (k, m, t) = (u64::from(k), u64::from(m), u64::from(token));
    let (x, y) = (state & MASK, state >> 32);
    let (a, b) = if (x + t + k) % 2 == 1 {
        let x = (x + k) % MOD;
        let a = ((x * 32) % MOD + x / (1 << 27)) ^ y;
        (a, ((y + a) % MOD) ^ t)
    } else {
        let y = y ^ m;
        let b = (y / 128 + (y % 128) * (1 << 25) + x) % MOD;
        (((x + MOD - b) % MOD) ^ t, b)
    };
    (b << 32) | a
}

pub fn corpus(blocks: u32) -> Corpus {
    let (rust, c) = programs(blocks);
    let mut input = Vec::new();
    let mut answers = Vec::new();
    let mut add = |index: u32, token: u32, state: u64| {
        input.extend(index.to_le_bytes());
        input.extend(token.to_le_bytes());
        input.extend(state.to_le_bytes());
        let next = if index < blocks {
            reference(index, token, state)
        } else {
            state
        };
        answers.push(next);
        next
    };
    for index in 0..blocks {
        for (state, token) in [
            (0, 0),
            (u64::MAX, u32::MAX),
            (0x7fff_ffff_8000_0000, 0x1357_9bde),
            (0xf61a_d105_283e_6b79, 0xe7d2_4311),
        ] {
            // Toggling bit zero exercises both alternatives for each state.
            add(index, token, state);
            add(index, token ^ 1, state);
        }
    }
    let mut state = 0x412b_05fe_f841_a32d;
    for tick in 0_u32..2048 {
        state = add((state as u32) % blocks, tick.wrapping_mul(733), state);
    }
    add(blocks, 0, state);
    add(u32::MAX, 1, !state);
    Corpus {
        rust,
        c,
        input,
        answers,
    }
}

// Linked separately to each measured Windows object, without LTO. The caller
// passes only locally generated input records through a redirected file.
pub const DRIVER: &str = r#"
use std::io::{Read, Write};
// SAFETY: Links one project-generated scale_run. It accepts all bit patterns
// of these exact-width scalar arguments and has no pointer preconditions.
unsafe extern "C" { safe fn scale_run(i: u32, t: u32, s: u64) -> u64; }
fn main() {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes.len() % 16, 0);
    let mut out = std::io::stdout().lock();
    for row in bytes.as_chunks::<16>().0 {
        let i = u32::from_le_bytes(row[0..4].try_into().unwrap());
        let t = u32::from_le_bytes(row[4..8].try_into().unwrap());
        let s = u64::from_le_bytes(row[8..16].try_into().unwrap());
        out.write_all(&scale_run(i,t,s).to_le_bytes()).unwrap();
    }
}
"#;

pub fn compare(output: &[u8], answers: &[u64]) -> Result<(), String> {
    if output.len() != answers.len() * 8 {
        return Err(format!(
            "expected {} answers, got {} bytes",
            answers.len(),
            output.len()
        ));
    }
    for (index, (&bytes, &expected)) in output.as_chunks::<8>().0.iter().zip(answers).enumerate() {
        let actual = u64::from_le_bytes(bytes);
        if actual != expected {
            return Err(format!(
                "row {index}: got {actual:#x}, expected {expected:#x}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_paths_and_invalid_indices_are_observable() {
        let cases = corpus(32);
        assert_eq!(cases.answers.len(), 32 * 8 + 2048 + 2);
        assert_eq!(cases.input.len(), cases.answers.len() * 16);
        // Block zero, all-zero state. Token zero selects add, one selects subtract.
        assert_eq!(cases.answers[0], 0xc6ef_3733_c6ef_3733);
        assert_eq!(cases.answers[1], 0xbaff_4923_4500_b6dc);
        for (row, answer) in cases
            .input
            .as_chunks::<16>()
            .0
            .iter()
            .rev()
            .zip(cases.answers.iter().rev())
            .take(2)
        {
            assert_eq!(row[8..16], answer.to_le_bytes());
        }
    }

    #[test]
    fn verifier_rejects_missing_or_wrong_answers() {
        let mut bytes = 0x0123_4567_89ab_cdef_u64.to_le_bytes();
        let answers = [0x0123_4567_89ab_cdef];
        assert!(compare(&bytes[..7], &answers).is_err());
        assert_eq!(compare(&bytes, &answers), Ok(()));
        bytes[7] ^= 0x80;
        assert!(compare(&bytes, &answers).is_err());
    }
}
