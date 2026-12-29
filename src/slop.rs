use serde_json::{json, Value};
use std::{ffi::OsString, fs, io, path::Path};

const MAX_DEPTH: usize = 32;
const MAX_FILES: usize = 20_000;

fn has_non_empty_call_args(line: &str, call: &str) -> bool {
    let Some((_, tail)) = line.split_once(call) else {
        return false;
    };
    let Some((inside, _)) = tail.split_once(')') else {
        return false;
    };
    !inside.trim().is_empty()
}

fn push_finding(
    findings: &mut Vec<Value>,
    rule: &str,
    severity: &str,
    file: &str,
    line: usize,
    message: &str,
) {
    findings.push(json!({
        "rule": rule,
        "severity": severity,
        "file": file,
        "line": line,
        "message": message
    }));
}

fn check_gdscript(rel: &str, text: &str, findings: &mut Vec<Value>) {
    let mut in_process = false;
    let mut in_physics = false;
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !raw.starts_with([' ', '\t']) && trimmed.starts_with("func ") {
            in_process = trimmed.starts_with("func _process(");
            in_physics = trimmed.starts_with("func _physics_process(");
        }
        if trimmed.contains("KinematicBody2D") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 3 API 'KinematicBody2D' detected; use CharacterBody2D in Godot 4",
            );
        }
        if trimmed.contains("yield(") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 3 'yield()' detected; use 'await' in Godot 4",
            );
        }
        if has_non_empty_call_args(trimmed, "move_and_slide(") {
            push_finding(
                findings,
                "godot-legacy-api",
                "error",
                rel,
                line_no,
                "Godot 4 move_and_slide() takes no arguments; set velocity first",
            );
        }
        if trimmed.contains(".connect(\"") {
            push_finding(
                findings,
                "godot-legacy-api",
                "warning",
                rel,
                line_no,
                "String-based Godot 3 signal connect(); use typed signal.connect(callable)",
            );
        }
        if (in_process || in_physics) && trimmed.contains("print(") {
            push_finding(
                findings,
                "hot-loop-log",
                "warning",
                rel,
                line_no,
                "print() inside _process/_physics_process degrades frame pacing",
            );
        }
        if in_process
            && (trimmed.contains("position +=") || trimmed.contains("global_position +="))
            && !trimmed.contains("delta")
        {
            push_finding(
                findings,
                "fps-dependent-motion",
                "error",
                rel,
                line_no,
                "Position update in _process() without delta is frame-rate dependent",
            );
        }
    }
}

fn check_csharp(rel: &str, text: &str, findings: &mut Vec<Value>) {
    let uses_new_input = text.contains("UnityEngine.InputSystem");
    let mut in_update = false;
    let mut in_fixed = false;
    let mut brace_depth: i32 = 0;
    let mut loop_depth: Option<i32> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if uses_new_input
            && (trimmed.contains("Input.GetAxis")
                || trimmed.contains("Input.GetKey")
                || trimmed.contains("Input.GetButton"))
        {
            push_finding(
                findings,
                "unity-mixed-input",
                "error",
                rel,
                line_no,
                "Mixing legacy Input.* with UnityEngine.InputSystem in the same script",
            );
        }
        if trimmed.contains("void Update(") {
            in_update = true;
            in_fixed = false;
            loop_depth = Some(brace_depth);
        } else if trimmed.contains("void FixedUpdate(") {
            in_fixed = true;
            in_update = false;
            loop_depth = Some(brace_depth);
        }
        if in_update || in_fixed {
            if trimmed.contains("GameObject.Find(") || trimmed.contains("FindObjectOfType<") {
                push_finding(
                    findings,
                    "unity-hot-loop-find",
                    "error",
                    rel,
                    line_no,
                    "Scene lookup (Find/FindObjectOfType) inside Update/FixedUpdate causes spikes",
                );
            }
            if trimmed.contains("Debug.Log(") {
                push_finding(
                    findings,
                    "hot-loop-log",
                    "warning",
                    rel,
                    line_no,
                    "Debug.Log() inside Update/FixedUpdate allocates garbage every frame",
                );
            }
            if in_update && trimmed.contains("position +=") && !trimmed.contains("deltaTime") {
                push_finding(
                    findings,
                    "fps-dependent-motion",
                    "error",
                    rel,
                    line_no,
                    "Position update in Update() without Time.deltaTime is frame-rate dependent",
                );
            }
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if loop_depth.is_some_and(|d| brace_depth <= d) {
                        in_update = false;
                        in_fixed = false;
                        loop_depth = None;
                    }
                }
                _ => {}
            }
        }
    }
}

