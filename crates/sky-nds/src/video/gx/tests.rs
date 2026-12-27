//! Synthetic MMIO vectors. No input file or renderer needed.

use super::{Gx, Polygon, Vertex};

const ONE: u32 = 4096;
const BOTH: u32 = 0x001f_00c0;

fn packed(a: i16, b: i16) -> u32 {
    u32::from(a as u16) | (u32::from(b as u16) << 16)
}

fn ten(x: i32, y: i32, z: i32) -> u32 {
    (x as u32 & 1023) | ((y as u32 & 1023) << 10) | ((z as u32 & 1023) << 20)
}

fn direct(gx: &mut Gx, op: u8, words: &[u32]) {
    let port = 0x400 + 4 * usize::from(op);
    if words.is_empty() {
        gx.write(port, 0);
    }
    for &word in words {
        gx.write(port, word);
    }
}

fn fifo(gx: &mut Gx, commands: [u8; 4], words: &[u32]) {
    gx.write(0x400, u32::from_le_bytes(commands));
    for (i, &word) in words.iter().enumerate() {
        gx.write(0x400 + 4 * ((i + 1) & 15), word);
    }
}

fn point(gx: &mut Gx, [x, y, z]: [i16; 3]) {
    gx.write(0x48c, packed(x, y));
    gx.write(0x48c, packed(z, 0));
}

fn take(gx: &mut Gx) -> &[Polygon] {
    gx.write(0x540, 0);
    gx.swap().unwrap()
}

fn triangle(gx: &mut Gx, attr: u32, coords: [[i16; 3]; 3]) {
    gx.write(0x4a4, attr);
    gx.write(0x500, 0);
    for v in coords {
        point(gx, v);
    }
    gx.write(0x504, 0);
}

#[test]
fn direct_and_fifo_quads_match_expected_screen_texture_and_color_units() {
    let mut a = Gx::default();
    let mut b = Gx::default();
    let texture = 0x0c00_0010;
    a.write(0x580, 0xbfff_0000);
    a.write(0x440, 2);
    a.write(0x454, 0);
    a.write(0x444, 0);
    direct(&mut a, 0x1b, &[ONE, ONE, ONE]);
    a.write(0x4a4, BOTH);
    a.write(0x4a8, texture);
    a.write(0x4ac, 0x14);
    a.write(0x500, 1);
    a.write(0x480, 0x7fff);
    fifo(&mut b, [0x60, 0x10, 0x15, 0x11], &[0xbfff_0000, 2]);
    fifo(
        &mut b,
        [0x1b, 0x29, 0x2a, 0x2b],
        &[ONE, ONE, ONE, BOTH, texture, 0x14],
    );
    fifo(&mut b, [0x40, 0x20, 0, 0], &[1, 0x7fff]);
    for (x, y, s, t) in [
        (-2048, 2048, 0, 0),
        (-2048, -2048, 0, 128),
        (2048, -2048, 128, 128),
        (2048, 2048, 128, 0),
    ] {
        a.write(0x488, packed(s, t));
        point(&mut a, [x, y, 0]);
        fifo(&mut b, [0x22, 0x23, 0, 0], &[packed(s, t), packed(x, y), 0]);
    }
    a.write(0x504, 0);
    a.write(0x448, 1);
    fifo(&mut b, [0x41, 0x12, 0, 0], &[1]);
    assert_eq!(a.read(0x604), 0x0004_0001);
    assert_eq!(a.read(0x600), 0x0600_0000);
    assert_eq!(a.swap(), None);
    a.write(0x540, 0);
    fifo(&mut b, [0x50, 0, 0, 0], &[0]);
    let list = a.swap().unwrap();
    assert_eq!(list, b.swap().unwrap());
    assert_eq!(list.len(), 1);
    let p = list[0];
    assert_eq!(
        (p.count, p.attr, p.tex, p.palette),
        (4, BOTH, texture, 0x14)
    );
    let expected = [
        (64, 48, 0, 0),
        (64, 144, 0, 128),
        (192, 144, 128, 128),
        (192, 48, 128, 0),
    ];
    for (v, (x, y, s, t)) in p.vertices.into_iter().zip(expected) {
        assert_eq!(
            v,
            Vertex {
                x: x * 16,
                y: y * 16,
                z: 0x800000,
                w: 4096,
                s,
                t,
                color: 0x7fff
            }
        );
    }
    assert!(a.swap().is_none());
    assert!(take(&mut a).is_empty());
}

