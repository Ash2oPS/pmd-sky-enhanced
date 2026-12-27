//! Arithmetic raster and bus integration tests. No cartridge or graphics driver.
use super::super::Video;
use super::{Polygon, Texture, Vertex};

const LCD: u32 = 0x0680_0000;
const RED: u16 = 31;
const BLUE: u16 = 31 << 10;
const GREEN: u16 = 31 << 5;
const SOLID: u32 = 0x001f_00c0;

fn write(hw: &mut Video, addr: u32, v: u16) {
    hw.write8(true, addr, v as u8);
    hw.write8(true, addr + 1, (v >> 8) as u8);
}

fn reg(io: &mut [u8], offset: usize, w: u32) {
    io[offset..offset + 4].copy_from_slice(&w.to_le_bytes());
}

fn registers() -> [u8; 8192] {
    let mut io = [0; 8192];
    reg(&mut io, 0, 0x10108);
    reg(&mut io, 8, 1);
    reg(&mut io, 0x60, 0x301d);
    reg(&mut io, 0x304, 0x020f);
    reg(&mut io, 0x354, 0x7fff);
    io
}

fn scene(hw: &mut Video, io: &[u8], polygons: &[Polygon]) {
    hw.raster.latch(polygons);
    hw.render_line(0, io);
}

fn quad(x: i32, y: i32, size: i32, z: i32, color: u16) -> Polygon {
    let point = |u: i32, v: i32| Vertex {
        x: (x + u) * 16,
        y: (y + v) * 16,
        z,
        w: 4096,
        s: u * 16,
        t: v * 16,
        color,
    };
    Polygon {
        count: 4,
        vertices: [
            point(0, 0),
            point(size, 0),
            point(size, size),
            point(0, size),
        ],
        attr: SOLID,
        ..Default::default()
    }
}

#[test]
fn palette_units_packed_texels_and_alpha_formats() {
    let mut v = Video::new();
    v.set_bank(0, 0x80);
    v.set_bank(4, 0x80);
    write(&mut v, LCD, 0xe429);
    write(&mut v, LCD + 8, 0x98a1);
    write(&mut v, LCD + 0x80000 + 8 + 2, RED);
    write(&mut v, LCD + 0x80000 + 16 + 2 * 9, GREEN);
    write(&mut v, LCD + 0x80000 + 16 + 2 * 0x29, BLUE);
    write(&mut v, LCD + 0x80000 + 16 + 2, RED | BLUE);
    v.set_bank(0, 0x83);
    v.set_bank(4, 0x83);
    assert_eq!(v.read8(true, LCD), 0);
    let dot = |kind: u32, at: u32, x: i32| {
        Texture::new((kind << 26) | at | (1 << 29), 1, true).sample(&v.memory, x * 16, 0)
    };
    assert_eq!(dot(2, 0, 0), (RED, 31));
    assert_eq!(dot(2, 0, 3).1, 0);
    assert_eq!(dot(3, 0, 0), (GREEN, 31));
    assert_eq!(dot(4, 0, 0), (BLUE, 31));
    assert_eq!(dot(1, 1, 0), (RED | BLUE, 22));
    assert_eq!(dot(6, 1, 0), (RED | BLUE, 20));
    assert_eq!(dot(7, 0, 0), (0x6429, 31));
    assert_eq!(dot(7, 0, 1), (0, 0));
    assert_eq!(
        Texture::new(0, 0, false).sample(&v.memory, 0, 0),
        (0x7fff, 31)
    );
}

#[test]
fn packed_four_by_four_uses_matching_descriptor_half_and_interpolation() {
    let mut v = Video::new();
    for bank in [0, 1, 2, 4] {
        v.set_bank(bank, 0x80);
    }
    for base in [0, 0x40000] {
        write(&mut v, LCD + base, 0xe4);
    }
    write(&mut v, LCD + 0x20000, 0x4001);
    write(&mut v, LCD + 0x30000, 0xc001);
    write(&mut v, LCD + 0x80000 + 4, RED);
    write(&mut v, LCD + 0x80000 + 6, BLUE);
    for bank in 0..3 {
        v.set_bank(bank, 0x83 + 8 * bank as u8);
    }
    v.set_bank(4, 0x83);
    let sample = |bank: u32, x: i32| {
        Texture::new((5 << 26) | (bank << 14), 0, true).sample(&v.memory, x * 16, 0)
    };
    assert_eq!(sample(0, 0), (RED, 31));
    assert_eq!(sample(0, 1), (BLUE, 31));
    assert_eq!(sample(0, 2), (15 | (15 << 10), 31));
    assert_eq!(sample(0, 3), (0, 0));
    assert_eq!(sample(2, 2), (19 | (11 << 10), 31));
    assert_eq!(sample(2, 3), (11 | (19 << 10), 31));
}

