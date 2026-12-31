use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read},
    path::Path,
};

pub struct AnalyzeConfig {
    pub max_lines: u64,
    pub max_texture_mib: u64,
    pub max_audio_mib: u64,
    pub god_object_threshold: usize,
    pub ignore_dirs: BTreeSet<String>,
    pub pixel_art: bool,
    pub rules: BTreeMap<String, String>,
    pub ts_aliases: Vec<(String, String)>,
}

impl Default for AnalyzeConfig {
    fn default() -> Self {
        Self {
            max_lines: 500,
            max_texture_mib: 16,
            max_audio_mib: 10,
            god_object_threshold: 3,
            ignore_dirs: BTreeSet::new(),
            ts_aliases: Vec::new(),
            rules: BTreeMap::new(),
            pixel_art: false,
        }
    }
}

fn load_tsconfig_aliases(root: &Path) -> Vec<(String, String)> {
    let path = root.join("tsconfig.json");
    let Ok(meta) = std::fs::symlink_metadata(&path) else {
        return Vec::new();
    };
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > 4_000_000 {
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let (cleaned, _) = lex_strip(text.trim_start_matches('\u{feff}'), false);
    let Ok(data) = serde_json::from_str::<Value>(&cleaned) else {
        return Vec::new();
    };
    let Some(opts) = data.get("compilerOptions") else {
        return Vec::new();
    };
    let base = opts
        .get("baseUrl")
        .and_then(Value::as_str)
        .unwrap_or(".")
        .trim_start_matches("./")
        .trim_end_matches('/');
    let mut aliases = Vec::new();
    if let Some(paths) = opts.get("paths").and_then(Value::as_object) {
        for (pattern, targets) in paths {
            let Some(first) = targets
                .as_array()
                .and_then(|a| a.first())
                .and_then(Value::as_str)
            else {
                continue;
            };
            let prefix = pattern.trim_end_matches('*').to_owned();
            let raw_target = first.trim_end_matches('*').trim_start_matches("./");
            let resolved_target = if base.is_empty() || base == "." {
                raw_target.to_owned()
            } else {
                format!("{base}/{raw_target}")
            };
            aliases.push((prefix, resolved_target));
        }
    }
    aliases
}

pub fn read_text_lossy(path: &Path) -> io::Result<(String, bool)> {
    let bytes = std::fs::read(path)?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok((text, false)),
        Err(err) => Ok((String::from_utf8_lossy(err.as_bytes()).into_owned(), true)),
    }
}

pub fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    let mut last_err = None;
    for wait_ms in [0u64, 10, 25, 50, 100, 150, 250] {
        if wait_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(wait_ms));
        }
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => last_err = Some(e),
            Err(e) => return Err(e),
        }
    }
    Err(last_err.unwrap())
}

pub fn project_config(root: &Path) -> io::Result<Value> {
    let path = root.join(".gdarc.json");
    if !path.try_exists()? {
        return Ok(json!({}));
    }
    let meta = path.symlink_metadata()?;
    if meta.is_symlink() || !meta.is_file() {
        return Err(io::Error::other("Invalid .gdarc.json path"));
    }
    if meta.len() > 1_048_576 {
        return Err(io::Error::other(".gdarc.json exceeds 1 MiB limit"));
    }
    let text = std::fs::read_to_string(&path)?;
    let data: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(io::Error::other)?;
    Ok(data)
}

impl AnalyzeConfig {
    pub fn load(root: &Path) -> io::Result<Self> {
        let mut cfg = Self {
            ts_aliases: load_tsconfig_aliases(root),
            ..Self::default()
        };
        let data = project_config(root)?;
        if let Some(pixel) = data.get("pixel_art") {
            cfg.pixel_art = pixel
                .as_bool()
                .ok_or_else(|| io::Error::other("pixel_art must be boolean"))?;
        }
        if let Some(rules) = data.get("slop_rules") {
            for (rule, severity) in rules
                .as_object()
                .ok_or_else(|| io::Error::other("slop_rules must be an object"))?
            {
                let level = severity.as_str().unwrap_or("");
                if !matches!(level, "off" | "warning" | "error")
                    || !crate::slop::RULES.contains(&rule.as_str())
                {
                    return Err(io::Error::other(format!(
                        "Invalid slop rule or severity: {rule}"
                    )));
                }
                cfg.rules.insert(rule.clone(), level.to_owned());
            }
        }
        if let Some(v) = data.get("max_lines").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_lines = v;
            }
        }
        if let Some(v) = data.get("max_texture_mib").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_texture_mib = v;
            }
        }
        if let Some(v) = data.get("max_audio_mib").and_then(Value::as_u64) {
            if v > 0 {
                cfg.max_audio_mib = v;
            }
        }
        if let Some(v) = data.get("god_object_threshold").and_then(Value::as_u64) {
            if v > 0 {
                cfg.god_object_threshold = usize::try_from(v).unwrap_or(3);
            }
        }
        if let Some(arr) = data.get("ignore_dirs").and_then(Value::as_array) {
            for item in arr.iter().filter_map(Value::as_str) {
                if !item.is_empty() {
                    cfg.ignore_dirs.insert(item.to_owned());
                }
            }
        }
        Ok(cfg)
    }
}