#[test]
fn matrices_use_row_vectors_and_pair_position_and_direction_on_the_stack() {
    let mut gx = Gx::default();
    direct(&mut gx, 0x1b, &[2048, 1024, ONE]);
    gx.write(0x440, 2);
    direct(&mut gx, 0x1c, &[1024, (-2048_i32) as u32, 0]);
    direct(&mut gx, 0x1b, &[2 * ONE, 3 * ONE, ONE]);
    assert_eq!(gx.read(0x640), ONE);
    assert_eq!(gx.read(0x654), 3072);
    assert_eq!(gx.read(0x670), 512);
    assert_eq!(gx.read(0x674) as i32, -512);
    assert_eq!(gx.read(0x680), ONE);
    assert_eq!(gx.read(0x690), ONE);
    assert_eq!(gx.read(0x6a0), ONE);
    direct(&mut gx, 0x71, &[packed(1024, 2048), 0]);
    assert_eq!(gx.read(0x620), 1536);
    assert_eq!(gx.read(0x624), 1024);
    assert_eq!(gx.read(0x62c), ONE);
    gx.write(0x5c8, ten(256, -128, 511));
    assert_eq!(gx.read(0x630), packed(2048, -1024));
    assert_eq!(gx.read(0x634), 4088);
    gx.write(0x440, 1);
    gx.write(0x444, 0);
    gx.write(0x44c, 5);
    assert_eq!(gx.read(0x600) & 0x1f00, 0x100);
    gx.write(0x440, 2);
    direct(&mut gx, 0x1a, &[3 * ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    assert_eq!(gx.read(0x680), 3 * ONE);
    gx.write(0x440, 1);
    gx.write(0x448, 1);
    assert_eq!(gx.read(0x680), ONE);
    gx.write(0x454, 0);
    assert_eq!(gx.read(0x640), 2048);
    gx.write(0x450, 5);
    assert_eq!(gx.read(0x640), ONE);
}

#[test]
fn full_and_compact_matrices_and_their_inverse_stack_paths_agree() {
    let mut gx = Gx::default();
    let a = [ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, ONE, 0, 100, 200, 300, ONE];
    let b = [ONE, 0, 0, 0, ONE, 0, 0, 0, ONE, 100, 200, 300];
    fifo(&mut gx, [0x16, 0x11, 0, 0], &a);
    assert_eq!(gx.read(0x600) & 0x2000, 0x2000);
    direct(&mut gx, 0x19, &b);
    assert_eq!(gx.read(0x674), 400);
    gx.write(0x448, 0);
    assert_eq!(gx.read(0x674), 200);
    direct(&mut gx, 0x17, &b);
    for (i, value) in a.into_iter().enumerate() {
        assert_eq!(gx.read(0x640 + 4 * i), value);
    }
    direct(&mut gx, 0x18, &a);
    assert_eq!(gx.read(0x678), 600);
    gx.write(0x448, 0);
    assert_ne!(gx.read(0x600) & 0x8000, 0);
    gx.write(0x600, 0x8000);
    assert_eq!(gx.read(0x600), 0x0600_0000);
    gx.write(0x440, 1);
    gx.write(0x44c, 31);
    assert_ne!(gx.read(0x600) & 0x8000, 0);
    gx.write(0x600, 0x8000);
    gx.write(0x448, 63);
    assert_eq!(gx.read(0x600) & 0x1f00, 0x100);
    gx.write(0x448, 1);
    assert_eq!(gx.read(0x600) & 0x1f00, 0);
}

#[test]
fn clipping_culls_reversed_faces_and_rejects_the_far_plane_without_consent() {
    let mut gx = Gx::default();
    let inside = [[-2048, 2048, 0], [-2048, -2048, 0], [2048, -2048, 0]];
    let reversed = [inside[1], inside[0], inside[2]];
    triangle(&mut gx, 0x80, inside);
    triangle(&mut gx, 0x80, reversed);
    triangle(&mut gx, 0x40, inside);
    triangle(&mut gx, 0x40, reversed);
    assert_eq!(take(&mut gx).len(), 2);
    let far = [inside[0], inside[1], [2048, -2048, 8192]];
    triangle(&mut gx, BOTH, far);
    assert!(take(&mut gx).is_empty());
    triangle(&mut gx, BOTH | (1 << 12), far);
    let poly = take(&mut gx)[0];
    assert_eq!(poly.count, 4);
    assert_eq!(poly.vertices.iter().filter(|v| v.z == 0xffffff).count(), 2);
    let outside = [[5000, 0, 0], [6000, 1024, 0], [7000, -1024, 0]];
    triangle(&mut gx, BOTH, outside);
    assert!(take(&mut gx).is_empty());
}

#[test]
fn a_clipped_diamond_yields_a_bounded_fan_and_valid_interpolated_uv() {
    let mut gx = Gx::default();
    gx.write(0x4a4, BOTH);
    gx.write(0x500, 1);
    for (x, y) in [(-6144, 0), (0, -6144), (6144, 0), (0, 6144)] {
        gx.write(0x488, packed(x / 32, y / 32));
        point(&mut gx, [x, y, 0]);
    }
    let list = take(&mut gx);
    assert_eq!(list.len(), 6);
    for polygon in list {
        assert_eq!(polygon.count, 3);
        for p in &polygon.vertices[..3] {
            assert!((0..=4096).contains(&p.x));
            assert!((0..=3072).contains(&p.y));
            assert_eq!(p.s, (p.x - 2048) / 16);
            assert_eq!(p.t, (1536 - p.y) / 12);
            assert_eq!(p.color, 0x7fff);
        }
    }
}

#[test]
fn strips_keep_orientation_reuse_vertices_and_restart_on_begin() {
    let mut gx = Gx::default();
    gx.write(0x4a4, 0x80);
    gx.write(0x500, 2);
    for (x, y) in [
        (-32, 32),
        (-32, -32),
        (0, 32),
        (0, -32),
        (32, 32),
        (32, -32),
    ] {
        gx.write(0x490, ten(x, y, 0));
    }
    assert_eq!(gx.read(0x604), 0x0006_0004);
    let list = take(&mut gx);
    assert_eq!(list.len(), 4);
    assert!(list.iter().all(|p| p.count == 3));
    gx.write(0x500, 3);
    for (x, y) in [
        (-32, 32),
        (-32, -32),
        (0, 32),
        (0, -32),
        (32, 32),
        (32, -32),
    ] {
        gx.write(0x490, ten(x, y, 0));
    }
    assert_eq!(gx.read(0x604), 0x0006_0002);
    let list = take(&mut gx);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].vertices[3], list[1].vertices[0]);
    assert_eq!(list[0].vertices[2], list[1].vertices[1]);
    assert_eq!(list[1].vertices[2].x, 192 * 16);
}

