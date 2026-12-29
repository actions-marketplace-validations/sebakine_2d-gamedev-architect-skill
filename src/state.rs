use crate::project;
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    io::Write,
    path::Path,
};

fn parse_ordered_state(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        if i >= 30 {
            return Err("State exceeds 30 lines".into());
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("Missing = on line {}", i + 1))?;
        if !key.starts_with(|c: char| c.is_alphabetic() || c == '_')
            || !key.chars().all(|c| c.is_alphanumeric() || c == '_')
            || value.trim().is_empty()
            || !seen.insert(key.to_owned())
        {
            return Err(format!("Invalid or repeated key on line {}", i + 1));
        }
        entries.push((key.to_owned(), value.to_owned()));
    }
    validate_entries(&entries)?;
    Ok(entries)
}

fn validate_entries(entries: &[(String, String)]) -> Result<(), String> {
    if entries.is_empty() || entries.len() > 30 {
        return Err("State must have between 1 and 30 lines".into());
    }
    let map: BTreeMap<&str, &str> = entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    if map.len() != entries.len() {
        return Err("Duplicate key in state".into());
    }
    for (k, v) in entries {
        if !k.starts_with(|c: char| c.is_alphabetic() || c == '_')
            || !k.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            return Err(format!("Invalid key: {k}"));
        }
        if v.trim().is_empty() || v.contains(['\n', '\r']) {
            return Err(format!("Invalid single-line value for {k}"));
        }
    }
    for line in include_str!("../templates/STATE_TEMPLATE.md").lines() {
        let key = line.split_once('=').unwrap().0;
        if !map.contains_key(key) {
            return Err(format!("Missing {key}"));
        }
    }
    if !project::routes().contains_key(map["Phase"]) {
        return Err(format!("Unknown Phase: {}", map["Phase"]));
    }
    if !matches!(
        map["Engine"],
        "godot" | "unity" | "web" | "bevy" | "undecided"
    ) {
        return Err(format!("Unknown Engine: {}", map["Engine"]));
    }
    for key in map["Locked"].split(',').map(str::trim) {
        if key != "none" && !map.contains_key(key) {
            return Err(format!("Unknown lock: {key}"));
        }
    }
    Ok(())
}

fn state_path(root: &Path) -> Result<std::path::PathBuf, String> {
    let root = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    if !root.is_dir() {
        return Err("Expected a project directory".into());
    }
    let docs = root.join("docs");
    if let Ok(meta) = fs::symlink_metadata(&docs) {
        if meta.file_type().is_symlink() {
            return Err("Refusing symlink at docs/".into());
        }
    }
    let state = docs.join("STATE.md");
    if let Ok(meta) = fs::symlink_metadata(&state) {
        if meta.file_type().is_symlink() {
            return Err("Refusing symlink at docs/STATE.md".into());
        }
    }
    Ok(state)
}

pub fn read_state_json(root: &Path) -> Result<Value, String> {
    let path = state_path(root)?;
    if !path.is_file() {
        return Err("Missing docs/STATE.md".into());
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let entries = parse_ordered_state(text.trim_start_matches('\u{feff}'))?;
    let mut obj = Map::new();
    for (k, v) in entries {
        obj.insert(k, Value::String(v));
    }
    Ok(Value::Object(obj))
}

pub fn init_state(root: &Path) -> Result<Value, String> {
    let path = state_path(root)?;
    if path.exists() {
        return Err("docs/STATE.md already exists".into());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, include_str!("../templates/STATE_TEMPLATE.md")).map_err(|e| e.to_string())?;
    read_state_json(root)
}

pub fn update_state_json(
    root: &Path,
    updates: &[(String, String)],
    unlock: &[String],
) -> Result<Value, String> {
    if updates.is_empty() {
        return Err("Provide at least one KEY=VALUE pair".into());
    }
    let path = state_path(root)?;
    if !path.is_file() {
        return Err("Missing docs/STATE.md (run `gda state init` first)".into());
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut entries = parse_ordered_state(text.trim_start_matches('\u{feff}'))?;
    let locked: BTreeSet<String> = entries
        .iter()
        .find(|(k, _)| k == "Locked")
        .map(|(_, v)| {
            v.split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| s != "none" && !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let unlocked: BTreeSet<&str> = unlock.iter().map(String::as_str).collect();

    for (key, value) in updates {
        if locked.contains(key) && !unlocked.contains(key.as_str()) {
            return Err(format!(
                "Key '{key}' is locked in docs/STATE.md; pass --unlock {key} to modify"
            ));
        }
        if let Some((_, existing)) = entries.iter_mut().find(|(k, _)| k == key) {
            *existing = value.clone();
        } else {
            entries.push((key.clone(), value.clone()));
        }
    }
    validate_entries(&entries)?;

    let body = entries
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let temp = path
        .parent()
        .unwrap()
        .join(format!(".STATE-{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    file.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(&temp, &path).map_err(|e| e.to_string())?;
    read_state_json(root)
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage:\n  gda state init [--root DIR] [--json]\n  gda state get [KEY] [--root DIR] [--json]\n  gda state set KEY=VALUE [KEY2=VALUE2 ...] [--root DIR] [--unlock KEY] [--json]";
    match args.first().and_then(|v| v.to_str()) {
        None | Some("-h" | "--help") => {
            println!("{usage}");
            Ok(true)
        }
        Some("init") => {
            let mut root = Path::new(".");
            let mut machine = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = init_state(root)?;
            if machine {
                println!("{data}");
            } else {
                println!("Initialized docs/STATE.md");
            }
            Ok(true)
        }
        Some("get") => {
            let mut root = Path::new(".");
            let mut key: Option<String> = None;
            let mut machine = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    Some(arg) if !arg.starts_with('-') && key.is_none() => {
                        key = Some(arg.to_owned());
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = read_state_json(root)?;
            if let Some(k) = key {
                let val = data
                    .get(&k)
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("Key not found: {k}"))?;
                if machine {
                    println!("{}", json!({ k: val }));
                } else {
                    println!("{val}");
                }
            } else if machine {
                println!("{data}");
            } else {
                for (k, v) in data.as_object().unwrap() {
                    println!("{k}={}", v.as_str().unwrap());
                }
            }
            Ok(true)
        }
        Some("set") => {
            let mut root = Path::new(".");
            let mut machine = false;
            let mut updates = Vec::new();
            let mut unlock = Vec::new();
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--json") => machine = true,
                    Some("--root") => {
                        i += 1;
                        root = Path::new(args.get(i).ok_or("Missing --root value")?);
                    }
                    Some("--unlock") => {
                        i += 1;
                        let k = args
                            .get(i)
                            .and_then(|v| v.to_str())
                            .ok_or("Missing --unlock key")?;
                        unlock.push(k.to_owned());
                    }
                    Some(pair) if pair.contains('=') && !pair.starts_with('-') => {
                        let (k, v) = pair.split_once('=').unwrap();
                        updates.push((k.to_owned(), v.to_owned()));
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            let data = update_state_json(root, &updates, &unlock)?;
            if machine {
                println!("{data}");
            } else {
                println!(
                    "Updated docs/STATE.md ({} keys)",
                    data.as_object().unwrap().len()
                );
            }
            Ok(true)
        }
        _ => Err(usage.into()),
    }
}
