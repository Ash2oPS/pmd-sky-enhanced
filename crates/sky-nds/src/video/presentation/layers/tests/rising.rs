use super::*;
use crate::video::gx::{Polygon, Vertex};

fn tile(x: i32, y: i32, z: i32, alpha: u32) -> Polygon {
    let v = |dx, dy| Vertex {
        x: (x + dx) * 16,
        y: (y + dy) * 16,
        z,
        w: 4096,
        color: 0x7fff,
        ..Default::default()
    };
    Polygon {
        count: 4,
        vertices: [v(0, 0), v(8, 0), v(8, 8), v(0, 8)],
        attr: 0x2100_00c0 | (alpha << 16),
        tex: 0x2cc0_0000,
        palette: 6,
    }
}

fn scan_counter(proof: Polygon, shown: Polygon) -> (Rig, Layers) {
    let mut r = Rig::new();
    h(&mut r.io, 0x60, 8);
    h(&mut r.io, 0x354, 0x7fff);
    r.video.record = true;
    r.video.owners = Some(vec![0; AREA].into_boxed_slice());
    let mut commands = [
        proof,
        tile(8, 0, 3200, 31),
        tile(92, 0, 3200, 31),
        tile(156, 0, 3200, 31),
    ];
    r.video.raster.latch(&commands);
    let mut layers = Layers::new();
    layers.prepare_hud(&r.video, &r.io);
    commands[0] = shown;
    r.video.raster.latch(&commands);
    r.scan();
    // What the next VBlank submits must not qualify this scanout.
    r.video.raster.latch(&[]);
    layers.finish(&r.video);
    (r, layers)
}

#[test]
fn the_counter_can_cross_the_guard_and_fade_inside_the_hud() {
    for y in [0, 3, 7, 8, 9] {
        for alpha in [10, 16, 26, 31] {
            let p = tile(128, y, 401608, alpha);
            let (r, mut layers) = scan_counter(p, p);
            let owners = r.video.owners.as_deref().unwrap();
            assert!(layers.hud(), "counter at {y} alpha {alpha}");
            assert!(layers.hud_pixel(at(93, 1), 1));
            for row in 0..10 {
                for col in 126..138 {
                    let i = at(col, row);
                    let live = (128..136).contains(&col) && (y..y + 8).contains(&(row as i32));
                    assert_eq!(layers.floating(i), live);
                    assert!(!layers.hud_pixel(i, owners[i]));
                }
            }
            layers.clear();
            assert!(!layers.floating(at(129, y as usize)));
        }
    }
}

#[test]
fn a_similar_colour_or_a_different_actual_writer_is_not_a_damage_number() {
    let p = tile(128, 8, 401608, 31);
    for mode in 0..9 {
        let (mut before, mut shown) = (p, p);
        match mode {
            0 => before.palette += 1,
            1 => before.tex += 1,
            2 => before.attr ^= 1 << 24,
            3 => before.count = 3,
            4 => before.vertices[1].x -= 1,
            5 => before.vertices[2].w = 0,
            6 => shown = tile(128, 8, 401607, 31),
            7 => shown.attr -= 1 << 16,
            _ => {
                before = tile(128, 8, 401608, 21);
                shown = before;
                shown.attr ^= 1 << 24;
            }
        }
        let (_, layers) = scan_counter(before, shown);
        assert!(!layers.floating(at(128, 8)), "case {mode}");
        assert!(!layers.hud(), "case {mode}");
    }
}
