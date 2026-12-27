//! Windows cross-compilation and independent checks of the emitted objects.
use super::{Result, units};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

const WINDOWS: &str = "x86_64-pc-windows-msvc";
const ANDROID: &str = "aarch64-linux-android";

#[derive(Clone, Copy)]
pub struct Job {
    pub rust: bool,
    pub android: bool,
}

impl Job {
    pub fn language(self) -> &'static str {
        if self.rust { "rust" } else { "c" }
    }
    pub fn target(self) -> &'static str {
        if self.android { ANDROID } else { WINDOWS }
    }
}

pub struct Tools {
    rustc: PathBuf,
    clang: Option<PathBuf>,
    size: Option<PathBuf>,
    nm: Option<PathBuf>,
    pub jobs: Vec<Job>,
    pub description: String,
}

fn run(cmd: &mut Command) -> Result<Vec<u8>> {
    let output = cmd.output()?;
    if !output.status.success() {
        return Err(format!(
            "{} exited with {}: {}",
            cmd.get_program().to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(output.stdout)
}

fn report(cmd: &mut Command) -> Result<String> {
    Ok(String::from_utf8(run(cmd)?)?)
}

fn text_size(sections: &str, blocks: u32) -> Result<u64> {
    let mut total = 0u64;
    let mut bodies = 0;
    for line in sections.lines() {
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else { continue };
        if name == ".text" || name.starts_with(".text.") || name.starts_with(".text$") {
            let size = fields.next().ok_or("missing .text size")?.parse::<u64>()?;
            total = total.checked_add(size).ok_or("section size overflow")?;
            bodies += u32::from(size != 0);
        }
    }
    if bodies != blocks + 1 {
        return Err(format!(
            "expected {blocks} blocks plus dispatch, got {bodies} nonempty .text sections"
        )
        .into());
    }
    Ok(total)
}

fn check_exports(symbols: &str, blocks: u32) -> Result<()> {
    let mut expected = (0..blocks)
        .map(|i| format!("scale_block_{i}"))
        .collect::<BTreeSet<_>>();
    expected.insert("scale_run".to_owned());
    for line in symbols.lines() {
        let mut row = line.split_whitespace();
        let Some(name) = row.next() else { continue };
        if name.starts_with("scale_") && (row.next() != Some("T") || !expected.remove(name)) {
            return Err(format!("unexpected or non-code symbol {name}").into());
        }
    }
    if let Some(name) = expected.first() {
        return Err(format!("missing export {name}").into());
    }
    Ok(())
}

fn check_format(bytes: &[u8], android: bool) -> Result<()> {
    // Only inspect headers of objects just produced locally, never user input.
    let valid = if android {
        bytes.starts_with(b"\x7fELF\x02\x01") && bytes.get(16..20) == Some(&[1, 0, 0xb7, 0])
    } else {
        bytes.len() >= 20 && bytes.starts_with(&[0x64, 0x86])
    };
    if !valid {
        return Err("wrong machine or object format".into());
    }
    Ok(())
}

impl Tools {
    pub fn discover(strict: bool) -> Result<Self> {
        if !cfg!(all(
            target_os = "windows",
            target_arch = "x86_64",
            target_env = "msvc"
        )) {
            return Err("this experiment requires a Windows x64 MSVC host".into());
        }
        // Resolve the compiler once, so timing excludes the rustup proxy.
        let root = report(Command::new("rustc").args(["--print", "sysroot"]))?;
        let rustc = PathBuf::from(root.trim()).join("bin").join("rustc.exe");
        let version = report(Command::new(&rustc).arg("-vV"))?;
        if !version
            .lines()
            .any(|line| line.strip_prefix("host: ") == Some(WINDOWS))
        {
            return Err("this experiment requires a Windows x64 MSVC host".into());
        }
        let mut description = version;
        let target =
            report(Command::new(&rustc).args(["--print", "target-libdir", "--target", ANDROID]))?;
        let cross = fs::read_dir(target.trim()).is_ok_and(|items| {
            items.flatten().any(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                name.starts_with("libcore-") && name.ends_with(".rlib")
            })
        });
        let ndk = std::env::var_os("ANDROID_NDK_HOME").map(PathBuf::from);
        let tool = |name: &str| {
            ndk.as_ref()
                .filter(|root| root.is_absolute())
                .map(|root| {
                    root.join("toolchains/llvm/prebuilt/windows-x86_64/bin")
                        .join(name)
                })
                .filter(|file| file.is_file())
        };
        let clang = tool("clang.exe");
        let size = tool("llvm-size.exe");
        let nm = tool("llvm-nm.exe");
        for exe in [&clang, &size, &nm].into_iter().flatten() {
            let version = report(Command::new(exe).arg("--version"))?;
            writeln!(
                description,
                "{}: {}",
                exe.file_name().unwrap().to_string_lossy(),
                version
                    .lines()
                    .find(|line| line.contains("version"))
                    .unwrap_or("version unavailable")
            )?;
        }
        let full = cross && clang.is_some() && size.is_some() && nm.is_some();
        writeln!(
            description,
            "coverage={} cross_rust={cross} clang={} llvm-size={} llvm-nm={}",
            if full { "full" } else { "partial" },
            clang.is_some(),
            size.is_some(),
            nm.is_some()
        )?;
        print!("{description}");
        if !full && strict {
            return Err("missing Rust Android target or NDK tools in ANDROID_NDK_HOME".into());
        }
        let mut jobs = vec![Job {
            rust: true,
            android: false,
        }];
        if clang.is_some() {
            jobs.push(Job {
                rust: false,
                android: false,
            });
        }
        if cross {
            jobs.push(Job {
                rust: true,
                android: true,
            });
        }
        if clang.is_some() {
            jobs.push(Job {
                rust: false,
                android: true,
            });
        }
        Ok(Self {
            rustc,
            clang,
            size,
            nm,
            jobs,
            description,
        })
    }

    fn compiler(&self, job: Job, object: &str) -> Command {
        let mut cmd = if job.rust {
            let mut rust = Command::new(&self.rustc);
            rust.args([
                "--edition=2024",
                "--crate-type=lib",
                "--emit=obj",
                "--target",
                job.target(),
                "-Copt-level=3",
                "-Cpanic=abort",
                "-Ccodegen-units=1",
                "-Cdebuginfo=0",
                "-Clto=off",
                "-Cembed-bitcode=no",
                "blocks.rs",
            ]);
            rust
        } else {
            let mut c = Command::new(self.clang.as_ref().expect("C job requires clang"));
            c.args([
                "-target",
                if job.android {
                    "aarch64-linux-android26"
                } else {
                    WINDOWS
                },
                "-O3",
                "-std=c11",
                "-ffreestanding",
                "-ffunction-sections",
                "-fno-lto",
                "-g0",
                "-c",
                "blocks.c",
            ]);
            if job.android {
                c.arg("-fPIC");
            }
            c
        };
        cmd.args(["-o", object]);
        cmd
    }

    pub fn measure(&self, job: Job, blocks: u32, cases: &units::Corpus) -> Result<Row> {
        let stem = format!("{}-{}-{blocks}", job.language(), job.target());
        let object = format!("{stem}.o");
        let mut cmd = self.compiler(job, &object);
        let start = Instant::now();
        let compiled = cmd.output()?;
        let micros = start.elapsed().as_micros();
        if !compiled.status.success() || !compiled.stderr.is_empty() {
            return Err(format!(
                "{stem} {}: {}",
                compiled.status,
                String::from_utf8_lossy(&compiled.stderr)
            )
            .into());
        }
        let bytes = fs::read(&object)?;
        check_format(&bytes, job.android)?;
        let text = if let Some(size) = &self.size {
            let sections =
                report(Command::new(size).args(["--format=sysv", "--radix=10", &object]))?;
            Some(text_size(&sections, blocks)?)
        } else {
            None
        };
        if let Some(nm) = &self.nm {
            let names = report(Command::new(nm).args([
                "--format=posix",
                "--extern-only",
                "--defined-only",
                &object,
            ]))?;
            check_exports(&names, blocks)?;
            let unresolved = report(Command::new(nm).args([
                "--format=just-symbols",
                "--undefined-only",
                &object,
            ]))?;
            if !unresolved.trim().is_empty() {
                return Err(format!("unexpected dependencies: {unresolved}").into());
            }
        }
        if !job.android {
            let exe = format!("{stem}.exe");
            let work = std::env::current_dir()?;
            run(Command::new(&self.rustc)
                .args([
                    "--edition=2024",
                    "-Copt-level=1",
                    "-Cpanic=abort",
                    "-Cdebuginfo=0",
                    "-Clto=off",
                    "driver.rs",
                    "-o",
                    &exe,
                ])
                .arg(format!("-Clink-arg={object}")))?;
            let answers = run(Command::new(work.join(&exe)).stdin(File::open("vectors.bin")?))?;
            units::compare(&answers, &cases.answers).map_err(|why| format!("{stem} {why}"))?;
        }
        Ok(Row {
            micros,
            text,
            bytes: bytes.len(),
        })
    }
}

pub struct Row {
    pub micros: u128,
    pub text: Option<u64>,
    pub bytes: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_sum_excludes_metadata_and_relocations() {
        let report = ".text 3 0\n.text$a 9 0\n.text.fn 2 0\n.rela.text 60 0\n.textinfo 12 0\n";
        assert_eq!(text_size(report, 2).unwrap(), 14);
        assert!(text_size(report, 3).is_err());
        assert!(text_size(".data 4 0", 1).is_err());
    }
    #[test]
    fn all_blocks_must_survive_as_code() {
        let names = "scale_block_0 T 0 0\nscale_run T 0 0\n";
        assert!(check_exports(names, 1).is_ok());
        assert!(check_exports(names, 2).is_err());
        assert!(check_exports(&names.replace(" T ", " D "), 1).is_err());
    }
    #[test]
    fn object_target_is_checked_independently() {
        let mut arm = [0; 20];
        arm[..6].copy_from_slice(b"\x7fELF\x02\x01");
        arm[16..20].copy_from_slice(&[1, 0, 0xb7, 0]);
        assert!(check_format(&arm, true).is_ok());
        assert!(check_format(&arm, false).is_err());
        assert!(check_format(&arm[..12], true).is_err());
    }
}
