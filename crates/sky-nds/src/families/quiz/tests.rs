use super::*;
use crate::{families::tests::source, world::portrait::nitro};

#[test]
fn each_temperament_can_keep_its_starter_or_earn_a_matching_base() {
    let mut frequency = [0; 5];
    for (p, &group) in AFFINITY.iter().enumerate() {
        let mut points = [0u8; 16];
        points[p] = 10;
        assert_eq!(branch(&points, &[4 * p as u8; 8]), group);
        frequency[group] += 1;
        let b = &BRANCHES[group];
        for gender in 0..=1 {
            let mut retained = 0;
            let mut new = 0;
            for a in b.questions[0].options {
                for c in b.questions[1].options {
                    if let Some(id) = outcome(group, a.1 + c.1, true, p, gender) {
                        assert_eq!(id, b.base + 600 * u16::from(gender));
                        new += 1;
                    } else {
                        retained += 1;
                    }
                }
            }
            assert_eq!((retained, new), (6, 3));
            assert!(outcome(group, 3, false, p, gender).is_none());
        }
    }
    assert!(frequency.iter().all(|n| (3..=4).contains(n)));
}

#[test]
fn questions_are_unique_and_fit_the_native_buffers() {
    let mut seen = std::collections::BTreeSet::new();
    for b in &BRANCHES {
        for q in &b.questions {
            assert!(seen.insert(q.prompt));
            assert!(q.prompt.lines().count() <= 3);
            assert!(super::super::messages::encode(q.prompt).unwrap().len() < 512);
            let mut weights = [false; 3];
            for &(label, weight, trait_id) in &q.options {
                assert!(seen.insert(label));
                assert!(super::super::messages::encode(label).unwrap().len() < 64);
                assert!(!label.contains('\n') && trait_id < 16);
                weights[usize::from(weight)] = true;
            }
            assert_eq!(weights, [true; 3]);
        }
    }
    assert_eq!(seen.len(), 40);
}

#[test]
#[ignore = "requires a verified C2SP cartridge"]
fn private_native_partner_lists_fit_and_respect_both_types() {
    let cart = source().with_families().unwrap();
    let code = &cart.bytes[cart.overlays[13].source.clone()];
    let table = nitro::file(&cart.bytes, b"BALANCE", b"monster.md").unwrap();
    let kind = |id: u16| {
        let pos = 8 + 68 * usize::from(id) + 20;
        table[pos..pos + 2]
            .iter()
            .filter(|&&id| id != 0)
            .fold(0u32, |mask, &id| mask | (1 << (id - 1)))
    };
    let mut ram = Memory::new(vec![0; crate::boot::RAM].into_boxed_slice());
    let mut present = [0usize; 5];
    for hero in (0..32)
        .map(|i| half(code, 0x1f78 + 2 * i))
        .chain(BRANCHES.iter().flat_map(|b| [b.base, b.base + 600]))
    {
        let mask = kind(hero);
        for roll in 0..21 {
            let valid: Vec<_> = (0..21)
                .map(|i| half(code, 0x1f4c + 2 * ((i + roll) % 21)))
                .filter(|&id| kind(id) & mask == 0)
                .collect();
            ram.bytes[..SIZE].fill(0xa5);
            ram.store::<4>(0x370, valid.len() as u32);
            for (i, &id) in valid.iter().enumerate() {
                ram.store::<2>(CHOICES + 2 * i, id.into());
            }
            partners(&mut ram, 0, mask, roll);
            let n = word(&ram.bytes, 0x370) as usize;
            let result: Vec<_> = (0..n).map(|i| half(&ram.bytes, CHOICES + 2 * i)).collect();
            assert!(n <= 25 && result[0] == valid[0]);
            assert!(
                result[..6]
                    .iter()
                    .any(|id| (537..=551).contains(&(id % 600)))
            );
            assert!(
                result
                    .iter()
                    .copied()
                    .filter(|id| id % 600 < 537)
                    .eq(valid.iter().copied())
            );
            assert!(ram.bytes[CHOICES + 2 * n..SIZE].iter().all(|&x| x == 0xa5));
            for (i, b) in BRANCHES.iter().enumerate() {
                let expected = kind(b.partner) & mask == 0;
                assert_eq!(result.contains(&b.partner), expected);
                present[i] += usize::from(expected);
            }
            assert_eq!(
                result.len(),
                result
                    .iter()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            );
        }
    }
    assert!(!present.contains(&0));
}

