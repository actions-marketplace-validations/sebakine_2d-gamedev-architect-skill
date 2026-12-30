//! Local project diagnostics, architecture checks, state management, MCP server, and frame pacing.
mod analyze;
mod architecture;
mod assets;
mod audio;
mod init;
mod install;
mod intent;
mod mcp;
mod project;
mod report;
mod rust_scan;
mod slop;
mod state;

use serde_json::json;
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
    process::ExitCode,
};

// Keep the trace streaming, including quoted fields that span physical lines.
fn samples(input: impl BufRead, column: Option<&str>) -> Result<Vec<f64>, String> {
    let mut times = Vec::new();
    let mut layout = None;
    let mut row = Vec::new();
    let mut field = String::new();
    let (mut quoted, mut closed) = (false, false);
    let mut start = 1;
    for (i, line) in input.lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        let slice = if i == 0 {
            line.trim_start_matches('\u{feff}')
        } else {
            line.as_str()
        };
        let mut chars = slice.chars().peekable();
        while let Some(c) = chars.next() {
            if quoted {
                if c != '"' {
                    field.push(c);
                } else if chars.next_if_eq(&'"').is_some() {
                    field.push('"');
                } else {
                    quoted = false;
                    closed = true;
                }
            } else if c == ',' {
                row.push(std::mem::take(&mut field));
                closed = false;
            } else if !closed && c == '"' && field.trim().is_empty() {
                field.clear();
                quoted = true;
            } else if c == '"' || (closed && !c.is_whitespace()) {
                return Err(format!("Invalid CSV quoting on line {}", i + 1));
            } else {
                field.push(c);
            }
        }
        if quoted {
            field.push('\n');
            continue;
        }
        row.push(std::mem::take(&mut field));
        closed = false;
        if layout.is_none() {
            let target = column.unwrap_or("frame_ms");
            if row.iter().any(|s| s.trim().parse::<f64>().is_err()) {
                let mut found = row.iter().enumerate().filter(|(_, s)| s.trim() == target);
                let idx = found
                    .next()
                    .ok_or_else(|| format!("Column '{target}' not found in CSV header"))?
                    .0;
                if target.is_empty() || found.next().is_some() {
                    return Err(format!("Ambiguous column '{target}'"));
                }
                layout = Some((row.len(), idx));
                row.clear();
                start = i + 2;
                continue;
            }
            if column.is_some() {
                return Err("CSV header required when using --column".into());
            }
            layout = Some((1, 0));
        }
        let (width, idx) = layout.unwrap();
        if row.len() != width {
            return Err(format!("Expected {width} columns on line {start}"));
        }
        let ms = row[idx]
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x > 0.0)
            .ok_or_else(|| format!("Expected one positive duration in ms on line {start}"))?;
        times.push(ms);
        row.clear();
        start = i + 2;
    }
    if quoted {
        return Err(format!("Unclosed CSV field on line {start}"));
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
            "_gda() {{\n  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"\n  if [[ $COMP_CWORD -eq 1 ]]; then\n    COMPREPLY=( $(compgen -W \"init doctor validate next analyze assets audio slop graph watch report state frames routes hosts install update uninstall mcp completions --version --help\" -- \"$cur\") )\n  fi\n}}\ncomplete -F _gda gda"
        ),
        "zsh" => println!(
            "#compdef gda\n_gda() {{\n  local -a cmds\n  cmds=(init doctor validate next analyze assets audio slop graph watch report state frames routes hosts install update uninstall mcp completions)\n  _describe 'command' cmds\n}}\ncompdef _gda gda"
        ),
        "powershell" => println!(
            "Register-ArgumentCompleter -Native -CommandName gda -ScriptBlock {{\n  param($wordToComplete, $commandAst, $cursorPosition)\n  @('init','doctor','validate','next','analyze','assets','audio','slop','graph','watch','report','state','frames','routes','hosts','install','update','uninstall','mcp','completions') | Where-Object {{ $_ -like \"$wordToComplete*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_) }}\n}}"
        ),
        _ => return Err("Usage: gda completions <bash|zsh|powershell>".into()),
    }
    Ok(true)
}

fn run() -> Result<bool, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let usage = "gda init --engine <godot|unity|web|bevy> [--root DIR] [--layered] [--json]\ngda report FILE.json [MORE.json ...] [--json|--sarif]\ngda next [ROOT] [/phase]\ngda next [ROOT] --intent TEXT\ngda state init|get|set ...\ngda hosts [--root DIR]\ngda install|update|uninstall --host NAME [--root DIR] [--dry-run]\ngda analyze [ROOT] [--index] [--json|--markdown] [--strict]\ngda assets [ROOT] [--json|--sarif] [--strict]\ngda audio [ROOT] [--json|--sarif] [--strict]\ngda slop [ROOT] [--json] [--strict | --fail-on error|warning]\ngda graph [ROOT] [--mermaid|--dot|--json]\ngda watch [ROOT] [--interval MS] [--once]\ngda doctor [ROOT] [--json]\ngda validate [ROOT] [--json]\ngda routes\ngda frames FILE.csv TARGET_FPS [--json] [--column NAME]\ngda mcp [config --host NAME]\ngda completions <bash|zsh|powershell>";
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
                println!("Usage: gda next [ROOT] [/phase]\ngda next [ROOT] --intent TEXT");
                return Ok(true);
            }
            if args.get(1).is_some_and(|s| s == "--intent") && args.len() == 3 {
                let hint = intent::suggest(args[2].to_str().ok_or("Invalid intent")?)?;
                return project::next(std::path::Path::new("."), Some(hint));
            }
            if args.get(2).is_some_and(|s| s == "--intent") && args.len() == 4 {
                let hint = intent::suggest(args[3].to_str().ok_or("Invalid intent")?)?;
                return project::next(std::path::Path::new(&args[1]), Some(hint));
            }
            if args.len() > 3 || args.iter().skip(1).any(|a| a == "--intent") {
                return Err(
                    "Usage: gda next [ROOT] [/phase]\ngda next [ROOT] --intent TEXT".into(),
                );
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
        Some("init") => return init::run(&args[1..]),
        Some("hosts" | "install" | "update" | "uninstall") => return install::run(&args),
        Some("report") => return report::run(&args[1..]),
        Some("analyze") => return analyze::run(&args[1..]),
        Some("assets") => return assets::run(&args[1..]),
        Some("audio") => return audio::run(&args[1..]),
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
            Some("--column") if column.is_none() => {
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
    let meta = std::fs::symlink_metadata(positional[0]).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("Refusing symlink or non-regular frame trace file".into());
    }
    if meta.len() > 64 * 1024 * 1024 {
        return Err("Frame trace CSV exceeds 64 MiB limit".into());
    }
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