pub struct ScriptFacts {
    pub lines: u64,
    pub imports: Vec<String>,
    pub namespaces: Vec<String>,
    pub funcs: Vec<String>,
    pub roles: BTreeMap<String, usize>,
    pub len: u64,
    pub mtime: Option<u128>,
}

impl ScriptFacts {
    pub fn from_value(value: &Value) -> Option<Self> {
        let stamp = value.get("stamp")?.as_array()?;
        if stamp.len() != 2 {
            return None;
        }
        let len = stamp[0].as_u64()?;
        let mtime = match &stamp[1] {
            Value::Null => None,
            Value::String(s) => Some(s.parse::<u128>().ok()?),
            _ => return None,
        };
        let lines = value.get("lines")?.as_u64()?;
        let imports = value
            .get("imports")?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let namespaces = value
            .get("namespaces")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let funcs = value
            .get("funcs")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut roles = BTreeMap::new();
        for (k, v) in value.get("roles")?.as_object()? {
            roles.insert(k.clone(), usize::try_from(v.as_u64()?).ok()?);
        }
        Some(Self {
            lines,
            imports,
            namespaces,
            funcs,
            roles,
            len,
            mtime,
        })
    }

    pub fn to_value(&self) -> Value {
        json!({
            "lines": self.lines,
            "imports": self.imports,
            "namespaces": self.namespaces,
            "funcs": self.funcs,
            "roles": self.roles,
            "stamp": [self.len, self.mtime.map(|n| n.to_string())],
        })
    }
}

