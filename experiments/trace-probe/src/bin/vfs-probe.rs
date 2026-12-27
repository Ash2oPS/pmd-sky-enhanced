//! Synthetic, in-memory VFS measurements. No paths or payloads are read from disk.
use sky_core::vfs::{Asset, Kind, Layer, MountError, Profile};
use std::fmt::Write as _;
use std::hint::black_box;
use std::io::{self, Write as _};
use std::time::{Duration, Instant};

const COUNTS: [usize; 2] = [8_728, 65_536];
const WIDTHS: [usize; 2] = [16, 240];
const SAMPLES: usize = 7;
const PASSES: usize = 3;
const STRIDE: usize = 8_191;
const METRICS: [&str; 6] = [
    "mount_base",
    "remount_overlay",
    "resolve_all",
    "get_path",
    "get_resolved",
    "reject_budget",
];

fn inventory(n: usize, width: usize) -> (Vec<String>, Vec<u8>) {
    let prefix = if width == 240 {
        format!(
            "{}/{}/{}/",
            "a".repeat(100),
            "b".repeat(100),
            "c".repeat(21)
        )
    } else {
        String::new()
    };
    let names = (0..n)
        .map(|id| {
            let mut path = String::with_capacity(width);
            path.push_str(&prefix);
            write!(path, "SYN/item-{id:05}.x").unwrap();
            assert_eq!(path.len(), width);
            path
        })
        .collect();
    let data = (0..n)
        .map(|i| (i as u8).wrapping_mul(193) ^ (i >> 8) as u8)
        .collect();
    (names, data)
}

fn graphic<'a>(path: &'a str, payload: &'a [u8]) -> Asset<'a> {
    Asset {
        path,
        payload,
        kind: Kind::Graphics,
    }
}

fn descriptors<'a>(names: &'a [String], data: &'a [u8]) -> Vec<Asset<'a>> {
    assert_eq!(names.len(), data.len());
    names
        .iter()
        .zip(data)
        .map(|(name, byte)| graphic(name, std::slice::from_ref(byte)))
        .collect()
}

fn layer<'a>(id: &'a str, assets: &'a [Asset<'a>]) -> Layer<'a> {
    Layer {
        id,
        version: 1,
        requires: if id == "base" { &[] } else { &[("base", 1)] },
        assets,
    }
}

fn phase(name: &str) {
    println!("phase={name}");
    io::stdout().flush().unwrap();
    std::thread::sleep(Duration::from_secs(2));
}

fn timed<T>(action: impl FnOnce() -> T) -> (T, u128) {
    let start = Instant::now();
    let value = black_box(action());
    (value, start.elapsed().as_nanos())
}

fn scan(n: usize, read: impl Fn(usize) -> u8) -> u64 {
    // The stride visits each ID once per pass in either inventory.
    let mut index = 0;
    let mut sum = 0_u64;
    for _ in 0..n * PASSES {
        index = (index + STRIDE) % n;
        sum += u64::from(read(black_box(index)));
    }
    sum
}

