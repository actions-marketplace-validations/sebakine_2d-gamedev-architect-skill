use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

pub fn routes() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!("../routes.json")).expect("bundled routes")
}

fn read(root: &Path, name: &str) -> Result<Option<String>, String> {
    let path = root.join(name);
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Ok(None);
    }
    let resolved = path.canonicalize().map_err(|e| e.to_string())?;
    if !resolved.starts_with(root) || !resolved.is_file() {
        return Err(format!("Invalid project file: {name}"));
    }
    fs::read_to_string(resolved)
        .map(|s| Some(s.trim_start_matches('\u{feff}').to_owned()))
        .map_err(|e| format!("{name}: {e}"))
}

fn state(text: &str) -> Result<BTreeMap<&str, &str>, String> {
    let mut fields = BTreeMap::new();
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
            || fields.insert(key, value).is_some()
        {
            return Err(format!("Invalid or repeated key on line {}", i + 1));
        }
    }
    for line in include_str!("../templates/STATE_TEMPLATE.md").lines() {
        let key = line.split_once('=').unwrap().0;
        if !fields.contains_key(key) {
            return Err(format!("Missing {key}"));
        }
    }
    if !routes().contains_key(fields["Phase"]) {
        return Err("Unknown Phase".into());
    }
    if !matches!(
        fields["Engine"],
        "godot" | "unity" | "web" | "bevy" | "undecided"
    ) {
        return Err("Unknown Engine".into());
    }
    for key in fields["Locked"].split(',').map(str::trim) {
        if key != "none" && !fields.contains_key(key) {
            return Err(format!("Unknown lock: {key}"));
        }
    }
    Ok(fields)
}

fn detect(root: &Path) -> Result<Vec<(&'static str, String)>, String> {
    let mut found = Vec::new();
    if read(root, "project.godot")?.is_some() {
        found.push(("godot", "project.godot".into()))
    }
    if let Some(text) = read(root, "ProjectSettings/ProjectVersion.txt")? {
        let version = text
            .lines()
            .find_map(|l| l.strip_prefix("m_EditorVersion: "))
            .unwrap_or("unknown");
        found.push((
            "unity",
            format!("ProjectSettings/ProjectVersion.txt ({version})"),
        ))
    }
    if let Some(text) = read(root, "package.json")? {
        let pkg: Value = serde_json::from_str(&text).map_err(|e| format!("package.json: {e}"))?;
        for name in ["phaser", "kaplay"] {
            if let Some(spec) = ["dependencies", "devDependencies"]
                .iter()
                .find_map(|key| pkg[*key][name].as_str())
            {
                let range = if spec
                    .chars()
                    .all(|c| c.is_ascii_digit() || ".^~* <>=|-".contains(c))
                {
                    spec
                } else {
                    "custom"
                };
                found.push(("web", format!("package.json ({name} {range})")))
            }
        }
    }
    if let Some(text) = read(root, "Cargo.toml")? {
        let mut in_deps = false;
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with('[') {
                in_deps = t == "[dependencies]" || t == "[workspace.dependencies]";
                continue;
            }
            if in_deps
                && (t.starts_with("bevy ") || t.starts_with("bevy=") || t.starts_with("bevy."))
            {
                found.push(("bevy", "Cargo.toml (bevy)".into()));
                break;
            }
        }
    }
    Ok(found)
}