#[test]
fn relative_vertices_and_pos_test_preserve_signed_coordinates() {
    let mut gx = Gx::default();
    gx.write(0x4a4, BOTH);
    gx.write(0x500, 1);
    direct(&mut gx, 0x71, &[packed(-1024, 1024), 1024]);
    gx.write(0x494, packed(-2048, 2048));
    gx.write(0x49c, packed(-2048, 0));
    gx.write(0x498, packed(2048, 0));
    gx.write(0x4a0, ten(-256, 511, -512));
    let p = take(&mut gx)[0];
    assert_eq!(p.vertices[0].z, 0xa00000);
    assert_eq!(p.vertices[1].x, 64 * 16);
    assert_eq!(p.vertices[1].y, 144 * 16);
    assert_eq!(p.vertices[2].x, 192 * 16);
    assert_eq!(p.vertices[2].y, 144 * 16);
    assert_eq!(p.vertices[3].x, 184 * 16);
    assert_eq!(p.vertices[3].z, 0x700000);
}

#[test]
fn viewport_and_texture_transform_modes_respect_latching_and_unit_conversion() {
    let mut gx = Gx::default();
    gx.write(0x580, u32::from_le_bytes([10, 20, 109, 119]));
    gx.write(0x440, 3);
    direct(&mut gx, 0x1b, &[2 * ONE, 3 * ONE, ONE]);
    gx.write(0x4a4, BOTH);
    gx.write(0x500, 1);
    gx.write(0x4a4, 0);
    gx.write(0x4ac, u32::MAX);
    gx.write(0x488, packed(-16, 32));
    point(&mut gx, [-4096, 4096, 0]);
    gx.write(0x4a8, 1 << 30);
    gx.write(0x488, packed(-16, 32));
    point(&mut gx, [-4096, -4096, 0]);
    gx.write(0x4a8, 2 << 30);
    gx.write(0x484, ten(256, -256, 0));
    point(&mut gx, [4096, -4096, 0]);
    gx.write(0x4a8, 3 << 30);
    point(&mut gx, [4096, 4096, 0]);
    let p = take(&mut gx)[0];
    assert_eq!(p.attr, BOTH);
    assert_eq!(p.palette, 0x1fff);
    assert_eq!(
        p.vertices.map(|v| (v.s, v.t)),
        [(-16, 32), (-32, 96), (0, 8), (16, 80)]
    );
    assert_eq!(
        p.vertices.map(|v| (v.x, v.y)),
        [(160, 1152), (160, 2752), (1760, 2752), (1760, 1152)]
    );
}