#[test]
fn small_texture_palette_banks_repeat_mirror_and_clip() {
    let mut v = Video::new();
    for bank in [0, 5, 6] {
        v.set_bank(bank, 0x80);
    }
    write(&mut v, LCD + 0x90002, BLUE);
    write(&mut v, LCD + 0x94002, RED);
    write(&mut v, LCD + 0x90004, GREEN);
    write(&mut v, LCD, 1);
    write(&mut v, LCD + 6, 0x200);
    v.set_bank(0, 0x83);
    v.set_bank(5, 0x93);
    v.set_bank(6, 0x9b);
    let at =
        |base, flags: u32, x| Texture::new((4 << 26) | flags, base, true).sample(&v.memory, x, 0);
    assert_eq!(at(4096, 0, 0), (BLUE, 31));
    assert_eq!(at(5120, 0, 0), (RED, 31));
    assert_eq!(at(4096, 0, -1), (BLUE, 31));
    assert_eq!(at(4096, 0, 128), (GREEN, 31));
    assert_eq!(at(4096, 0x10000, -1), (GREEN, 31));
    assert_eq!(at(4096, 0x10000, 128), (BLUE, 31));
    assert_eq!(at(4096, 0x50000, -1), (BLUE, 31));
    assert_eq!(at(4096, 0x50000, 128), (GREEN, 31));
}

#[test]
fn clipped_rectangles_do_not_shift_the_source_or_own_the_right_edge() {
    let mut v = Video::new();
    let io = registers();
    v.set_bank(0, 0x80);
    for i in 0..64 {
        write(&mut v, LCD + 2 * i, 0x8000 | i as u16);
    }
    v.set_bank(0, 0x83);
    let mut q = quad(-3, -2, 8, 10, 0x7fff);
    q.tex = 7 << 26;
    scene(&mut v, &io, &[q]);
    for y in 0..8 {
        for x in 0..8 {
            let expected = if x < 5 && y < 6 {
                (0x8000 | ((y + 2) * 8 + x + 3) as u16, 31)
            } else {
                (0, 0)
            };
            assert_eq!(v.raster.pixel(x, y), expected);
        }
    }
    q.vertices.rotate_left(1);
    scene(&mut v, &io, &[q]);
    assert_eq!(v.raster.pixel(0, 0), (0x8013, 31));
}

#[test]
fn strict_depth_equal_tolerance_alpha_reference_and_translucent_ids() {
    let mut v = Video::new();
    let mut io = registers();
    let ground = quad(0, 0, 8, 8000, BLUE);
    let mut front = quad(0, 0, 8, 7000, RED);
    let mut overlay = quad(0, 0, 8, 6512, GREEN);
    overlay.attr |= 1 << 14;
    scene(&mut v, &io, &[front, ground, overlay]);
    assert_eq!(v.raster.pixel(1, 1), (0x8000 | GREEN, 31));
    for p in &mut overlay.vertices {
        p.z = 6487;
    }
    scene(&mut v, &io, &[front, ground, overlay]);
    assert_eq!(v.raster.pixel(1, 1), (0x8000 | RED, 31));
    front.attr = 0x010f_00c0;
    scene(&mut v, &io, &[front, front, ground]);
    assert_eq!(v.raster.pixel(0, 0), (0xbc0f, 31));
    let mut second = front;
    second.attr += 1 << 24;
    scene(&mut v, &io, &[ground, front, second]);
    assert_eq!(v.raster.pixel(0, 0), (0x9c17, 31));
    io[0x340] = 15;
    scene(&mut v, &io, &[ground, front]);
    assert_eq!(v.raster.pixel(0, 0), (0xfc00, 31));
    io[0x340] = 31;
    scene(&mut v, &io, &[ground, front]);
    assert_eq!(v.raster.pixel(0, 0), (0, 0));
}