fn sample(layers: &[Layer<'_>], memory: bool, verify: bool) -> ([u128; 6], [u8; 32]) {
    let assets = layers[0].assets;
    let n = assets.len();
    let change = &layers[1].assets[0];
    let (base, mount) = timed(|| Profile::mount(&layers[..1], n).unwrap());
    if memory {
        phase("base");
    }
    let (overlay, remount) = timed(|| Profile::mount(layers, n + 1).unwrap());
    if memory {
        phase("overlay");
    }
    let lookup = |i: usize| overlay.get(assets[i].path).unwrap().unwrap();
    let (resolved, build) = timed(|| (0..n).map(lookup).collect::<Vec<_>>());
    if memory {
        println!(
            "resolved_capacity_bytes={}",
            resolved.capacity() * size_of::<&[u8]>()
        );
        phase("resolved");
    }

    assert!(base.cache_key() != overlay.cache_key());
    assert_ne!(change.payload, assets[n / 2].payload);
    let mut expected = 0;
    for (i, asset) in assets.iter().enumerate() {
        let wanted = if i == n / 2 {
            change.payload
        } else {
            asset.payload
        };
        expected += u64::from(wanted[0]);
        if verify {
            assert!(std::ptr::eq(
                base.get(asset.path).unwrap().unwrap(),
                asset.payload
            ));
            assert!(std::ptr::eq(resolved[i], wanted));
        }
    }
    if memory {
        return ([0; METRICS.len()], overlay.cache_key());
    }
    let (paths, direct) = timed(|| scan(n, |i| lookup(i)[0]));
    let (ids, cached) = timed(|| scan(n, |i| resolved[i][0]));
    assert_eq!(paths, expected * PASSES as u64);
    assert_eq!(ids, paths);

    let key = overlay.cache_key();
    drop(overlay);
    let (failure, reject) = timed(|| Profile::mount(layers, n).unwrap_err());
    assert_eq!(failure, MountError::TooLarge);
    assert_eq!(base.get(change.path).unwrap(), Some(assets[n / 2].payload));
    ([mount, remount, build, direct, cached, reject], key)
}

fn scenario(n: usize, width: usize, memory: bool) {
    let (names, data) = inventory(n, width);
    let assets = descriptors(&names, &data);
    let changed = [data[n / 2] ^ 0x80];
    let replacement = [graphic(&names[n / 2], &changed)];
    let layers = [layer("base", &assets), layer("patch", &replacement)];

    // Index fields are a layout proxy, not a measurement of B-tree allocations.
    println!(
        "layout files={n} width={width} names_bytes={} names_capacity={} strings_capacity_bytes={} \
         data_capacity_bytes={} assets_capacity_bytes={} key_bytes_min={} index_fields_estimate={} \
         profile_inline_bytes={} resolved_bytes_min={}",
        names.iter().map(String::len).sum::<usize>(),
        names.iter().map(String::capacity).sum::<usize>(),
        names.capacity() * size_of::<String>(),
        data.capacity(),
        assets.capacity() * size_of::<Asset>(),
        n * width,
        n * (size_of::<String>() + size_of::<(&str, &[u8], Kind)>()),
        size_of::<Profile>(),
        n * size_of::<&[u8]>()
    );
    if memory {
        phase("input");
    }
    let (_, key) = sample(&layers, memory, true);
    if memory {
        return;
    }
    let mut samples = [[0; SAMPLES]; METRICS.len()];
    for j in 0..SAMPLES {
        let (times, repeat_key) = sample(&layers, false, false);
        assert!(repeat_key == key);
        for (row, value) in samples.iter_mut().zip(times) {
            row[j] = value;
        }
    }
    // Same path, layer IDs, versions and dependencies. Change only the payload.
    let original = &assets[n / 2..n / 2 + 1];
    let unchanged = [layer("base", &assets), layer("patch", original)];
    assert!(Profile::mount(&unchanged, n + 1).unwrap().cache_key() != key);
    println!("verified files={n} width={width} changed=1 stable_key=true invalidated=true");
    for (metric, mut row) in METRICS.iter().zip(samples) {
        row.sort_unstable();
        let reads = if metric.starts_with("get_") {
            n * PASSES
        } else {
            0
        };
        println!(
            "metric={metric} samples={SAMPLES} reads={reads} min_ns={} median_ns={} max_ns={}",
            row[0],
            row[SAMPLES / 2],
            row[SAMPLES - 1]
        );
    }
}

fn limits() {
    // All entries are well-formed and distinct. Only the count is out of bounds.
    let (names, data) = inventory(65_537, 16);
    let assets = descriptors(&names, &data);
    assert_eq!(
        Profile::mount(&[layer("base", &assets)], assets.len()).unwrap_err(),
        MountError::BadLayer,
    );
    let (long, _) = inventory(1, 240);
    for path in [format!("{}x", long[0]), "x".repeat(101)] {
        let entry = [graphic(&path, &[1])];
        assert_eq!(
            Profile::mount(&[layer("base", &entry)], 1).unwrap_err(),
            MountError::BadPath
        );
    }
    let mut ids = vec![String::from("base")];
    ids.extend((1..129).map(|i| format!("patch-{i}")));
    let layers: Vec<_> = ids.iter().map(|id| layer(id, &[])).collect();
    Profile::mount(&layers[..128], 0).unwrap();
    assert_eq!(
        Profile::mount(&layers, 0).unwrap_err(),
        MountError::BadLayer
    );
    println!("rejected files=65537 layers=129 path=241 segment=101 overlay_budget_short=1");
}

fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => {
            for n in COUNTS {
                for width in WIDTHS {
                    scenario(n, width, false);
                }
            }
            limits();
        }
        [mode, n, width] if mode == "--memory" => {
            let count = COUNTS.into_iter().find(|i| *n == i.to_string().as_str());
            let bytes = WIDTHS
                .into_iter()
                .find(|i| *width == i.to_string().as_str());
            if let (Some(n), Some(width)) = (count, bytes) {
                phase("empty");
                scenario(n, width, true);
                phase("released");
            } else {
                return usage();
            }
        }
        _ => return usage(),
    }
    std::process::ExitCode::SUCCESS
}

