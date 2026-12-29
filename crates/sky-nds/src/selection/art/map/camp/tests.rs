use super::*;
use crate::boot::Cartridge;
use std::{env, fs, io::Write, path::Path};

#[test]
fn terrain_masks_keep_their_own_neighbors_and_terrain_classes() {
    let dma: Vec<u8> = (0..784)
        .flat_map(|i| [((i & 255) ^ (i >> 8)) as u8; 3])
        .collect();
    let mut grid = [1; WIDTH * 19];
    let mid = 9 * WIDTH + 9;
    grid[mid + WIDTH] = 2;
    grid[mid - 1] = 0;
    patterns(97, &mut grid, &dma).unwrap();
    assert_eq!(grid[mid], (255 ^ 1 ^ 64) ^ 2);
    assert_eq!(grid[mid + WIDTH], 1);
    assert_eq!(grid[mid - 1], 0);
    assert_eq!(grid[0], 7 ^ 2);
    assert_eq!(grid[WIDTH * 3 + 2], 255 ^ 2);
    assert!(patterns(97, &mut [3; 361], &dma).is_none());
    assert!(patterns(97, &mut [1; 360], &dma).is_none());
    assert!(patterns(157, &mut [1; 399], &dma[..dma.len() - 1]).is_none());
}

#[test]
fn archive_boundaries_and_initial_palette_are_checked() {
    let mut pack = vec![0u8; 8328];
    let put = |b: &mut [u8], i: usize, n: u32| b[i..i + 4].copy_from_slice(&n.to_le_bytes());
    put(&mut pack, 4, 1036);
    put(&mut pack, 8, 8320);
    put(&mut pack, 12, 8);
    assert_eq!(member(&pack, 0), Some(&[0; 8][..]));
    assert!(member(&pack, 1036).is_none());
    assert!(member(&pack[..8327], 0).is_none());
    for bad in [0, 16, 8319, u32::MAX] {
        put(&mut pack, 8, bad);
        assert!(member(&pack, 0).is_none());
    }

    let mut anim = [0; 160];
    anim[..4].copy_from_slice(b"SIR0");
    put(&mut anim, 4, 24);
    put(&mut anim, 8, 152);
    put(&mut anim, 16, 0x4_0001);
    anim[20..24].copy_from_slice(&[255, 0, 0, 128]);
    for i in 0..32 {
        put(&mut anim, 24 + i * 4, 16);
    }
    let mut colors = [0; 256];
    palette(&[0; 768], &anim, &mut colors).unwrap();
    assert_eq!(colors[159], 0xff00_0000);
    assert_eq!(colors[160..192], [0xffff_0000; 32]);
    assert_eq!(colors[192], 0);
    for bad in [0, 15, 17, 24, u32::MAX] {
        put(&mut anim, 24, bad);
        assert!(palette(&[0; 768], &anim, &mut colors).is_none());
    }
}

// Independent lookup through the EU level, dungeon and floor descriptors.
// Only the cross-check needs these offsets. No guest instruction executes.
fn reference(cart: &Cartridge, map: u16) -> usize {
    let arm9 = &cart.bytes[cart.arm9.source.clone()];
    let level = 0xa5bd8 + 12 * usize::from(map);
    assert_eq!(half(arm9, level), Some(10));
    assert_eq!(half(arm9, level + 4), Some(usize::from(map)));
    let overlay = &cart.bytes[cart.overlays[11].source.clone()];
    let route = overlay[0x44cec..]
        .as_chunks::<8>()
        .0
        .iter()
        .take(75)
        .find(|r| r[..2] == map.to_le_bytes())
        .unwrap();
    let start = 0x9e924 + 4 * usize::from(route[2]);
    let [count, group, offset, total] = arm9[start..].first_chunk::<4>().unwrap().map(usize::from);
    let floor = usize::from(route[3]).min(count);
    assert!(floor > 0 && offset + count <= total);
    let mappa =
        crate::world::portrait::nitro::file(&cart.bytes, b"BALANCE", b"mappa_s.bin").unwrap();
    let header = word(mappa, 4).unwrap();
    let table = word(mappa, header).unwrap();
    let layout = word(mappa, header + 4).unwrap();
    let list = word(mappa, table + 4 * group).unwrap();
    let row = half(mappa, list + (offset + floor) * 18).unwrap();
    usize::from(mappa[layout + row * 32 + 2])
}

#[test]
#[ignore = "explicit verified EU image, optional fresh private output directory"]
fn private_camps() {
    let path = env::var_os("SKY_MENU_IMAGE").expect("explicit EU image");
    let sha = env::var("SKY_MENU_SHA").expect("independent SHA-256");
    let cart = Cartridge::open(Path::new(&path), &sha).unwrap();
    for (map, expected) in CAMPS {
        assert_eq!(reference(&cart, map), expected, "map {map}");
    }
    let machine = Machine::new(cart);
    let dst = env::var_os("SKY_CAMP_OUTPUT").map(|dir| {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let path = Path::new(&dir);
        assert!(
            path.parent()
                .unwrap()
                .canonicalize()
                .unwrap()
                .starts_with(project.join("target"))
        );
        fs::create_dir(path).unwrap();
        path.to_owned()
    });
    let mut times = Vec::new();
    let mut pixels = 0;
    let mut withheld = 0;
    let list = machine.menu_file(b"MAP_BG", b"bg_list.dat").unwrap();
    for (id, names) in list.as_chunks::<88>().0.iter().enumerate() {
        let map = id as u16;
        let scene = super::super::Scene {
            machine: &machine,
            names,
        };
        let layout = template(scene.file(1, b"bpc").unwrap());
        if layout && theme(map).is_none() {
            assert!(
                super::super::read(&machine, map).is_none(),
                "placeholder {id}"
            );
            withheld += 1;
            continue;
        }
        if !layout && !matches!(map, 4 | 11 | 25 | 156 | 164 | 211..=212 | 222..=223) {
            continue;
        }
        let start = std::time::Instant::now();
        let image = super::super::read(&machine, map).unwrap_or_else(|| panic!("map {id}"));
        if layout {
            times.push(start.elapsed().as_micros());
            pixels += image.pixels.len();
            assert_eq!(image.width, 456);
            assert!(image.pixels.iter().all(|v| v >> 24 == 255));
            let again = super::super::read(&machine, map).unwrap();
            assert!(image.pixels == again.pixels);
        }
        if let Some(dir) = &dst {
            let mut out = fs::File::create_new(dir.join(format!("{map}.bgra"))).unwrap();
            let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_le_bytes()).collect();
            out.write_all(&bytes).unwrap();
        }
    }
    assert_eq!(times.len(), CAMPS.len());
    assert_eq!(withheld, 42);
    assert_eq!(
        (machine.revision(), machine.frames(), machine.cycles()),
        (0, 0, 0)
    );
    times.sort_unstable();
    println!(
        "camps={} pixels={pixels} withheld={withheld} p50_us={} p95_us={}",
        times.len(),
        times[9],
        times[18]
    );
}