fn resolve(file: &str, raw: &str) -> Option<String> {
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    let path = if raw.starts_with("res://") {
        return Some(raw.to_owned());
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

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

pub fn contains_marker(line: &str, marker: &str) -> bool {
    let bytes = line.as_bytes();
    let mbytes = marker.as_bytes();
    let mut offset = 0;
    while let Some(pos) = line[offset..].find(marker) {
        let start = offset + pos;
        let end = start + mbytes.len();
        let left_ok = !is_ident_byte(mbytes[0]) || start == 0 || !is_ident_byte(bytes[start - 1]);
        let right_ok = !is_ident_byte(mbytes[mbytes.len() - 1])
            || end == bytes.len()
            || !is_ident_byte(bytes[end]);
        if left_ok && right_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

/// Strip comments (//, /* ... */, and # for GDScript) while preserving line numbers.
/// Returns (no_comments_with_strings, code_only_no_strings).
pub fn lex_strip(text: &str, hash_comments: bool) -> (String, String) {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut no_comments = String::with_capacity(len);
    let mut code_only = String::with_capacity(len);
    let mut i = 0;
    while i < len {
        let b = bytes[i];
        if !hash_comments && b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if !hash_comments && b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            while i < len {
                if bytes[i] == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                }
                if bytes[i] == b'*' && i + 1 < len && bytes[i + 1] == b'/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            no_comments.push(' ');
            code_only.push(' ');
            continue;
        }
        if hash_comments && b == b'#' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // C# verbatim strings: @"..." with "" escapes
        if !hash_comments && b == b'@' && i + 1 < len && bytes[i + 1] == b'"' {
            no_comments.push_str("@\"");
            code_only.push(' ');
            i += 2;
            while i < len {
                let c = bytes[i];
                if c == b'"' {
                    no_comments.push('"');
                    i += 1;
                    if i < len && bytes[i] == b'"' {
                        no_comments.push('"');
                        i += 1;
                        continue;
                    }
                    break;
                }
                if c == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                    i += 1;
                    continue;
                }
                let ch = text[i..].chars().next().unwrap();
                no_comments.push(ch);
                i += ch.len_utf8();
            }
            continue;
        }
        if matches!(b, b'"' | b'\'' | b'`') {
            let quote = b;
            if hash_comments && bytes[i..].starts_with(&[quote; 3]) {
                i += 3;
                while i < len && !bytes[i..].starts_with(&[quote; 3]) {
                    if bytes[i] == b'\n' {
                        no_comments.push('\n');
                        code_only.push('\n');
                    }
                    i += 1;
                }
                i = (i + 3).min(len);
                continue;
            }
            no_comments.push(quote as char);
            code_only.push(' ');
            i += 1;
            while i < len {
                let c = bytes[i];
                if c == b'\\' && i + 1 < len {
                    no_comments.push('\\');
                    let next = bytes[i + 1];
                    if next == b'\n' {
                        no_comments.push('\n');
                        code_only.push('\n');
                    } else {
                        let escaped = text[i + 1..].chars().next().unwrap();
                        no_comments.push(escaped);
                        i += escaped.len_utf8() - 1;
                    }
                    i += 2;
                    continue;
                }
                if c == b'\n' {
                    no_comments.push('\n');
                    code_only.push('\n');
                    i += 1;
                    if quote != b'`' {
                        break;
                    }
                    continue;
                }
                if c == quote {
                    no_comments.push(quote as char);
                    i += 1;
                    break;
                }
                let ch = text[i..].chars().next().unwrap();
                no_comments.push(ch);
                i += ch.len_utf8();
            }
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        no_comments.push(ch);
        code_only.push(ch);
        i += ch.len_utf8();
    }
    (no_comments, code_only)
}

fn extract_quoted_after(s: &str) -> Option<&str> {
    let trimmed = s.trim_start();
    let quote = trimmed.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    Some(trimmed[1..].split_once(quote)?.0)
}

fn extract_dependencies(
    file: &str,
    no_comments: &str,
    is_cs: bool,
    links: &mut BTreeSet<String>,
    namespaces: &mut BTreeSet<String>,
) {
    if is_cs {
        for line in no_comments.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("namespace ") {
                let ns = rest
                    .split(|c: char| c == '{' || c == ';' || c.is_whitespace())
                    .next()
                    .unwrap_or("")
                    .trim();
                if !ns.is_empty() {
                    namespaces.insert(ns.to_owned());
                }
            } else if let Some(rest) = trimmed.strip_prefix("using ") {
                let rest = rest.strip_prefix("static ").unwrap_or(rest).trim();
                if !rest.contains('=') {
                    let ns = rest.trim_end_matches(';').trim();
                    if !ns.is_empty()
                        && ns != "System"
                        && !ns.starts_with("System.")
                        && ns != "UnityEngine"
                        && !ns.starts_with("UnityEngine.")
                    {
                        links.insert(format!("cs:{ns}"));
                    }
                }
            }
        }
        return;
    }

    // Handle single-line and multiline JS/TS imports/exports and function-style loaders.
    for token in ["preload(", "load(", "require(", "import("] {
        let mut rest = no_comments;
        while let Some((_, tail)) = rest.split_once(token) {
            if let Some(raw) = extract_quoted_after(tail) {
                if let Some(target) = resolve(file, raw) {
                    links.insert(target);
                } else if !raw.is_empty() {
                    links.insert(format!("alias:{raw}"));
                }
            }
            rest = tail;
        }
    }

    // Multiline `import ... from '...'` and `export ... from '...'`
    // Only inspect statements that start with import/export to avoid matching "from '...'" inside string literals.
    let mut stmt_buf = String::new();
    let mut in_import_export = false;
    for line in no_comments.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("import ")
            || trimmed.starts_with("import{")
            || trimmed.starts_with("import*")
            || trimmed.starts_with("export ")
            || trimmed.starts_with("export{")
            || trimmed.starts_with("export*")
        {
            in_import_export = true;
            stmt_buf.clear();
        }
        if in_import_export {
            stmt_buf.push_str(trimmed);
            stmt_buf.push(' ');
            let mut rest = stmt_buf.as_str();
            let mut matched = false;
            while let Some((before, tail)) = rest.split_once("from") {
                let prev_ok = before.as_bytes().last().is_none_or(|b| !is_ident_byte(*b));
                let next_ok = tail
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_whitespace() || matches!(*b, b'\'' | b'"'));
                if prev_ok && next_ok {
                    if let Some(raw) = extract_quoted_after(tail) {
                        if let Some(target) = resolve(file, raw) {
                            links.insert(target);
                        } else if !raw.is_empty() {
                            links.insert(format!("alias:{raw}"));
                        }
                        matched = true;
                    }
                }
                rest = tail;
            }
            if matched || trimmed.ends_with(';') {
                in_import_export = false;
                stmt_buf.clear();
            }
        }
    }

    // Side-effect imports: `import './b';`
    for line in no_comments.lines() {
        let trimmed = line.trim();
        if let Some(after) = trimmed.strip_prefix("import ") {
            if let Some(raw) = extract_quoted_after(after) {
                if let Some(target) = resolve(file, raw) {
                    links.insert(target);
                } else if !raw.is_empty() {
                    links.insert(format!("alias:{raw}"));
                }
            }
        }
    }
}