#[test]
fn adjacent_triangles_share_no_pixels_and_leave_no_gap() {
    let mut v = Video::new();
    let io = registers();
    let mut a = quad(1, 1, 16, 50, RED);
    let mut b = quad(1, 1, 16, 50, BLUE);
    a.count = 3;
    b.count = 3;
    b.vertices.rotate_left(2);
    a.attr = 0x010f_00c0;
    b.attr = 0x020f_00c0;
    scene(&mut v, &io, &[a, b]);
    let mut count = [0; 2];
    for y in 1..17 {
        for x in 1..17 {
            match v.raster.pixel(x, y) {
                (0x801f, 15) => count[0] += 1,
                (0xfc00, 15) => count[1] += 1,
                other => panic!("Unexpected pixel {other:?} at {x},{y}"),
            }
        }
    }
    count.sort();
    assert_eq!(count, [120, 136]);
}

#[test]
fn rear_plane_depth_and_wrapped_offsets() {
    let mut v = Video::new();
    let mut io = registers();
    reg(&mut io, 0x350, 0x001f_001f);
    scene(&mut v, &io, &[]);
    assert_eq!(v.raster.pixel(255, 191), (0x801f, 31));
    v.set_bank(2, 0x80);
    v.set_bank(3, 0x80);
    write(&mut v, LCD + 0x40000, 0xfc00);
    write(&mut v, LCD + 0x60000, 0x7fff);
    v.set_bank(2, 0x93);
    v.set_bank(3, 0x9b);
    reg(&mut io, 0x60, 0x4000);
    reg(&mut io, 0x354, 0xffff_7fff);
    scene(&mut v, &io, &[]);
    assert_eq!(v.raster.pixel(1, 1), (0xfc00, 31));
    assert_eq!(v.raster.pixel(2, 1), (0, 0));
    scene(&mut v, &io, &[quad(0, 0, 8, 1, GREEN)]);
    assert_eq!(v.raster.pixel(1, 1), (0x83e0, 31));
    assert_eq!(v.raster.pixel(2, 1), (0, 0));
}

#[test]
fn bg0_scroll_window_blend_and_unscrolled_direct_capture() {
    let mut v = Video::new();
    let mut io = registers();
    v.set_bank(0, 0x80);
    write(&mut v, 0x0500_0000, BLUE);
    reg(&mut io, 0x64, 0x8100_0000);
    reg(&mut io, 0x50, 0x2000);
    reg(&mut io, 0x10, 511);
    reg(&mut io, 0, 0x12108);
    reg(&mut io, 0x40, 0x0004);
    reg(&mut io, 0x44, 0x0010);
    reg(&mut io, 0x48, 0x0021);
    let mut q = quad(0, 0, 8, 100, RED);
    q.attr = 0xf00c0;
    scene(&mut v, &io, &[q]);
    let (a, b) = v.screens();
    assert_eq!(a[1], 0xffff_ffff);
    assert_eq!(
        &b[..5],
        &[0xff0000ff, 0xff7b007b, 0xff7b007b, 0xff7b007b, 0xff0000ff]
    );
    assert_eq!(v.read8(true, LCD), 31);
    assert_eq!(v.read8(true, LCD + 1), 128);
}

fn packed(a: i32, b: i32) -> u32 {
    u32::from(a as u16) | (u32::from(b as u16) << 16)
}

fn send_square(v: &mut Video, fifo: bool) {
    // Identity transform. Cover the central half of the 256 x 192 screen.
    let vertices = [
        (-2048, 2048, 0, 0),
        (2048, 2048, 128, 0),
        (2048, -2048, 128, 128),
        (-2048, -2048, 0, 128),
    ];
    let texture = (4 << 26) | (1 << 29);
    if fifo {
        for word in [0x402b_2a29, SOLID, texture, 0, 1] {
            v.gx_write(0x400, word);
        }
        for (x, y, s, t) in vertices {
            for word in [0x2322, packed(s, t), packed(x, y), 0] {
                v.gx_write(0x404, word);
            }
        }
        v.gx_write(0x408, 0x5041);
        v.gx_write(0x408, 0);
    } else {
        for (addr, param) in [(0x4a4, SOLID), (0x4a8, texture), (0x4ac, 0), (0x500, 1)] {
            v.gx_write(addr, param);
        }
        for (x, y, s, t) in vertices {
            v.gx_write(0x488, packed(s, t));
            v.gx_write(0x48c, packed(x, y));
            v.gx_write(0x48c, 0);
        }
        v.gx_write(0x504, 0);
        v.gx_write(0x540, 0);
    }
}