pub fn inspect_data(root: &Path, validate: bool) -> Result<(bool, Value), String> {
    let root = root.canonicalize().map_err(|e| format!("Project: {e}"))?;
    if !root.is_dir() {
        return Err("Expected a directory".into());
    }
    let found = detect(&root)?;
    let text = read(&root, "docs/STATE.md")?;
    let mut problems = Vec::new();
    let mut warnings = Vec::new();
    let parsed = match text.as_deref().map(state).transpose() {
        Ok(Some(fields)) => Some(fields),
        Ok(None) => {
            if validate {
                problems.push("Missing docs/STATE.md".to_string())
            } else {
                warnings.push("Uninitialized: start with /pitch")
            }
            None
        }
        Err(e) => {
            problems.push(e);
            None
        }
    };
    if found.is_empty() {
        warnings.push("No supported engine marker detected")
    }
    if found.len() > 1 {
        problems.push("Multiple engine markers: select a single game root".into())
    }
    if let Some(fields) = &parsed {
        let engine = fields["Engine"];
        if engine != "undecided" && found.iter().any(|(kind, _)| *kind != engine) {
            problems.push(format!("Engine={engine} conflicts with project files"))
        }
    }
    let phase = parsed.as_ref().map(|s| s["Phase"]);
    let ok = problems.is_empty();
    Ok((
        ok,
        json!({"ok":ok,"markers":found,"phase":phase,"warnings":warnings,"errors":problems}),
    ))
}

pub fn inspect(root: &Path, validate: bool, machine: bool) -> Result<bool, String> {
    let (ok, data) = inspect_data(root, validate)?;
    if machine {
        println!("{data}");
    } else {
        for pair in data["markers"].as_array().unwrap() {
            println!(
                "Engine: {} via {}",
                pair[0].as_str().unwrap(),
                pair[1].as_str().unwrap()
            );
        }
        if let Some(route) = data["phase"].as_str() {
            println!("Phase: {route}")
        }
        for item in data["warnings"].as_array().unwrap() {
            println!("WARN {}", item.as_str().unwrap())
        }
        for item in data["errors"].as_array().unwrap() {
            println!("ERROR {}", item.as_str().unwrap())
        }
        if ok {
            println!("No blocking findings")
        }
    }
    Ok(ok)
}

pub fn next_data(root: &Path, request: Option<&str>) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a project directory".into());
    }
    let routes = routes();
    if let Some(route) = request {
        if !routes.contains_key(route) {
            return Err("Unknown phase. Run gda routes".into());
        }
    }
    let text = read(&root, "docs/STATE.md")?;
    let fields = text.as_deref().map(state).transpose()?;
    let markers = detect(&root)?;
    let conflict = markers.len() > 1
        || fields.as_ref().is_some_and(|f| {
            f["Engine"] != "undecided" && markers.iter().any(|(kind, _)| *kind != f["Engine"])
        });
    let (mut route, mut reason) = if conflict {
        ("/doctor", "Conflicting engine evidence")
    } else if let Some(explicit) = request.filter(|v| *v != "/resume") {
        (explicit, "Requested phase")
    } else if let Some(f) = &fields {
        if f["Phase"] == "/resume" {
            ("/doctor", "Resolve recursive resume in state")
        } else {
            (f["Phase"], "Saved phase")
        }
    } else if !markers.is_empty() || root.join("docs/GDD.md").is_file() {
        ("/doctor", "Existing project without GDA state")
    } else {
        ("/pitch", "New project")
    };
    if matches!(
        route,
        "/lite" | "/prototype" | "/refactor" | "/save" | "/juice" | "/ui" | "/level"
    ) {
        if fields.as_ref().is_none_or(|f| f["Loop"] == "undecided") {
            (route, reason) = ("/pitch", "Confirm loop before implementation")
        } else if fields
            .as_ref()
            .is_some_and(|f| matches!(f["Slice"], "unplanned" | "undecided"))
        {
            (route, reason) = ("/plan", "Confirm slice before implementation")
        } else if fields
            .as_ref()
            .is_some_and(|f| f["Contracts"] != "confirmed")
        {
            (route, reason) = ("/arch", "Confirm contracts before implementation")
        }
    }
    Ok(
        json!({"route":route,"module":routes[route],"reason":reason,"requested":request,"blocker":fields.as_ref().map(|f|f["Blocker"])}),
    )
}

pub fn next(root: &Path, request: Option<&str>) -> Result<bool, String> {
    let data = next_data(root, request)?;
    println!("{data}");
    Ok(true)
}
