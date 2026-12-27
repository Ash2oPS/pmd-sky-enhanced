//! Build synthetic single-unit Rust and C objects, then verify the exact
//! Windows objects. This optional host tool never runs an Android object.
#![forbid(unsafe_code)]

#[path = "scale/tools.rs"]
mod tools;
#[path = "scale/units.rs"]
mod units;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let (mut smoke, mut strict) = (false, false);
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--smoke" => smoke = true,
            "--require-all" => strict = true,
            "--help" => {
                println!(
                    "scale-probe [--smoke] [--require-all]\n\
                    Default: 8 warm-up blocks, then 32/256/1024, three passes.\n\
                    --smoke: 32 blocks once, no warm-up.\n\
                    --require-all: fail if the Rust Android target or NDK tools are missing.\n\
                    Requires Windows x64 MSVC. Set ANDROID_NDK_HOME for Clang and LLVM tools."
                );
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    let tools = tools::Tools::discover(strict)?;
    let parent = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("missing workspace root")?
        .join("target/worker-exec/scale-probe");
    fs::create_dir_all(&parent)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let label = format!("run-{stamp}-{}", std::process::id());
    let work = parent.join(&label);
    fs::create_dir(&work)?;
    println!("output=target/worker-exec/scale-probe/{label}");
    fs::write(work.join("tools.txt"), &tools.description)?;
    let mut csv = fs::File::create_new(work.join("report.csv"))?;
    let header =
        "pass,blocks,target,language,source_bytes,object_bytes,text_bytes,compile_us,verified_rows";
    writeln!(csv, "{header}")?;
    println!("{header}");
    let sizes = [32, 256, 1024];
    let groups: Vec<(usize, u32)> = if smoke {
        vec![(1, 32)]
    } else {
        let mut order = vec![(0, 8)];
        for pass in 0..3 {
            for i in 0..sizes.len() {
                order.push((pass + 1, sizes[(i + pass) % sizes.len()]));
            }
        }
        order
    };
    for (group, (pass, blocks)) in groups.into_iter().enumerate() {
        let dir = work.join(format!("pass-{pass}-blocks-{blocks}"));
        fs::create_dir(&dir)?;
        std::env::set_current_dir(&dir)?;
        let cases = units::corpus(blocks);
        fs::write("driver.rs", units::DRIVER)?;
        fs::write("blocks.rs", &cases.rust)?;
        fs::write("blocks.c", &cases.c)?;
        fs::write("vectors.bin", &cases.input)?;
        let jobs = tools.jobs.len();
        for n in 0..jobs {
            let job = tools.jobs[(n + group) % jobs];
            let row = tools.measure(job, blocks, &cases)?;
            let source = if job.rust {
                cases.rust.len()
            } else {
                cases.c.len()
            };
            let text = row.text.map_or(String::new(), |v| v.to_string());
            let verified = if job.android { 0 } else { cases.answers.len() };
            let line = format!(
                "{pass},{blocks},{},{},{source},{},{text},{},{verified}",
                job.target(),
                job.language(),
                row.bytes,
                row.micros
            );
            writeln!(csv, "{line}")?;
            println!("{line}");
        }
    }
    csv.sync_all()?;
    fs::write(
        work.join("COMPLETE"),
        if smoke { "smoke\n" } else { "series\n" },
    )?;
    Ok(())
}