#[test]
fn perspective_keeps_w_and_clips_without_dividing_by_zero() {
    let mut gx = Gx::default();
    // W = Z, clip Z = 0. A farther vertex has a smaller projected displacement.
    direct(
        &mut gx,
        0x16,
        &[ONE, 0, 0, 0, 0, ONE, 0, 0, 0, 0, 0, ONE, 0, 0, 0, 0],
    );
    triangle(
        &mut gx,
        BOTH,
        [[1024, 0, 2048], [1024, 0, 4096], [0, 1024, 4096]],
    );
    let p = take(&mut gx)[0];
    assert_eq!((p.vertices[0].x, p.vertices[0].w), (192 * 16, 2048));
    assert_eq!((p.vertices[1].x, p.vertices[1].w), (160 * 16, 4096));
    triangle(&mut gx, BOTH, [[0, 0, 0], [1, 2, 0], [0, 0, -2]]);
    assert!(take(&mut gx).is_empty());
    triangle(
        &mut gx,
        BOTH | (1 << 12),
        [[-100, 0, -32], [2048, -1024, 4096], [2048, 1024, 4096]],
    );
    let list = take(&mut gx);
    assert!(!list.is_empty());
    assert!(
        list.iter()
            .all(|p| p.vertices[..p.count].iter().all(|v| v.w > 0))
    );
}

#[test]
fn interrupted_parameters_and_unknown_commands_do_not_desynchronize_valid_geometry() {
    let mut gx = Gx::default();
    gx.write(0x458, 12);
    gx.write(0x458, 7);
    assert_eq!(gx.read(0x640), ONE);
    gx.write(0x440, 1);
    gx.write(0x458, 99);
    gx.write(0x491, u32::MAX);
    assert_eq!(gx.read(0x640), ONE);
    fifo(&mut gx, [0x34, 0xff, 0x15, 0], &[0x5450_2323; 32]);
    assert_eq!(gx.read(0x640), ONE);
    assert!(!gx.scene.pending);
    gx.write(0x4a4, BOTH);
    gx.write(0x500, 0);
    gx.write(0x48c, 1);
    gx.write(0x480, 12);
    point(&mut gx, [0, 0, 0]);
    point(&mut gx, [256, 0, 0]);
    assert!(take(&mut gx).is_empty());
    let inside = [[0, 0, 0], [256, 0, 0], [0, 256, 0]];
    triangle(&mut gx, BOTH, inside);
    assert_eq!(take(&mut gx)[0].vertices[0].color, 12);
    assert_eq!(gx.read(0x641), 0);
    assert_eq!(gx.read(usize::MAX), 0);
}

#[test]
fn list_capacity_and_bank_reuse_survive_excess_commands() {
    let mut gx = Gx::default();
    let inside = [[0, 0, 0], [256, 0, 0], [0, 256, 0]];
    let a = gx.scene.current.polys.as_ptr();
    let b = gx.scene.ready.as_ptr();
    for bank in [a, b, a] {
        for _ in 0..2050 {
            triangle(&mut gx, BOTH, inside);
        }
        assert_eq!(gx.read(0x604), (6144 << 16) | 2048);
        let list = take(&mut gx);
        assert_eq!(list.len(), 2048);
        assert_eq!(list.as_ptr(), bank);
        assert_eq!(gx.read(0x604), 0);
    }
    gx.write(0x500, 1);
    for _ in 0..1540 {
        for coord in [[0, 0, 0], [512, 0, 0], [512, 512, 0], [0, 512, 0]] {
            point(&mut gx, coord);
        }
    }
    assert_eq!(take(&mut gx).len(), 1536);
}

