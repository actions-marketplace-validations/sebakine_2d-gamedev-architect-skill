use crate::architecture::{self, AnalyzeConfig, ScriptFacts};
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs,
    io::{self, BufWriter, Write},
    path::Path,
    time::SystemTime,
};

const INDEX_FILE: &str = ".gda-index.json";
const INDEX_SCHEMA: &str = "gda-v1";

fn load_index(cache: &Path) -> io::Result<Option<BTreeMap<String, ScriptFacts>>> {
    if !cache.try_exists()? {
        return Ok(None);
    }
    if cache.symlink_metadata()?.is_symlink() || !cache.is_file() {
        return Err(io::Error::other("Invalid index path"));
    }
    let Ok(data) = serde_json::from_slice::<Value>(&fs::read(cache)?) else {
        return Ok(None);
    };
    if data["schema"] != INDEX_SCHEMA {
        return Ok(None);
    }
    let Some(entries) = data["files"].as_object() else {
        return Ok(None);
    };
    let mut loaded = BTreeMap::new();
    for (rel, val) in entries {
        if let Some(facts) = ScriptFacts::from_value(val) {
            loaded.insert(rel.clone(), facts);
        }
    }
    Ok(Some(loaded))
}

pub fn analyze_project(root: &Path, index: bool) -> io::Result<Value> {
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::other("Expected a game directory"));
    }
    scan(&root, index)
}

fn extract_unity_guid(line: &str) -> Option<&str> {
    let (_, tail) = line.split_once("guid:")?;
    let guid = tail
        .trim_start()
        .split(|c: char| !c.is_ascii_hexdigit())
        .next()?;
    (guid.len() == 32 && !guid.starts_with("0000000000000000")).then_some(guid)
}

fn extract_unity_guid(line: &str) -> Option<&str> {
    let (_, tail) = line.split_once("guid:")?;
    let guid = tail.trim_start().split(|c: char| !c.is_ascii_hexdigit()).next()?;
    (guid.len() == 32 && !guid.starts_with("0000000000000000")).then_some(guid)
}