#[test]
#[ignore = "requires the resident French glyphs of a verified cartridge"]
fn private_french_prompts_fit_the_existing_windows() {
    let m = crate::families::tests::active();
    let font = m.peek::<true>(0x022a839c, 4).unwrap();
    assert_eq!(m.peek::<true>(font, 4), Some(231));
    let mut peak = [0; 3];
    let mut check = |s: &str, column: usize, limit: u32| {
        let mut width = 0;
        let mut control = false;
        for byte in super::super::messages::encode(s).unwrap() {
            match byte {
                b'[' => control = true,
                b']' => control = false,
                b'\n' => width = 0,
                _ if control => {}
                b if b >= 32 => {
                    let at = font + 4 + 28 * u32::from(b - 32);
                    assert_eq!(m.peek::<true>(at, 2), Some(u32::from(b)));
                    let advance = m.peek::<true>(at + 2, 1).unwrap();
                    assert!((2..=12).contains(&advance));
                    width += advance;
                    peak[column] = peak[column].max(width);
                    assert!(width <= limit, "width {width}: {s}");
                }
                _ => panic!("invalid visible glyph"),
            }
        }
        assert!(!control);
    };
    for b in &BRANCHES {
        for q in &b.questions {
            check(q.prompt, 0, 222);
            for &(label, _, _) in &q.options {
                check(label, 1, 194);
            }
        }
        for page in b.result.split("[P]") {
            assert!(page.lines().count() <= 3);
            check(page, 2, 222);
        }
    }
    println!("widest lines in pixels (prompts, choices, results) {peak:?}");
}

#[test]
#[ignore = "requires the original quiz scoring tables"]
fn private_simulated_answers_reach_every_old_and_new_result() {
    let cart = source();
    let ov = &cart.bytes[cart.overlays[13].source.clone()];
    let mut seed = 0x5ca1_45b8u32;
    let mut pick = |limit: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(seed) * limit as u64) >> 32) as usize
    };
    let mut old = [[0usize; 16]; 2];
    let mut new = [[0usize; 5]; 2];
    let mut pairs = [0usize; 5];
    for trial in 0..100_000 {
        let gender = trial % 2;
        let mut available = std::array::from_fn::<_, 16, _>(|i| i);
        let mut deck = [0u8; 8];
        let mut points = [0u8; 16];
        for (i, q) in deck.iter_mut().enumerate() {
            available.swap(i, i + pick(16 - i));
            let question = 4 * available[i] + pick(4);
            *q = question as u8;
            let answer = &ov[0x2de4 + 2 * question..];
            assert!((2..=4).contains(&answer[0]));
            let chosen = usize::from(answer[1]) + pick(usize::from(answer[0]));
            assert!(chosen < 171);
            let weights = &ov[0x2250 + 16 * chosen..];
            for (p, w) in points.iter_mut().zip(weights) {
                *p += w;
            }
        }
        let candidate = branch(&points, &deck);
        pairs[candidate] += 1;
        let pronounced = points.iter().any(|&v| v >= 8);
        let mut score = 0;
        for q in &BRANCHES[candidate].questions {
            let (_, value, nature) = q.options[pick(3)];
            score += value;
            points[nature] += 1;
        }
        if trial % 4 < 2 {
            let base = 0x1edc + 4 * gender;
            for &k in &ov[base..base + 4] {
                if k == 16 {
                    break;
                }
                points[usize::from(k)] += 4;
            }
        }
        let top = *points.iter().max().unwrap();
        let mut winner = 0;
        let mut best = 0;
        for (i, &n) in points.iter().enumerate() {
            let v = if n == top { n + pick(20) as u8 } else { n };
            if v > best {
                best = v;
                winner = i;
            }
        }
        if outcome(candidate, score, pronounced, winner, gender as u8).is_some() {
            new[gender][candidate] += 1;
        } else {
            old[gender][winner] += 1;
        }
    }
    // A broad regression fence for uniformly random answers, not a claim
    // about the preferences of players.
    for n in pairs {
        assert!((14000..=26500).contains(&n), "{pairs:?}");
    }
    for g in 0..2 {
        assert!(old[g].iter().all(|&n| n > 200));
        assert!(
            new[g].iter().all(|&n| (1200..=4100).contains(&n)),
            "{new:?}"
        );
    }
    println!("100000 simulations, pairs={pairs:?}, new={new:?}, retained={old:?}");
}
