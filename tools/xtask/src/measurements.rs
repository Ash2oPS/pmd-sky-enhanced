//! Metrics from checked synthetic binaries only. No global baselines or device paths.
use super::{Result, capture, cargo, execute, target_dir};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const RUNS: usize = 5;
const GATE: f64 = 1.15;
type Points = BTreeMap<String, Vec<f64>>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    version: u8,
    revision: String,
    compiler: String,
    cpu: String,
    gpu: Option<String>,
    points: Points,
}

fn fresh(label: &str) -> Result<PathBuf> {
    let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = target_dir()?
        .join("evidence")
        .join(format!("{label}-{time}"));
    fs::create_dir_all(dir.parent().ok_or("missing parent")?)?;
    fs::create_dir(&dir)?;
    Ok(dir)
}

fn binary(dir: &Path, name: &str) -> Command {
    Command::new(dir.join(format!("{name}{}", env::consts::EXE_SUFFIX)))
}

fn field<'a>(line: &'a str, name: &str) -> Result<&'a str> {
    line.split_ascii_whitespace()
        .filter_map(|s| s.split_once('='))
        .find_map(|(k, v)| (k == name).then_some(v))
        .ok_or_else(|| format!("Expected {name} in '{line}'").into())
}

fn record(points: &mut Points, name: String, raw: &str) -> Result {
    let value: f64 = raw.parse()?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("Invalid sample {name}").into());
    }
    points.entry(name).or_default().push(value);
    Ok(())
}

fn trace(points: &mut Points, raw: &str) -> Result {
    let modes = raw
        .lines()
        .filter(|s| s.starts_with("mode="))
        .collect::<Vec<_>>();
    if modes.len() != 7
        || modes
            .iter()
            .any(|s| !s.contains("matched=60000 end_rng=7d9982df67f06823"))
    {
        return Err("Trace oracle changed or incomplete".into());
    }
    let timing = raw
        .lines()
        .find(|s| s.starts_with("synthetic_cpu_ns_per_tick batch=4096 n=4000 "))
        .ok_or("Missing timing")?;
    for q in ["p50", "p95", "p99", "p999"] {
        record(points, format!("tick_ns.{q}"), field(timing, q)?)?;
    }
    Ok(())
}

fn blocks(points: &mut Points, raw: &str) -> Result {
    if !raw
        .contains("self_check=pass images=4 instructions_per_block=8 differential_comparisons=8192")
        || !raw.contains("debug_assertions=false blocks_or_calls=131072 warmups=2 samples=24")
    {
        return Err("Execution protocol changed or self-test failed".into());
    }
    for engine in ["C", "Rust", "Interpreter"] {
        for batch in [1, 64] {
            let prefix = format!("unit=block engine={engine} batch={batch} ");
            let line = raw
                .lines()
                .find(|s| s.starts_with(&prefix))
                .ok_or("Missing block timing")?;
            record(
                points,
                format!("block_ns.{engine}.{batch}.p50"),
                field(line, "median_ns")?,
            )?;
            record(
                points,
                format!("block_ns.{engine}.{batch}.p95"),
                field(line, "p95_ns")?,
            )?;
        }
    }
    Ok(())
}

fn graphics(report: &mut Report, raw: &str) -> Result {
    let header = raw
        .lines()
        .find(|s| s.starts_with("adapter="))
        .ok_or("Missing GPU")?;
    let (adapter, _) = header
        .split_once(" device_ms=")
        .ok_or("GPU metadata changed")?;
    if report.gpu.as_deref().is_some_and(|s| s != adapter) {
        return Err("GPU changed during benchmark".into());
    }
    report.gpu = Some(adapter.to_owned());
    let mut draws = String::new();
    let mut rows = 0;
    for line in raw.lines() {
        if line.starts_with("targets=") {
            if !line.starts_with("targets=1920x1080+1240x1080 tiles_each=2048 ")
                || !line.ends_with("pixels=ok")
            {
                return Err("Expected equal pixels on both targets".into());
            }
            draws = field(line, "draws")?.to_owned();
            if !matches!(draws.as_str(), "2" | "128" | "4096") {
                return Err("Unexpected batch".into());
            }
        } else if line.starts_with("gpu_both_passes_us ") || line.starts_with("cpu_encode_us ") {
            let stage = line
                .split_ascii_whitespace()
                .next()
                .ok_or("Missing GPU stage")?;
            if draws.is_empty() || field(line, "n")? != "1200" {
                return Err("Invalid GPU case".into());
            }
            for q in ["p50", "p95", "p99", "p999"] {
                record(
                    &mut report.points,
                    format!("{stage}.{draws}.{q}"),
                    field(line, q)?,
                )?;
            }
            rows += 1;
        }
    }
    if rows != 6 {
        return Err("Incomplete GPU data. Timestamp queries are required for --gpu".into());
    }
    Ok(())
}

fn cpu_model() -> Result<String> {
    if cfg!(target_os = "windows") {
        return capture(Command::new("pwsh").args([
            "-NoProfile",
            "-Command",
            "(Get-CimInstance -ClassName Win32_Processor).Name",
        ]));
    }
    if cfg!(target_os = "linux") {
        let data = fs::read_to_string("/proc/cpuinfo")?;
        if let Some(model) = data.lines().find(|s| s.starts_with("model name")) {
            return Ok(model.into());
        }
    }
    Ok(env::consts::ARCH.to_owned())
}

