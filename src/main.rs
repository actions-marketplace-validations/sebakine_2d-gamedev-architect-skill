//! Local project diagnostics and frame pacing checks.
mod analyze;
mod architecture;
mod install;
mod project;
mod report;
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    process::ExitCode,
};

fn samples(input: impl BufRead) -> Result<Vec<f64>, String> {
    let mut times = Vec::new();
    for (i, line) in input.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let text = line.trim_start_matches('\u{feff}').trim();
        if i == 0 && text == "frame_ms" {
            continue;
        }
        let ms = text
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x > 0.0)
            .ok_or_else(|| format!("Expected one positive duration in ms on line {}", i + 1))?;
        times.push(ms);
    }
    if times.is_empty() {
        return Err("No frames".into());
    }
    times.sort_by(f64::total_cmp);
    Ok(times)
}

fn percentile(sorted: &[f64], p: usize) -> f64 {
    sorted[(sorted.len() * p - 1) / 100]
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage="gda report FILE.json [MORE.json ...] [--json]\ngda next [ROOT] [/phase]\ngda hosts [--root DIR]\ngda install|update|uninstall --host NAME [--root DIR] [--dry-run]\ngda analyze [ROOT] [--index] [--json|--markdown]\ngda doctor [ROOT] [--json]\ngda validate [ROOT] [--json]\ngda routes\ngda frames FILE.csv TARGET_FPS";
    match args.first().and_then(|v| v.to_str()) {
        Some("--version") if args.len() == 1 => {
            println!("gda {}", env!("CARGO_PKG_VERSION"));
            return Ok(true);
        }
        Some("--help" | "-h") if args.len() == 1 => {
            println!("{usage}");
            return Ok(true);
        }
        Some("next") if args.len() <= 3 => {
            let root = args
                .get(1)
                .map(std::path::Path::new)
                .unwrap_or(std::path::Path::new("."));
            return project::next(root, args.get(2).and_then(|v| v.to_str()));
        }
        Some("routes") if args.len() == 1 => {
            for (route, path) in project::routes() {
                println!("{route}  {path}")
            }
            return Ok(true);
        }
        Some("hosts" | "install" | "update" | "uninstall") => return install::run(&args),
        Some("report") => return report::run(&args[1..]),
        Some("analyze") => return analyze::run(&args[1..]),
        Some("doctor" | "validate") => {
            let json = args.last().unwrap() == "--json";
            let params = &args[1..args.len() - usize::from(json)];
            if params.len() > 1
                || params
                    .first()
                    .is_some_and(|p| p.to_string_lossy().starts_with('-'))
            {
                return Err(usage.into());
            }
            let root = params
                .first()
                .map(std::path::Path::new)
                .unwrap_or(std::path::Path::new("."));

            return project::inspect(root, args[0] == "validate", json);
        }
        Some("frames") => {}
        _ => return Err(usage.into()),
    }
    if args.len() != 3 || args[0] != "frames" {
        return Err("Usage: gda frames FILE.csv TARGET_FPS".into());
    }
    let fps = args[2]
        .to_str()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|v| *v > 0)
        .ok_or("FPS must be a positive integer")?;
    let budget = 1000.0 / f64::from(fps);
    let file = File::open(&args[1]).map_err(|e| e.to_string())?;
    let frames = samples(BufReader::new(file))?;
    let p95 = percentile(&frames, 95);
    let missed = frames.iter().filter(|&&v| v > budget).count();
    println!(
        "frames={} budget_ms={:.4} p50_ms={:.4} p95_ms={:.4} p99_ms={:.4} over_budget={}",
        frames.len(),
        budget,
        percentile(&frames, 50),
        p95,
        percentile(&frames, 99),
        missed
    );
    if frames.len() < 100 {
        eprintln!("Short trace: collect at least 100 frames for a more representative tail.");
    }
    Ok(p95 <= budget)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_rank() {
        let mut times = vec![16.; 100];
        times[95..].fill(44.);
        assert_eq!(percentile(&times, 95), 16.);
        assert_eq!(percentile(&times, 99), 44.);
    }
    #[test]
    fn reads_header_and_sorts() {
        assert_eq!(
            samples(&b"frame_ms\r\n18\r\n14.5"[..]).unwrap(),
            vec![14.5, 18.]
        );
    }
    #[test]
    fn rejects_invalid_traces() {
        for value in ["", "frame_ms", "0", "-1", "NaN", "inf", "16,17", "17\n\n"] {
            assert!(samples(value.as_bytes()).is_err());
        }
    }
}