fn scan(root: &Path, index: bool) -> io::Result<Value> {
    let cfg = AnalyzeConfig::load(root)?;
    let max_texture_bytes = cfg.max_texture_mib.saturating_mul(1024 * 1024);
    let max_audio_bytes = cfg.max_audio_mib.saturating_mul(1024 * 1024);
    let cache = root.join(INDEX_FILE);
    let mut previous = if index { load_index(&cache)? } else { None };
    let previous_count = previous.as_ref().map(BTreeMap::len);
    let mut files = BTreeMap::new();
    let mut reused = 0;
    let mut textures = BTreeMap::new();
    let mut total = 0u64;
    let mut paths = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    let mut meta_files = Vec::new();
    let mut known_guids = BTreeSet::new();
    let mut unity_guid_refs = Vec::new();
    let mut promises = Vec::new();
    let mut pending = vec![root.to_owned()];
    let mut scripts = 0;
    let mut scenes = 0;
    let mut dependencies = BTreeSet::new();
    let mut findings = Vec::new();
    while let Some(dir) = pending.pop() {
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
                ) && !cfg.ignore_dirs.contains(name.as_ref())
                {
                    let rel_dir = path
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    dirs.insert(rel_dir);
                    pending.push(path);
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            paths.insert(rel.clone());
            if rel.starts_with("Assets/") && rel.ends_with(".meta") {
                if entry.metadata()?.len() <= 65_536 {
                    if let Ok(meta_text) = fs::read_to_string(&path) {
                        for line in meta_text.lines() {
                            if let Some(guid) = extract_unity_guid(line) {
                                known_guids.insert(guid.to_ascii_lowercase());
                                break;
                            }
                        }
                    }
                }
                meta_files.push(rel.clone());
                continue;
            }
            if rel.starts_with("docs/")
                && rel.ends_with(".md")
                && entry.metadata()?.len() <= 4_000_000
            {
                for (i, line) in fs::read_to_string(&path)?.lines().enumerate() {
                    if let Some(reference) = line.trim().strip_prefix("GDA-Requires: ") {
                        promises.push((rel.clone(), i + 1, reference.trim().to_owned()));
                    }
                }
            }
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("wav") {
                let bytes = entry.metadata()?.len();
                if bytes >= max_audio_bytes {
                    findings.push(format!(
                        "{rel}: {} MiB uncompressed WAV audio",
                        bytes / 1048576
                    ));
                }
                continue;
            }
            if ext.eq_ignore_ascii_case("wav") {
                let bytes = entry.metadata()?.len();
                if bytes >= max_audio_bytes {
                    findings.push(format!("{rel}: {} MiB uncompressed WAV audio", bytes / 1048576));
                }
                continue;
            }
            if ext.eq_ignore_ascii_case("png") {
                if let Some(bytes) = architecture::png(&path)? {
                    total = total
                        .checked_add(bytes)
                        .ok_or_else(|| io::Error::other("Texture size overflow"))?;
                    if bytes >= max_texture_bytes {
                        findings.push(format!("{rel}: {} MiB RGBA8 base texture", bytes / 1048576));
                    }
                    textures.insert(rel, bytes);
                } else {
                    findings.push(format!("{rel}: invalid PNG header"))
                }
                continue;
            }
            let scene = matches!(ext, "tscn" | "unity" | "scn" | "prefab");
            let script = matches!(ext, "gd" | "cs" | "js" | "ts" | "mjs" | "tsx");
            let manifest = matches!(rel.as_str(), "package.json" | "Packages/manifest.json");
            if !scene && !script && !manifest {
                continue;
            }
            scenes += usize::from(scene);
            scripts += usize::from(script);
            if ext == "scn" {
                continue;
            }
            let meta = entry.metadata()?;
            let file_len = meta.len();
            if file_len > 4_000_000 {
                findings.push(format!("{rel}: skipped file over 4 MB"));
                continue;
            }
            if script {
                let mtime = meta
                    .modified()?
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_nanos());
                let cached = previous
                    .as_mut()
                    .and_then(|map| map.remove(&rel))
                    .filter(|old| mtime.is_some() && old.len == file_len && old.mtime == mtime);
                let facts = if let Some(old) = cached {
                    reused += 1;
                    old
                } else {
                    architecture::facts(&rel, &fs::read_to_string(&path)?, file_len, mtime)
                };
                files.insert(rel, facts);
                continue;
            }
            if !manifest && !matches!(ext, "tscn" | "unity" | "prefab") {
                continue;
            }
            let text = fs::read_to_string(&path)?;
            if manifest {
                let pkg: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
                    .map_err(io::Error::other)?;
                for key in ["dependencies", "devDependencies"] {
                    if let Some(map) = pkg[key].as_object() {
                        dependencies.extend(map.keys().cloned());
                    }
                }
            }

            if matches!(ext, "unity" | "prefab") {
                for (i, line) in text.lines().enumerate() {
                    if line.contains("type: 2") || line.contains("type: 3") {
                        if let Some(guid) = extract_unity_guid(line) {
                            unity_guid_refs.push((rel.clone(), i + 1, guid.to_ascii_lowercase()));
                        }
                    }
                }
            }

            if ext == "tscn" {
                for (i, line) in text.lines().enumerate() {
                    if !line.starts_with("[ext_resource ") {
                        continue;
                    }
                    if let Some((_, tail)) = line.split_once("path=\"res://") {
                        if let Some((resource, _)) = tail.split_once('"') {
                            if resource
                                .split('/')
                                .all(|s| !s.is_empty() && s != ".." && !s.contains(['\\', ':']))
                                && !root.join(resource).is_file()
                            {
                                findings.push(format!(
                                    "{rel}:{}: check missing resource res://{resource}",
                                    i + 1
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    for meta in meta_files {
        let target = meta.strip_suffix(".meta").unwrap();
        if !paths.contains(target) && !dirs.contains(target) {
            findings.push(format!("{meta}: orphaned Unity .meta without asset"));
        }
    }
    if !known_guids.is_empty() {
        for (scene_file, line, guid) in unity_guid_refs {
            if !known_guids.contains(&guid) {
                findings.push(format!(
                    "{scene_file}:{line}: check missing Unity asset GUID {guid}"
                ));
            }
        }
    }
    for (doc, line, asset) in promises {
        if !paths.contains(&asset) {
            findings.push(format!(
                "{doc}:{line}: required file missing or excluded: {asset}"
            ))
        }
    }
    let edges = architecture::review(&files, &cfg, &mut findings);
    if index && (previous_count != Some(files.len()) || reused != files.len()) {
        let mut serialized = Map::with_capacity(files.len());
        for (rel, facts) in &files {
            serialized.insert(rel.clone(), facts.to_value());
        }
        let temp = root.join(format!(".gda-stage-{}.tmp", std::process::id()));
        let file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        let mut out = BufWriter::new(file);
        serde_json::to_writer(&mut out, &json!({"schema":INDEX_SCHEMA,"files":serialized}))
            .map_err(io::Error::other)?;
        out.flush()?;
        drop(out);
        fs::rename(temp, cache)?;
    }
    findings.sort();
    Ok(
        json!({"script_edges":edges,"reused_scripts":reused,"png_rgba8_bytes":total,"png_files":textures.len(),"scripts":scripts,"scene_assets":scenes,"dependencies":dependencies,"findings":findings}),
    )
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let mut root = None;
    let (mut index, mut machine, mut markdown, mut strict) = (false, false, false, false);
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("Usage: gda analyze [ROOT] [--index] [--json|--markdown] [--strict]");
                return Ok(true);
            }
            Some("--index") => index = true,
            Some("--json") => machine = true,
            Some("--markdown") => markdown = true,
            Some("--strict") => strict = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => {
                return Err(
                    "Expected analyze [ROOT] [--index] [--json|--markdown] [--strict]".into(),
                )
            }
        }
    }
    if machine && markdown {
        return Err("Choose one output format".into());
    }
    let root = root.unwrap_or(Path::new("."));
    let result = analyze_project(root, index).map_err(|e| e.to_string())?;
    let finding_count = result["findings"].as_array().map_or(0, Vec::len);
    if machine {
        println!("{result}")
    } else {
        if markdown {
            println!("# GDA project review\n\n## Inventory\n")
        }
        println!(
            "- Local script edges: {} | Reused scripts: {} | PNGs: {} | Estimated RGBA8: {:.2} MiB",
            result["script_edges"],
            result["reused_scripts"],
            result["png_files"],
            result["png_rgba8_bytes"].as_u64().unwrap() as f64 / 1048576.
        );
        println!(
            "- Scripts: {} | Scene assets: {} | Direct packages: {}",
            result["scripts"], result["scene_assets"], result["dependencies"]
        );
        if markdown {
            println!(
                "\n## Review candidates ({finding_count})\n\nConfirm findings in the engine before changing gameplay. Trace cycles before extracting ports. Compare large textures with import settings. Reconcile missing paths with the design owner.\n"
            )
        }
        for finding in result["findings"].as_array().unwrap() {
            println!(
                "- REVIEW {}",
                finding.as_str().unwrap().replace(['\n', '\r', '\t'], " ")
            )
        }
    }
    Ok(!strict || finding_count == 0)
}

fn collect_scripts(root: &Path) -> io::Result<BTreeMap<String, ScriptFacts>> {
    let cfg = AnalyzeConfig::load(root)?;
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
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
                ) && !cfg.ignore_dirs.contains(name.as_ref())
                {
                    pending.push(path);
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("");
            if !matches!(ext, "gd" | "cs" | "js" | "ts" | "mjs" | "tsx") {
                continue;
            }
            let meta = entry.metadata()?;
            if meta.len() > 4_000_000 {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let facts = architecture::facts(&rel, &fs::read_to_string(&path)?, meta.len(), None);
            files.insert(rel, facts);
        }
    }
    Ok(files)
}

pub fn run_graph(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda graph [ROOT] [--mermaid|--dot|--json]";
    let mut root = None;
    let mut fmt = "mermaid";
    let mut fmt_set = false;
    for arg in args {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--mermaid") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "mermaid";
                fmt_set = true;
            }
            Some("--dot") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "dot";
                fmt_set = true;
            }
            Some("--json") => {
                if fmt_set {
                    return Err("Choose one output format".into());
                }
                fmt = "json";
                fmt_set = true;
            }
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let root = root
        .unwrap_or(Path::new("."))
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let cfg = AnalyzeConfig::load(&root).map_err(|e| e.to_string())?;
    let files = collect_scripts(&root).map_err(|e| e.to_string())?;
    let graph = architecture::build_graph(&files, &cfg.ts_aliases);
    let nodes: Vec<&String> = graph.keys().collect();
    let ids: BTreeMap<&str, String> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.as_str(), format!("n{i}")))
        .collect();
    match fmt {
        "json" => {
            let mut edges = Vec::new();
            for (src, targets) in &graph {
                for dst in targets {
                    edges.push(json!([src, dst]));
                }
            }
            println!("{}", json!({ "nodes": nodes, "edges": edges }));
        }
        "dot" => {
            println!("digraph GDA {{");
            for (src, id) in &ids {
                println!("  {id} [label=\"{}\"];", src.replace('"', "\\\""));
            }
            for (src, targets) in &graph {
                for dst in targets {
                    println!("  {} -> {};", ids[src.as_str()], ids[dst.as_str()]);
                }
            }
            println!("}}");
        }
        _ => {
            println!("flowchart LR");
            for (src, id) in &ids {
                println!("  {id}[\"{}\"]", src.replace('"', "'"));
            }
            for (src, targets) in &graph {
                for dst in targets {
                    println!("  {} --> {}", ids[src.as_str()], ids[dst.as_str()]);
                }
            }
        }
    }
    Ok(true)
}