fn check_report(r: &Report) -> Result {
    if r.version != 1
        || r.compiler.is_empty()
        || r.cpu.is_empty()
        || r.points.len() != if r.gpu.is_some() { 40 } else { 16 }
        || r.points
            .values()
            .any(|v| v.len() != RUNS || v.iter().any(|x| !x.is_finite() || *x <= 0.0))
    {
        return Err("Invalid or incomplete performance report".into());
    }
    Ok(())
}

pub fn benchmark(gpu: bool) -> Result {
    let output = fresh("bench")?;
    let mut build = cargo(&[
        "build",
        "--locked",
        "--release",
        "--bin",
        "trace-probe",
        "--bin",
        "exec-probe",
    ]);
    if gpu {
        build.args(["--bin", "gpu-probe"]);
    }
    execute(&mut build)?;
    let dir = target_dir()?.join("release");
    let mut report = Report {
        version: 1,
        revision: capture(Command::new("git").args(["rev-parse", "--short", "HEAD"]))
            .unwrap_or_else(|_| "unversioned".into()),
        compiler: capture(Command::new("rustc").arg("-vV"))?,
        cpu: cpu_model()?,
        gpu: None,
        points: Points::new(),
    };
    for pass in 0..RUNS {
        let scenario = capture(&mut binary(&dir, "trace-probe"))?;
        let execution = capture(&mut binary(&dir, "exec-probe"))?;
        trace(&mut report.points, &scenario)?;
        blocks(&mut report.points, &execution)?;
        let mut lines = format!("{scenario}\n{execution}\n");
        if gpu {
            let mut probe = binary(&dir, "gpu-probe");
            if pass % 2 == 1 {
                probe.arg("--reverse");
            }
            let raw = capture(&mut probe)?;
            graphics(&mut report, &raw)?;
            lines.push_str(&raw);
        }
        fs::write(output.join(format!("run-{}.txt", pass + 1)), lines)?;
    }
    check_report(&report)?;
    for (name, values) in &report.points {
        println!("{name}  min/median/max = {:?}", stats(values));
    }
    let path = output.join("report.json");
    fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    println!("{}", path.display());
    Ok(())
}

fn stats(points: &[f64]) -> [f64; 3] {
    let mut v = points.to_vec();
    v.sort_by(f64::total_cmp);
    [v[0], v[v.len() / 2], v[v.len() - 1]]
}

fn worse(old: &[f64], new: &[f64]) -> bool {
    let [_, reference, high] = stats(old);
    let [low, observed, _] = stats(new);
    observed > GATE * reference && low > high
}

fn evaluate(old: &Report, new: &Report) -> Result {
    check_report(old)?;
    check_report(new)?;
    if old.compiler != new.compiler
        || old.cpu != new.cpu
        || old.gpu != new.gpu
        || !old.points.keys().eq(new.points.keys())
    {
        return Err("Hardware, compiler, driver or scenarios differ. Do not compare.".into());
    }
    let mut alarms = 0;
    for (name, before) in &old.points {
        let after = &new.points[name];
        let ratio = stats(after)[1] / stats(before)[1];
        let gate = name.ends_with(".p50") && worse(before, after);
        let label = if gate {
            "REGRESSION"
        } else if ratio > GATE {
            "REVIEW"
        } else {
            "ok"
        };
        println!("{name} {:+.1}% {label}", 100.0 * (ratio - 1.0));
        alarms += usize::from(gate);
    }
    if alarms > 0 {
        return Err(format!(
            "{alarms} disjoint slower median series. Repeat under controlled conditions."
        )
        .into());
    }
    Ok(())
}

pub fn compare(old: &str, new: &str) -> Result {
    let parse = |path: &str| -> Result<Report> {
        if fs::metadata(path)?.len() > 1024 * 1024 {
            return Err("Unexpected report size".into());
        }
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    };
    evaluate(&parse(old)?, &parse(new)?)
}

mod profiles;
pub use profiles::profile;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_or_invalid_measurements() {
        let mut points = Points::new();
        assert!(
            trace(
                &mut points,
                "mode=single matched=60000 end_rng=7d9982df67f06823"
            )
            .is_err()
        );
        assert!(blocks(&mut points, "self_check=pass").is_err());
        for v in ["nan", "-5", "0", "inf"] {
            assert!(record(&mut points, "test".into(), v).is_err());
        }
        assert!(points.is_empty());
    }
    #[test]
    fn separates_noise_and_sustained_slowdown() {
        assert!(!worse(&[10.; 5], &[11.; 5]));
        assert!(!worse(&[10., 10., 10., 11., 14.], &[12.; 5]));
        assert!(worse(&[10.; 5], &[12.; 5]));
    }
    #[test]
    fn incompatible_or_degraded_results_fail_closed() {
        let make = |n| Report {
            version: 1,
            compiler: "rust".into(),
            revision: "local".into(),
            cpu: "test".into(),
            gpu: None,
            points: (0..16)
                .map(|k| (format!("{k}.p50"), vec![n; RUNS]))
                .collect(),
        };
        let baseline = make(5.);
        assert!(evaluate(&baseline, &make(5.)).is_ok());
        assert!(evaluate(&baseline, &make(6.)).is_err());
        let mut other = make(5.);
        other.cpu = "another".into();
        assert!(evaluate(&baseline, &other).is_err());
        other.cpu = "test".into();
        other.points.remove("0.p50");
        assert!(evaluate(&baseline, &other).is_err());
    }
}
