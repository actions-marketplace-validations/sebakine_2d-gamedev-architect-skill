//! Local project diagnostics, architecture checks, state management, MCP server, and frame pacing.
mod analyze;
mod architecture;
mod install;
mod mcp;
mod project;
mod report;
mod slop;
mod state;

use serde_json::json;
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    process::ExitCode,
};

fn samples(input: impl BufRead, column: Option<&str>) -> Result<Vec<f64>, String> {
    let mut times = Vec::new();
    let mut col_idx: Option<usize> = None;
    for (i, line) in input.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let text = line.trim_start_matches('\u{feff}').trim();
        if i == 0 {
            let parts: Vec<&str> = text.split(',').map(str::trim).collect();
            if parts.len() == 1 && parts[0] == "frame_ms" {
                col_idx = Some(0);
                continue;
            }
            if parts.len() > 1 && parts.iter().any(|p| p.parse::<f64>().is_err()) {
                let target = column.unwrap_or("frame_ms");
                col_idx = Some(
                    parts
                        .iter()
                        .position(|p| *p == target)
                        .ok_or_else(|| format!("Column '{target}' not found in CSV header"))?,
                );
                continue;
            }
            if column.is_some() {
                return Err("CSV header required when using --column".into());
            }
        }
        let cell = if let Some(idx) = col_idx {
            let parts: Vec<&str> = text.split(',').map(str::trim).collect();
            *parts
                .get(idx)
                .ok_or_else(|| format!("Missing column {} on line {}", idx + 1, i + 1))?
        } else {
            text
        };
        let ms = cell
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

fn completions(shell: &str) -> Result<bool, String> {
    match shell {
        "bash" => println!(
            "_gda() {{\n  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n  if [[ $COMP_CWORD -eq 1 ]]; then\n    COMPREPLY=( $(compgen -W \"doctor validate next analyze slop graph watch report state frames routes hosts install update uninstall mcp completions --version --help\" -- \"$cur\") )\n  fi\n}}\ncomplete -F _gda gda"
        ),
        "zsh" => println!(
            "#compdef gda\n_gda() {{\n  local -a cmds\n  cmds=(doctor validate next analyze slop graph watch report state frames routes hosts install update uninstall mcp completions)\n  _describe 'command' cmds\n}}\ncompdef _gda gda"
        ),
        "powershell" => println!(
            "Register-ArgumentCompleter -Native -CommandName gda -ScriptBlock {{\n  param($wordToComplete, $commandAst, $cursorPosition)\n  @('doctor','validate','next','analyze','slop','graph','watch','report','state','frames','routes','hosts','install','update','uninstall','mcp','completions') | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) }}\n}}"
        ),
        _ => return Err("Usage: gda completions <bash|zsh|powershell>".into()),
    }
    Ok(true)
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = "gda report FILE.json [MORE.json ...] [--json|--sarif]\ngda next [ROOT] [/phase]\ngda state init|get|set ...\ngda hosts [--root DIR]\ngda install|update|uninstall --host NAME [--root DIR] [--dry-run]\ngda analyze [ROOT] [--index] [--json|--markdown] [--strict]\ngda slop [ROOT] [--json] [--strict]\ngda graph [ROOT] [--mermaid|--dot|--json]\ngda watch [ROOT] [--interval MS] [--once]\ngda doctor [ROOT] [--json]\ngda validate [ROOT] [--json]\ngda routes\ngda frames FILE.csv TARGET_FPS [--json] [--column NAME]\ngda mcp [config --host NAME]\ngda completions <bash|zsh|powershell>";
    match args.first().and_then(|v| v.to_str()) {
        Some("--version") if args.len() == 1 => {
            println!("gda {}", env!("CARGO_PKG_VERSION"));
            return Ok(true);
        }
        Some("--help" | "-h") if args.len() == 1 => {
            println!("{usage}");
            return Ok(true);
        }
        Some("next") => {
            if args
                .get(1)
                .and_then(|v| v.to_str())
                .is_some_and(|s| matches!(s, "-h" | "--help"))
            {
                println!("Usage: gda next [ROOT] [/phase]");
                return Ok(true);
            }
            if args.len() > 3 {
                return Err("Usage: gda next [ROOT] [/phase]".into());
            }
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
        Some("slop") => return slop::run(&args[1..]),
        Some("graph") => return analyze::run_graph(&args[1..]),
        Some("watch") => return analyze::run_watch(&args[1..]),
        Some("state") => return state::run(&args[1..]),
        Some("mcp") => return mcp::run(&args[1..]),
        Some("completions") => {
            let shell = args
                .get(1)
                .and_then(|v| v.to_str())
                .ok_or("Usage: gda completions <bash|zsh|powershell>")?;
            return completions(shell);
        }
        Some("doctor" | "validate") => {
            let mut machine = false;
            let mut root = None;
            for arg in &args[1..] {
                match arg.to_str() {
                    Some("-h" | "--help") => {
                        println!("Usage: gda {} [ROOT] [--json]", args[0].to_string_lossy());
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some(s) if s.starts_with('-') => return Err(usage.into()),
                    _ if root.is_none() => root = Some(std::path::Path::new(arg)),
                    _ => return Err(usage.into()),
                }
            }
            let root = root.unwrap_or(std::path::Path::new("."));
            return project::inspect(root, args[0] == "validate", machine);
        }
        Some("frames") => {}
        _ => return Err(usage.into()),
    }

    let mut machine = false;
    let mut column: Option<String> = None;
    let mut positional = Vec::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].to_str() {
            Some("-h" | "--help") => {
                println!("Usage: gda frames FILE.csv TARGET_FPS [--json] [--column NAME]");
                return Ok(true);
            }
            Some("--json") => machine = true,
            Some("--column") => {
                i += 1;
                let name = args
                    .get(i)
                    .and_then(|v| v.to_str())
                    .ok_or("Missing --column value")?;
                column = Some(name.to_owned());
            }
            Some(s) if s.starts_with('-') => {
                return Err("Usage: gda frames FILE.csv TARGET_FPS [--json] [--column NAME]".into())
            }
            _ => positional.push(&args[i]),
        }
        i += 1;
    }
    if positional.len() != 2 {
        return Err("Usage: gda frames FILE.csv TARGET_FPS [--json] [--column NAME]".into());
    }
    let fps = positional[1]
        .to_str()
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|v| *v > 0)
        .ok_or("FPS must be a positive integer")?;
    let budget = 1000.0 / f64::from(fps);
    let file = File::open(positional[0]).map_err(|e| e.to_string())?;
    let frames = samples(BufReader::new(file), column.as_deref())?;
    let p50 = percentile(&frames, 50);
    let p95 = percentile(&frames, 95);
    let p99 = percentile(&frames, 99);
    let missed = frames.iter().filter(|&&v| v > budget).count();
    let ok = p95 <= budget;
    if machine {
        println!(
            "{}",
            json!({
                "ok": ok,
                "frames": frames.len(),
                "target_fps": fps,
                "budget_ms": budget,
                "p50_ms": p50,
                "p95_ms": p95,
                "p99_ms": p99,
                "over_budget": missed,
                "column": column.as_deref().unwrap_or("frame_ms")
            })
        );
    } else {
        println!(
            "frames={} budget_ms={:.4} p50_ms={:.4} p95_ms={:.4} p99_ms={:.4} over_budget={}",
            frames.len(),
            budget,
            p50,
            p95,
            p99,
            missed
        );
        if frames.len() < 100 {
            eprintln!("Short trace: collect at least 100 frames for a more representative tail.");
        }
    }
    Ok(ok)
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
            samples(&b"frame_ms\r\n18\r\n14.5"[..], None).unwrap(),
            vec![14.5, 18.]
        );
    }
    #[test]
    fn reads_multi_column_csv() {
        let csv = b"frame_ms,cpu_ms,gpu_ms\n16.2,8.1,7.5\n12.0,5.0,6.0\n";
        assert_eq!(samples(&csv[..], None).unwrap(), vec![12.0, 16.2]);
        assert_eq!(samples(&csv[..], Some("cpu_ms")).unwrap(), vec![5.0, 8.1]);
        assert!(samples(&csv[..], Some("missing")).is_err());
    }
    #[test]
    fn rejects_invalid_traces() {
        for value in ["", "frame_ms", "0", "-1", "NaN", "inf", "16,17", "17\n\n"] {
            assert!(samples(value.as_bytes(), None).is_err());
        }
    }
}