fn texture_scene(v: &mut Video) {
    v.set_bank(0, 0x80);
    v.set_bank(4, 0x80);
    for p in 0..64 {
        v.write8(true, LCD + p, ((p + p / 8) % 4) as u8);
    }
    for (i, c) in [0x7fff, RED, GREEN, BLUE].into_iter().enumerate() {
        write(v, LCD + 0x80000 + 2 * i as u32, c);
    }
    v.set_bank(0, 0x83);
    v.set_bank(4, 0x83);
}

#[test]
fn command_ports_and_fifo_match_every_pixel_after_vblank() {
    let io = registers();
    for fifo in [false, true] {
        let mut v = Video::new();
        assert_eq!(v.gx_read(0x600) & 0x06000000, 0x06000000);
        send_square(&mut v, fifo);
        // Upload after SWAP_BUFFERS. The visible frame samples the new texture.
        v.gx_swap(&io);
        texture_scene(&mut v);
        for y in 0..192 {
            v.render_line(y, &io);
            for x in 0..256 {
                let index = if (64..192).contains(&x) && (48..144).contains(&y) {
                    ((x - 64) / 16 + (y - 48) / 12) % 4
                } else {
                    0
                };
                let expected = [0xff000000, 0xffff0000, 0xff00ff00, 0xff0000ff][index];
                assert_eq!(
                    v.screens().1[y * 256 + x],
                    expected,
                    "fifo={fifo} x={x} y={y}"
                );
            }
        }
        v.gx_swap(&io);
        v.render_line(0, &io);
        v.render_line(48, &io);
        assert_eq!(v.screens().1[48 * 256 + 80], 0xffff0000);
        v.gx_write(0x540, 0);
        v.gx_swap(&io);
        v.render_line(0, &io);
        v.render_line(48, &io);
        assert_eq!(v.screens().1[48 * 256 + 80], 0xff000000);
    }
}

#[test]
fn nonuniform_w_selects_the_perspective_correct_texel() {
    let mut v = Video::new();
    let io = registers();
    texture_scene(&mut v);
    let mut tri = quad(0, 0, 8, 50, 0x7fff);
    tri.vertices[2] = tri.vertices[3];
    tri.count = 3;
    tri.tex = 4 << 26;
    tri.vertices[1].w = 8192;
    scene(&mut v, &io, &[tri]);
    // At (3.5, 0.5), barycentric weights are 8/16, 7/16, 1/16.
    // Halving the second contribution yields UV=(2.24,0.64), not (3.5,0.5).
    assert_eq!(v.raster.pixel(3, 0), (0x8000 | GREEN, 31));
}

#[test]
fn tiled_quads_match_reference_and_time_optional_batches() {
    use std::{hint::black_box, time::Instant};
    let mut v = Video::new();
    let io = registers();
    texture_scene(&mut v);
    let list: Vec<_> = (0..192)
        .map(|p| {
            let mut q = quad(16 * (p % 16), 16 * (p / 16), 16, 100, 0x7fff);
            q.tex = (4 << 26) | (1 << 29) | (3 << 16);
            q
        })
        .collect();
    scene(&mut v, &io, &list);
    for y in 0..192 {
        for x in 0..256 {
            let expected = [0, RED | 0x8000, GREEN | 0x8000, BLUE | 0x8000][(x + y) % 4];
            assert_eq!(v.raster.pixel(x, y).0, expected, "x={x} y={y}");
        }
    }
    if std::env::var_os("SKY_GX_BENCH").is_none() {
        return;
    }
    for count in [0, 16, 192] {
        let mut times = [0u128; 120];
        for i in 0..132 {
            let start = Instant::now();
            v.raster.latch(black_box(&list[..count]));
            v.raster.render(black_box(&v.memory), black_box(&io));
            black_box(&v.raster.pixels);
            if i >= 12 {
                times[i - 12] = start.elapsed().as_micros();
            }
        }
        times.sort_unstable();
        println!(
            "quads={count} n=120 p50={} p95={} p99={} max={} unit=us",
            times[59], times[113], times[118], times[119]
        );
    }
}