pub fn run_watch(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda watch [ROOT] [--interval MS] [--once]";
    let mut root = None;
    let mut interval_ms = 1500u64;
    let mut once = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].to_str() {
            Some("-h" | "--help") => {
                println!("{usage}");
                return Ok(true);
            }
            Some("--once") => once = true,
            Some("--interval") => {
                i += 1;
                let ms: u64 = args
                    .get(i)
                    .and_then(|v| v.to_str())
                    .and_then(|s| s.parse().ok())
                    .filter(|&v| v >= 100)
                    .ok_or("Interval must be an integer >= 100 ms")?;
                interval_ms = ms;
            }
            _ if root.is_none() && !args[i].to_string_lossy().starts_with('-') => {
                root = Some(Path::new(&args[i]))
            }
            _ => return Err(usage.into()),
        }
        i += 1;
    }
    let root = root.unwrap_or(Path::new("."));
    let mut last_snapshot: Option<String> = None;
    loop {
        let data = analyze_project(root, true).map_err(|e| e.to_string())?;
        let findings = data["findings"].as_array().unwrap();
        let snapshot = json!({
            "scripts": data["scripts"],
            "edges": data["script_edges"],
            "findings": findings
        })
        .to_string();
        if last_snapshot.as_deref() != Some(snapshot.as_str()) {
            println!(
                "[gda watch] scripts={} edges={} reused={} findings={}",
                data["scripts"],
                data["script_edges"],
                data["reused_scripts"],
                findings.len()
            );
            for item in findings {
                println!("  REVIEW {}", item.as_str().unwrap_or(""));
            }
            last_snapshot = Some(snapshot);
        }
        if once {
            return Ok(findings.is_empty());
        }
        std::thread::sleep(std::time::Duration::from_millis(interval_ms));
    }
}
