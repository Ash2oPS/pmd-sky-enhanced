//! The sleeping quarters have a single painting. Pin the outside ring of
//! every relief to the floor, so straw and floor never separate at a pan.
use super::{Map, Model, Paint, Point, Uv, band, ring, upright};

fn course(m: &mut Model, a: [(Uv, Point); 12], b: [(Uv, Point); 12]) {
    for i in 0..12 {
        let j = (i + 1) % 12;
        let q = [a[i], a[j], b[j], b[i]];
        m.quad(q.map(|v| v.1), Paint::Backing(q.map(|v| v.0)));
    }
}

fn bed(m: &mut Model, map: &Map<'_>, x: i32, y: i32, bank: u8) {
    if ![x - 8, x, x + 8]
        .iter()
        .all(|u| map.back(*u, y) >> 4 == bank)
    {
        return;
    }
    let center = [x as f32 + 0.5, y as f32 + 0.5];
    let section = |rx, ry, z: f32| {
        let points = ring::<12>([center[0], center[1], 0.], [rx, ry]);
        std::array::from_fn(|i| {
            let [u, v, _] = points[i];
            let h = z * (1. + 0.065 * ((i * 7 % 5) as f32 - 2.));
            ([u, v], upright([u, v], h))
        })
    };
    let floor = section(19.8, 14.4, 0.12);
    let edge = section(17.6, 10.6, 5.5);
    let crown = section(11.5, 7.8, 10.8);
    let nest = section(5., 3.8, 8.5);
    course(m, floor, edge);
    course(m, edge, crown);
    course(m, crown, nest);
    course(m, nest, [(center, upright(center, 7.5)); 12]);
    // A few angular strands break the circular ridge and use the exact
    // straw highlights of this room's day or night palette.
    for i in 0..12 {
        let j = (i + 1) % 12;
        let tip = |p: Point, q: Point| {
            [
                0.71 * p[0] + 0.29 * q[0],
                0.71 * p[1] + 0.29 * q[1],
                p[2] + 2.1,
            ]
        };
        m.tri(
            [edge[i].1, tip(crown[i].1, crown[j].1), nest[j].1],
            Paint::Ink(bank * 16 + if i % 3 == 0 { 14 } else { 10 }),
        );
    }
}

fn stump(m: &mut Model) {
    let edge = ring::<10>([259., 137., 13.], [10.5, 9.5]);
    let foot = ring([259., 137., 0.], [9., 8.]);
    let lip = ring([259., 137., 11.], [10.5, 9.5]);
    band(m, foot, lip, Paint::Ink(20));
    band(m, lip, edge, Paint::Detail(23));
    for i in 0..10 {
        let j = (i + 1) % 10;
        let [a, b] = [edge[i], edge[j]];
        let uv = |[x, y, _]: Point| [x + 1., y - 9.];
        let center = [260., 128.];
        m.tri(
            [a, b, [259., 137., 13.]],
            Paint::Backing([uv(a), uv(b), center, center]),
        );
    }
}

pub(super) fn build(m: &mut Model, map: &Map<'_>) {
    match map.id {
        211 | 212 => {
            for x in [155, 203] {
                bed(m, map, x, 183, 3);
            }
        }
        214 | 215 => {
            bed(m, map, 171, 159, 5);
            bed(m, map, 211, 143, 5);
            if map.back(260, 128) >> 4 == 1 {
                stump(m);
            }
        }
        216 | 217 => {
            for (x, y) in [(171, 199), (259, 199), (227, 231)] {
                bed(m, map, x, y, 12);
            }
        }
        _ => {}
    }
}