pub fn facts(file: &str, text: &str, len: u64, mtime: Option<u128>) -> ScriptFacts {
    if file.ends_with(".rs") {
        return crate::rust_scan::facts(text, len, mtime);
    }
    let is_gd = file.ends_with(".gd");
    let is_cs = file.ends_with(".cs");
    let (no_comments, code_only) = lex_strip(text, is_gd);
    let mut links = BTreeSet::new();
    let mut namespaces = BTreeSet::new();
    extract_dependencies(file, &no_comments, is_cs, &mut links, &mut namespaces);

    let mut groups: Vec<BTreeMap<String, usize>> = vec![BTreeMap::new()];
    let mut funcs = BTreeSet::new();
    let count = text.lines().count() as u64;
    for (i, line) in code_only.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if is_gd {
            if let Some(rest) = line.strip_prefix("func ") {
                if let Some((name, _)) = rest.split_once('(') {
                    let name = name.trim();
                    if !name.is_empty() {
                        funcs.insert(name.to_owned());
                    }
                }
            }
        }
        // Count responsibilities per declared type. Imports, generated code
        // and separate component classes are not combined into one object.
        if line.starts_with("import ") || line.starts_with("using ") || line.starts_with("export {")
        {
            continue;
        }
        if !line.starts_with("where ")
            && line
                .split_whitespace()
                .any(|w| matches!(w, "class" | "struct" | "interface"))
            && !line.contains(" : class")
            && !line.contains(" : struct")
        {
            groups.push(BTreeMap::new());
        }
        let roles = groups.last_mut().unwrap();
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
            if !roles.contains_key(role) && markers.iter().any(|m| contains_marker(line, m)) {
                roles.insert(role.to_owned(), i + 1);
            }
        }
    }
    let generated = file.ends_with(".g.cs")
        || file.ends_with(".generated.cs")
        || file.ends_with(".d.ts")
        || text
            .lines()
            .take(5)
            .any(|line| line.trim_start().starts_with("// <auto-generated"));
    let roles = if generated {
        BTreeMap::new()
    } else {
        groups
            .into_iter()
            .max_by_key(|g| g.len())
            .unwrap_or_default()
    };
    ScriptFacts {
        lines: count,
        imports: links.into_iter().collect(),
        namespaces: namespaces.into_iter().collect(),
        funcs: funcs.into_iter().collect(),
        roles,
        len,
        mtime,
    }
}

pub fn godot_prefix(root: &Path, file: &str) -> String {
    let mut parent = Path::new(file).parent();
    while let Some(dir) = parent {
        if dir.as_os_str().is_empty() {
            break;
        }
        if root
            .join(dir)
            .join("project.godot")
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
        {
            return format!("{}/", dir.to_string_lossy().replace('\\', "/"));
        }
        parent = dir.parent();
    }
    String::new()
}

pub fn module_edges(files: &BTreeMap<String, ScriptFacts>) -> BTreeSet<(String, String)> {
    let mut edges = BTreeSet::new();
    for (file, facts) in files {
        if !file.ends_with(".rs") {
            continue;
        }
        for link in facts.imports.iter().filter(|l| l.starts_with("mod:")) {
            if let Some(target) = crate::rust_scan::resolve(file, link, files) {
                edges.insert((file.clone(), target.to_owned()));
            }
        }
    }
    edges
}

