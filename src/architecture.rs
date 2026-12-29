use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
    path::Path,
};

fn resolve(file: &str, raw: &str) -> Option<String> {
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    let path = if let Some(resource) = raw.strip_prefix("res://") {
        parts.clear();
        resource
    } else if raw.starts_with('.') {
        raw
    } else {
        return None;
    };
    for component in path.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            normal => parts.push(normal),
        }
    }
    Some(parts.join("/"))
}

fn dependency(line: &str) -> Option<&str> {
    let value = if line.starts_with("import ") || line.starts_with("export ") {
        line.split_once(" from ")
            .map(|(_, v)| v)
            .or_else(|| line.strip_prefix("import "))?
    } else {
        ["preload(", "load(", "require(", "import("]
            .iter()
            .find_map(|token| line.split_once(token).map(|(_, v)| v))?
    }
    .trim_start();
    let quote = value.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    Some(value[1..].split_once(quote)?.0)
}

pub fn facts(file: &str, text: &str) -> Value {
    let mut links = BTreeSet::new();
    let mut roles = BTreeMap::new();
    let mut count = 0;
    for (i, line) in text.lines().enumerate() {
        count += 1;
        let line = line.trim();
        if ["#", "//", "*"].iter().any(|p| line.starts_with(p)) {
            continue;
        }
        if let Some(target) = dependency(line).and_then(|raw| resolve(file, raw)) {
            links.insert(target);
        }
        for (role, markers) in [
            (
                "input",
                ["Input.", "InputAction", "input.keyboard", "onKeyDown("],
            ),
            (
                "physics",
                [
                    "move_and_slide(",
                    "Rigidbody2D",
                    "physics.add",
                    "move_and_collide(",
                ],
            ),
            (
                "audio",
                [
                    "AudioStreamPlayer",
                    "AudioSource",
                    "sound.play(",
                    "AudioServer.",
                ],
            ),
            (
                "ui",
                ["Label", "TextMeshPro", "getElementById(", "add.text("],
            ),
        ] {
            if markers.iter().any(|m| line.contains(m)) {
                roles.entry(role).or_insert(i + 1);
            }
        }
    }
    json!({"lines":count,"imports":links,"roles":roles})
}

pub fn review(files: &BTreeMap<String, Value>, findings: &mut Vec<String>) -> usize {
    let mut graph = BTreeMap::new();
    for (file, data) in files {
        let lines = data["lines"].as_u64().unwrap_or_default();
        if lines > 500 {
            findings.push(format!("{file}: {lines} lines, review responsibilities"))
        }
        if data["roles"].as_object().is_some_and(|v| v.len() >= 3) {
            findings.push(format!(
                "{file}: possible God Object; responsibility markers at lines {}",
                data["roles"]
            ));
        }
        let mut targets = BTreeSet::new();
        for name in data["imports"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            for suffix in ["", ".ts", ".js", ".tsx", ".mjs", "/index.ts", "/index.js"] {
                if let Some((key, _)) = files.get_key_value(&format!("{name}{suffix}")) {
                    targets.insert(key.as_str());
                    break;
                }
            }
        }
        graph.insert(file.as_str(), targets);
    }
    let mut done = BTreeSet::new();
    let mut active = BTreeMap::new();
    let mut path = Vec::new();
    for &start in graph.keys() {
        let mut stack = vec![(start, false)];
        while let Some((node, exit)) = stack.pop() {
            if exit {
                path.pop();
                active.remove(node);
                done.insert(node);
                continue;
            }
            if done.contains(node) {
                continue;
            }
            if let Some(&position) = active.get(node) {
                findings.push(format!(
                    "Dependency cycle: {} -> {node}",
                    path[position..].join(" -> ")
                ));
                continue;
            }
            active.insert(node, path.len());
            path.push(node);
            stack.push((node, true));
            stack.extend(graph[node].iter().map(|&child| (child, false)));
        }
    }
    graph.values().map(BTreeSet::len).sum()
}

pub fn png(path: &Path) -> io::Result<Option<u64>> {
    let mut bytes = [0u8; 24];
    let mut file = File::open(path)?;
    if let Err(e) = file.read_exact(&mut bytes) {
        if e.kind() == io::ErrorKind::UnexpectedEof {
            return Ok(None);
        }
        return Err(e);
    }
    if &bytes[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" {
        return Ok(None);
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    Ok((w > 0 && h > 0 && w <= 0x7fffffff && h <= 0x7fffffff)
        .then(|| u64::from(w) * u64::from(h) * 4))
}