fn usage() -> std::process::ExitCode {
    eprintln!("usage: vfs-probe [--memory <8728|65536> <16|240>]");
    std::process::ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_boundaries_and_negative_cases() {
        limits();
        let data = vec![0; (16 << 20) + 1];
        let entry = [graphic("large", &data)];
        assert_eq!(
            Profile::mount(&[layer("base", &entry)], data.len()).unwrap_err(),
            MountError::TooLarge
        );
    }

    #[test]
    fn scans_visit_each_file_once_per_pass() {
        for n in COUNTS {
            let mut visits = vec![0; n];
            let mut i = 0;
            for _ in 0..n {
                i = (i + STRIDE) % n;
                visits[i] += 1;
            }
            assert!(visits.into_iter().all(|count| count == 1));
        }
    }

    #[test]
    fn full_size_profile_shares_payloads_and_survives_failed_rebuild() {
        let (names, bytes) = inventory(65_536, 240);
        let assets = descriptors(&names, &bytes);
        let patch = [graphic(&names[32_768], &[0])];
        let layers = [layer("base", &assets), layer("patch", &patch)];
        let (_, key) = sample(&layers, false, true);
        // Independent, synthetic reference vectors for sky-vfs-v1 in EXP-0014.
        assert_eq!(
            key,
            [
                0xf1, 0xed, 0x75, 0x15, 0x55, 0x86, 0x93, 0xd7, 0x12, 0xd1, 0xd4, 0x5f, 0x0d, 0x66,
                0x55, 0x92, 0x4b, 0xec, 0xfd, 0x32, 0x4b, 0x30, 0x04, 0x2b, 0x1e, 0xd7, 0xad, 0x0b,
                0x2a, 0xc7, 0x1b, 0xb1
            ]
        );
    }

    #[test]
    fn short_names_match_an_independent_profile_vector() {
        let (names, data) = inventory(8_728, 16);
        let assets = descriptors(&names, &data);
        let changed = [data[4_364] ^ 0x80];
        let patch = [graphic(&names[4_364], &changed)];
        let layers = [layer("base", &assets), layer("patch", &patch)];
        let key = Profile::mount(&layers, 8_729).unwrap().cache_key();
        assert_eq!(
            key,
            [
                0xc7, 0x50, 0x4c, 0x22, 0x46, 0xd7, 0xd5, 0xf6, 0x93, 0xf3, 0x11, 0xa7, 0x25, 0xab,
                0xcf, 0xd8, 0x67, 0x7f, 0x37, 0x10, 0xa2, 0xef, 0x44, 0x49, 0x0f, 0xeb, 0x07, 0x1c,
                0xea, 0x4b, 0x7d, 0xc3
            ]
        );
    }

    #[test]
    fn one_changed_byte_invalidates_a_stable_cache_key() {
        scenario(32, 16, false);
    }
}