pub fn build_graph(
    root: &Path,
    files: &BTreeMap<String, ScriptFacts>,
    ts_aliases: &[(String, String)],
) -> BTreeMap<String, BTreeSet<String>> {
    let mut ns_to_files: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (file, data) in files {
        for ns in &data.namespaces {
            ns_to_files
                .entry(ns.as_str())
                .or_default()
                .push(file.as_str());
        }
    }

    let mut graph = BTreeMap::new();
    let mut candidate = String::new();
    for (file, data) in files {
        let mut targets = BTreeSet::new();
        for name in &data.imports {
            if file.ends_with(".rs") {
                if name.starts_with("use:") {
                    if let Some(target) = crate::rust_scan::resolve(file, name, files) {
                        targets.insert(target.to_owned());
                    }
                }
                continue;
            }
            if let Some(resource) = name.strip_prefix("res://") {
                let path = format!("{}{resource}", godot_prefix(root, file));
                if files.contains_key(&path) {
                    targets.insert(path);
                }
                continue;
            }
            if let Some(ns) = name.strip_prefix("cs:") {
                if let Some(providers) = ns_to_files.get(ns) {
                    for &provider in providers {
                        if provider != file.as_str() {
                            targets.insert(provider.to_owned());
                        }
                    }
                }
                continue;
            }
            if let Some(raw_alias) = name.strip_prefix("alias:") {
                for (prefix, replacement) in ts_aliases {
                    if let Some(rest) = raw_alias.strip_prefix(prefix.as_str()) {
                        let mapped = format!("{replacement}{rest}");
                        for suffix in ["", ".ts", ".js", ".tsx", ".mjs", "/index.ts", "/index.js"] {
                            candidate.clear();
                            candidate.push_str(&mapped);
                            candidate.push_str(suffix);
                            if let Some((key, _)) = files.get_key_value(candidate.as_str()) {
                                targets.insert(key.clone());
                                break;
                            }
                        }
                    }
                }
                continue;
            }
            for suffix in ["", ".ts", ".js", ".tsx", ".mjs", "/index.ts", "/index.js"] {
                candidate.clear();
                candidate.push_str(name);
                candidate.push_str(suffix);
                if let Some((key, _)) = files.get_key_value(candidate.as_str()) {
                    targets.insert(key.clone());
                    break;
                }
            }
        }
        graph.insert(file.clone(), targets);
    }
    graph
}

fn is_entrypoint(file: &str) -> bool {
    let lower = file.to_ascii_lowercase();
    let base = lower.rsplit('/').next().unwrap_or(&lower);
    let first_dir = lower.split('/').next().unwrap_or("");
    base.starts_with("main.")
        || base.starts_with("index.")
        || base.starts_with("app.")
        || base.starts_with("boot.")
        || base.starts_with("entry.")
        || base.contains(".test.")
        || base.contains(".spec.")
        || base.contains(".config.")
        || matches!(first_dir, "tests" | "test" | "__tests__")
}

pub fn review(
    root: &Path,
    files: &BTreeMap<String, ScriptFacts>,
    cfg: &AnalyzeConfig,
    referenced: &BTreeSet<String>,
    findings: &mut Vec<String>,
) -> usize {
    for (file, data) in files {
        if file.ends_with(".rs") {
            for line in data.imports.iter().filter_map(|l| l.strip_prefix("parse:")) {
                findings.push(format!(
                    "{file}:{line}: Rust syntax not parsed; dependency coverage incomplete"
                ));
            }
        }
        if data.lines > cfg.max_lines {
            findings.push(format!(
                "{file}: {} lines, review responsibilities",
                data.lines
            ))
        }
        if data.roles.len() >= cfg.god_object_threshold {
            findings.push(format!(
                "{file}: possible God Object; responsibility markers at lines {}",
                json!(data.roles)
            ));
        }
    }
    let graph = build_graph(root, files, &cfg.ts_aliases);
    // Do not infer Rust orphans from imports. Cargo discovers binaries and tests separately.
    let declarations = module_edges(files);
    let extra = declarations
        .iter()
        .filter(|(src, dst)| !graph[src].contains(dst))
        .count();
    if files.len() >= 2 {
        let incoming: BTreeSet<&str> = graph
            .values()
            .flat_map(|targets| targets.iter().map(String::as_str))
            .collect();
        for file in files.keys() {
            if !file.ends_with(".rs")
                && !incoming.contains(file.as_str())
                && !referenced.contains(file)
                && !is_entrypoint(file)
            {
                findings.push(format!(
                    "{file}: possible orphan script (not referenced by scenes or other scripts)"
                ));
            }
        }
    }
    let mut done = BTreeSet::new();
    let mut active = BTreeMap::new();
    let mut path = Vec::new();
    for start in graph.keys() {
        let mut stack = vec![(start.as_str(), false)];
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
            stack.extend(graph[node].iter().map(|child| (child.as_str(), false)));
        }
    }
    extra + graph.values().map(BTreeSet::len).sum::<usize>()
}

pub fn png(path: &Path) -> io::Result<Option<u64>> {
    Ok(png_header(&mut File::open(path)?)?.map(|(w, h)| rgba8_bytes(w, h)))
}

pub fn rgba8_bytes(w: u32, h: u32) -> u64 {
    u64::from(w) * u64::from(h) * 4
}

pub fn png_header(file: &mut impl Read) -> io::Result<Option<(u32, u32)>> {
    let mut bytes = [0u8; 24];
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
    Ok((w > 0 && h > 0 && w <= 0x7fffffff && h <= 0x7fffffff).then_some((w, h)))
}
