//! Scalar oracle from signed screen coordinates. No OAM, tile maps or shader input.
use super::{Config, HEIGHT, PAIR_PIXELS, SCREEN_PIXELS, WIDTH};

type Channels = [usize; 3];

fn rgb(index: usize, engine: usize, object: bool) -> Channels {
    let offsets = match (engine, object) {
        (0, false) => [2, 3, 0],
        (0, true) => [5, 20, 12],
        (1, false) => [11, 16, 3],
        (1, true) => [14, 33, 15],
        _ => unreachable!(),
    };
    [
        (index * 5 + offsets[0]) % 32,
        (index * 9 + offsets[1]) % 32,
        (index * 3 + offsets[2] + 4 * (index / 32)) % 32,
    ]
}

fn argb([r, g, b]: Channels) -> u32 {
    let expand = |c: usize| (8 * c + c / 4) as u32;
    0xff00_0000 | (expand(r) << 16) | (expand(g) << 8) | expand(b)
}

fn field(x: usize, y: usize, phase: usize, e: usize) -> Channels {
    let u = (x + 250 + 3 * phase + 17 * e) % 64;
    let v = (y + 251 + 5 * phase + 7 * e) % 64;
    rgb((3 * u + 5 * v + 17 * e) % 64, e, false)
}

fn object(x: i32, y: i32, e: usize, second: bool) -> Option<Channels> {
    if !(0..32).contains(&x) || !(0..32).contains(&y) {
        return None;
    }
    let u = if second { 31 - x } else { x } as usize;
    let v = if e == 1 { 31 - y } else { y } as usize;
    let index = (u + 3 * v + e * 5 + if second { 7 } else { 0 }) % 16;
    (index != 0).then(|| rgb(index + if second { 16 } else { 0 }, e, true))
}

pub(super) fn fill(config: Config, expected: &mut [u32]) -> Result<[usize; 4], String> {
    assert_eq!(expected.len(), PAIR_PIXELS);
    let p = config.phase() as usize;
    let (a, b) = if p == 15 {
        (16, 16)
    } else {
        let a = (p * 5 + 1) % 17;
        (a, 16 - a)
    };
    let mut total = [0; 4];
    for panel in 0..2 {
        let engine = if config.swap() { 1 - panel } else { panel };
        let dx = p % 8;
        let dy = (p * 3 + engine * 5) % 8;
        let mut edges = [0; 4];
        let first = panel * SCREEN_PIXELS;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let ground = field(x, y, p, engine);
                // Fold into a grid of 128 x 96 cells. The nearest anchor can be
                // outside the panel. Clipping is a consequence of this signed test.
                let local_x = ((x + 68 - dx) % 128) as i32 - 48;
                let local_y = ((y + 52 - dy) % 96) as i32 - 32;
                let first_object = object(local_x, local_y, engine, false).map(|color| {
                    std::array::from_fn(|i| ((a * color[i] + b * ground[i]) / 16).min(31))
                });
                let second_object = object(local_x - 5, local_y - 4, engine, true);
                if first_object.is_some()
                    && second_object.is_some()
                    && first_object != second_object
                {
                    edges[0] += usize::from(x == 0);
                    edges[1] += usize::from(x == WIDTH - 1);
                    edges[2] += usize::from(y == 0);
                    edges[3] += usize::from(y == HEIGHT - 1);
                }
                let winner = if config.inverted() {
                    second_object.or(first_object)
                } else {
                    first_object.or(second_object)
                };
                expected[first + y * WIDTH + x] = argb(winner.unwrap_or(ground));
            }
        }
        if edges.contains(&0) {
            return Err(format!(
                "missing priority witness config={} panel={panel} edges={edges:?}",
                config.0
            ));
        }
        for (sum, count) in total.iter_mut().zip(edges) {
            *sum += count;
        }
    }
    Ok(total)
}

pub(super) fn verify_rgba(
    config: Config,
    actual: &[u8],
    expected: &[u32],
    path: &str,
) -> Result<(), String> {
    if actual.len() != PAIR_PIXELS * 4 || expected.len() != PAIR_PIXELS {
        return Err(format!("{path}: wrong buffer size"));
    }
    for (i, (rgba, &reference)) in actual.as_chunks::<4>().0.iter().zip(expected).enumerate() {
        let [r, g, b, a] = *rgba;
        let color = u32::from_be_bytes([a, r, g, b]);
        if color != reference {
            return Err(format!(
                "{path} config={} panel={} x={} y={} actual={color:08x} expected={reference:08x}",
                config.0,
                i / SCREEN_PIXELS,
                i % WIDTH,
                i % SCREEN_PIXELS / WIDTH
            ));
        }
    }
    Ok(())
}