#[test]
fn box_test_rejects_an_entirely_outside_volume_and_reports_visible_points() {
    let mut gx = Gx::default();
    direct(
        &mut gx,
        0x70,
        &[packed(5000, 0), packed(0, 1000), packed(256, 256)],
    );
    assert_eq!(gx.read(0x600), 0x0600_0000);
    direct(
        &mut gx,
        0x70,
        &[packed(4000, 0), packed(0, 1000), packed(256, 256)],
    );
    assert_eq!(gx.read(0x600), 0x0600_0002);
    direct(
        &mut gx,
        0x70,
        &[packed(-500, 0), packed(0, 1000), packed(256, 256)],
    );
    assert_eq!(gx.read(0x600), 0x0600_0002);
}

fn grid(use_fifo: bool) -> Vec<(usize, u32)> {
    let mut stream = Vec::new();
    for (op, value) in [
        (0x60, 0xbfff_0000),
        (0x29, BOTH),
        (0x2a, 0x0c00_0010),
        (0x2b, 0x19),
        (0x40, 1),
        (0x20, 0x7fff),
    ] {
        if use_fifo {
            stream.push((0x400, op));
            stream.push((0x404, value));
        } else {
            stream.push((0x400 + 4 * op as usize, value));
        }
    }
    for y in 0..16 {
        for x in 0..16 {
            let left = x * 512 - 4096;
            let top = 4096 - y * 512;
            for (i, (u, v)) in [(0, 0), (0, 1), (1, 1), (1, 0)].into_iter().enumerate() {
                let coord = packed(left + 512 * u, top - 512 * v);
                let tex = packed(u * 128, v * 128);
                if use_fifo {
                    if i % 2 == 0 {
                        stream.push((0x400, 0x2322_2322));
                    }
                    stream.extend([(0x404, tex), (0x408, coord), (0x40c, 0)]);
                } else {
                    stream.extend([(0x488, tex), (0x48c, coord), (0x48c, 0)]);
                }
            }
        }
    }
    if use_fifo {
        stream.extend([(0x400, 0x5041), (0x404, 0)]);
    } else {
        stream.extend([(0x504, 0), (0x540, 0)]);
    }
    stream
}

#[test]
fn grid_of_256_quads_is_identical_for_direct_and_packed_commands() {
    let mut reference = Vec::new();
    let mut gx = Gx::default();
    for use_fifo in [false, true] {
        let stream = grid(use_fifo);
        for &(port, data) in &stream {
            gx.write(port, data);
        }
        let list = gx.swap().unwrap();
        assert_eq!(list.len(), 256);
        for (i, p) in list.iter().enumerate() {
            let x = (i as i32 % 16) * 256;
            let y = (i as i32 / 16) * 192;
            assert_eq!(p.count, 4);
            assert_eq!((p.vertices[0].x, p.vertices[0].y), (x, y));
            assert_eq!((p.vertices[2].x, p.vertices[2].y), (x + 256, y + 192));
        }
        if use_fifo {
            assert_eq!(list, reference);
        } else {
            reference.extend_from_slice(list);
        }

        // Diagnostic timings only. Excludes stream construction and rasterization.
        const REPEATS: u128 = 60;
        let begin = std::time::Instant::now();
        for _ in 0..REPEATS {
            for &(port, data) in std::hint::black_box(&stream) {
                gx.write(port, data);
            }
            std::hint::black_box(gx.swap().unwrap());
        }
        let elapsed = begin.elapsed();
        assert_eq!(gx.scene.ready, reference);
        let capacity = gx.scene.current.polys.capacity() + gx.scene.ready.capacity();
        println!(
            "fifo={use_fifo} words={} frames={REPEATS} ns_per_frame={} state_bytes={} lists_bytes={}",
            stream.len(),
            elapsed.as_nanos() / REPEATS,
            std::mem::size_of::<Gx>(),
            capacity * std::mem::size_of::<Polygon>(),
        );
    }
}
