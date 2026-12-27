//! Build variants with the same source, target triple and synthetic checks.
//! Each variant starts in its own empty output directory. Sources stay in place.
use super::*;

struct Variant<'a> {
    name: &'a str,
    settings: &'a [(&'a str, &'a str)],
    flags: Option<String>,
}

fn build(out: &Path, host: &str, v: Variant<'_>) -> Result<(PathBuf, u128, u128)> {
    let dir = out.join(v.name);
    let mut cmd = cargo(&[
        "build",
        "--locked",
        "--release",
        "--target",
        host,
        "--bin",
        "trace-probe",
        "--bin",
        "exec-probe",
    ]);
    cmd.arg("--target-dir").arg(&dir);
    for &(k, val) in v.settings {
        cmd.env(format!("CARGO_PROFILE_RELEASE_{k}"), val);
    }
    if let Some(flags) = v.flags {
        cmd.env("CARGO_ENCODED_RUSTFLAGS", flags);
    }
    let start = Instant::now();
    execute(&mut cmd)?;
    let cold = start.elapsed().as_millis();
    let start = Instant::now();
    execute(&mut cmd)?;
    Ok((
        dir.join(host).join("release"),
        cold,
        start.elapsed().as_millis(),
    ))
}

fn sample(out: &Path, name: &str, result: (PathBuf, u128, u128)) -> Result<String> {
    let (dir, cold, warm) = result;
    let size = |n: &str| -> Result<u64> { Ok(fs::metadata(binary(&dir, n).get_program())?.len()) };
    let mut points = Points::new();
    for pass in 0..RUNS {
        let t = capture(&mut binary(&dir, "trace-probe"))?;
        let e = capture(&mut binary(&dir, "exec-probe"))?;
        trace(&mut points, &t)?;
        blocks(&mut points, &e)?;
        fs::write(
            out.join(format!("{name}-{pass}.txt")),
            format!("{t}\n{e}\n"),
        )?;
    }
    let metric = |key: &str| stats(&points[key])[1];
    let row = format!(
        "{name},{cold},{warm},{},{},{},{},{},{},{},{}\n",
        size("trace-probe")?,
        size("exec-probe")?,
        metric("tick_ns.p50"),
        metric("block_ns.Interpreter.1.p50"),
        metric("block_ns.Rust.1.p50"),
        metric("block_ns.C.1.p50"),
        metric("block_ns.Rust.64.p50"),
        metric("block_ns.C.64.p50")
    );
    print!("{row}");
    Ok(row)
}

fn train(out: &Path, host: &str) -> Result<String> {
    let root = capture(Command::new("rustc").args(["--print", "sysroot"]))?;
    let tools = PathBuf::from(root)
        .join("lib/rustlib")
        .join(host)
        .join("bin");
    let mut tool = binary(&tools, "llvm-profdata");
    if !Path::new(tool.get_program()).is_file() {
        return Err("Use rustup component add llvm-tools-preview".into());
    }
    let raw = out.join("raw");
    fs::create_dir(&raw)?;
    let merged = out.join("training.profdata");
    let (dir, cold, warm) = build(
        out,
        host,
        Variant {
            name: "training",
            settings: &[],
            flags: Some(format!("-Cprofile-generate={}", raw.display())),
        },
    )?;
    println!("training compile_ms={cold} unchanged_ms={warm}");
    for name in ["trace-probe", "exec-probe"] {
        capture(
            binary(&dir, name).env("LLVM_PROFILE_FILE", raw.join(format!("{name}-%m.profraw"))),
        )?;
    }
    execute(tool.arg("merge").arg("-o").arg(&merged).arg(raw))?;
    Ok(format!(
        "-Cprofile-use={}\x1f-Cllvm-args=-pgo-warn-missing-function",
        merged.display()
    ))
}

pub fn profile(pgo: bool) -> Result {
    let out = fresh("profile")?;
    let compiler = capture(Command::new("rustc").arg("-vV"))?;
    let host = compiler
        .lines()
        .find_map(|s| s.strip_prefix("host: "))
        .ok_or("Missing Rust host")?;
    fs::write(out.join("compiler.txt"), &compiler)?;
    let mut csv = String::from(
        "build,cold_ms,unchanged_ms,trace_bytes,exec_bytes,tick_ns,interpreter_ns,rust_ns,c_ns,rust64_ns,c64_ns\n",
    );
    println!("Profiles: {}", out.display());
    let variants: &[(&str, &[(&str, &str)])] = &[
        ("release", &[]),
        ("single", &[("CODEGEN_UNITS", "1")]),
        ("thin", &[("CODEGEN_UNITS", "1"), ("LTO", "thin")]),
        ("full", &[("CODEGEN_UNITS", "1"), ("LTO", "fat")]),
        (
            "small",
            &[("DEBUG", "0"), ("STRIP", "symbols"), ("OPT_LEVEL", "s")],
        ),
        ("incremental", &[("INCREMENTAL", "true")]),
    ];
    for &(name, settings) in variants {
        let result = build(
            &out,
            host,
            Variant {
                name,
                settings,
                flags: None,
            },
        )?;
        csv.push_str(&sample(&out, name, result)?);
        fs::write(out.join("results.csv"), &csv)?;
    }
    if pgo {
        let flags = Some(train(&out, host)?);
        let result = build(
            &out,
            host,
            Variant {
                name: "pgo",
                settings: &[],
                flags,
            },
        )?;
        csv.push_str(&sample(&out, "pgo", result)?);
        fs::write(out.join("results.csv"), &csv)?;
    }
    println!("{}", out.join("results.csv").display());
    Ok(())
}