fn check_web_script(rel: &str, text: &str, findings: &mut Vec<Value>) {
    let mut in_loop = false;
    let mut brace_depth: i32 = 0;
    let mut loop_depth: Option<i32> = None;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("update(") || trimmed.contains("onUpdate(") {
            in_loop = true;
            loop_depth = Some(brace_depth);
        }
        if in_loop && trimmed.contains("console.log(") {
            push_finding(
                findings,
                "hot-loop-log",
                "warning",
                rel,
                line_no,
                "console.log() inside frame update loop degrades browser frame pacing",
            );
        }
        for ch in trimmed.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if loop_depth.is_some_and(|d| brace_depth <= d) {
                        in_loop = false;
                        loop_depth = None;
                    }
                }
                _ => {}
            }
        }
    }
}

fn check_rust_bevy(rel: &str, text: &str, findings: &mut Vec<Value>) {
    if !text.contains("bevy::") {
        return;
    }
    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains(".single().unwrap()") || trimmed.contains(".single_mut().unwrap()") {
            push_finding(
                findings,
                "bevy-hot-unwrap",
                "error",
                rel,
                line_no,
                "Query::single().unwrap() panics if entity count != 1; use `let Ok(...) = ... else { return; };`",
            );
        }
        if trimmed.contains("println!(") {
            push_finding(
                findings,
                "hot-loop-log",
                "warning",
                rel,
                line_no,
                "println!() in Bevy gameplay modules degrades frame pacing; prefer bevy::log or debug guards",
            );
        }
    }
}

pub fn scan_slop(root: &Path) -> io::Result<Value> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::other("Expected a game directory"));
    }
    let mut findings = Vec::new();
    let mut files_scanned = 0usize;
    let mut pending = vec![(root.clone(), 0usize)];
    let mut godot_project: Option<String> = None;
    let mut state_text: Option<String> = None;

    while let Some((dir, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            continue;
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_symlink() || name.starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                if !matches!(
                    &*name,
                    "Library"
                        | "Temp"
                        | "Logs"
                        | "node_modules"
                        | "target"
                        | "build"
                        | "dist"
                        | "obj"
                        | "bin"
                        | "2d-gamedev-architect-skill"
                ) {
                    pending.push((path, depth + 1));
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            files_scanned += 1;
            if files_scanned > MAX_FILES {
                return Err(io::Error::other("Project exceeds 20,000 file safety limit"));
            }
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if rel == "project.godot" && entry.metadata()?.len() <= 256_000 {
                godot_project = fs::read_to_string(&path).ok();
                continue;
            }
            if rel == "docs/STATE.md" && entry.metadata()?.len() <= 64_000 {
                state_text = fs::read_to_string(&path).ok();
                continue;
            }
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("");
            if !matches!(ext, "gd" | "cs" | "ts" | "js" | "tsx" | "mjs" | "rs") {
                continue;
            }
            if entry.metadata()?.len() > 4_000_000 {
                continue;
            }
            let text = fs::read_to_string(&path)?;
            match ext {
                "gd" => check_gdscript(&rel, &text, &mut findings),
                "cs" => check_csharp(&rel, &text, &mut findings),
                "rs" => check_rust_bevy(&rel, &text, &mut findings),
                _ => check_web_script(&rel, &text, &mut findings),
            }
        }
    }

    if let (Some(proj), Some(st)) = (godot_project, state_text) {
        let pixel_ppu = st
            .lines()
            .any(|l| matches!(l.trim(), "PPU=8" | "PPU=16" | "PPU=32"));
        if pixel_ppu && !proj.contains("default_texture_filter=0") {
            push_finding(
                &mut findings,
                "godot-pixel-filter",
                "warning",
                "project.godot",
                1,
                "Pixel-art PPU set in docs/STATE.md without default_texture_filter=0 (Nearest) in project.godot",
            );
        }
    }

    let errors = findings.iter().filter(|f| f["severity"] == "error").count();
    Ok(json!({
        "ok": errors == 0,
        "files_scanned": files_scanned,
        "errors": errors,
        "warnings": findings.len() - errors,
        "findings": findings
    }))
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda slop [ROOT] [--json] [--strict]";
    let mut root = None;
    let (mut machine, mut strict) = (false, false);
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--json") => machine = true,
            Some("--strict") => strict = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let data = scan_slop(root.unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
    let findings = data["findings"].as_array().unwrap();
    if machine {
        println!("{data}");
    } else {
        println!(
            "gda slop: scanned={} errors={} warnings={}",
            data["files_scanned"], data["errors"], data["warnings"]
        );
        for item in findings {
            println!(
                "  [{}] {}:{} ({}) {}",
                item["severity"].as_str().unwrap_or(""),
                item["file"].as_str().unwrap_or(""),
                item["line"],
                item["rule"].as_str().unwrap_or(""),
                item["message"].as_str().unwrap_or("")
            );
        }
    }
    Ok(!strict || findings.is_empty())
}
