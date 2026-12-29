use crate::architecture;
use serde_json::{json, Value};
use std::{collections::BTreeMap, ffi::OsString, io::Write, time::SystemTime};
use std::{collections::BTreeSet, fs, io, path::Path};

fn scan(root: &Path, index: bool) -> io::Result<Value> {
    let cache = root.join(".gda-index-rc6.json");
    let previous: Value = if index && cache.try_exists()? {
        if cache.symlink_metadata()?.is_symlink() || !cache.is_file() {
            return Err(io::Error::other("Invalid index path"));
        }
        let data: Value = serde_json::from_slice(&fs::read(&cache)?).map_err(io::Error::other)?;
        if data["schema"] != "gda-rc6" {
            return Err(io::Error::other("Unexpected index format"));
        }
        data
    } else {
        Value::Null
    };
    let mut files = BTreeMap::new();
    let mut reused = 0;
    let mut textures = BTreeMap::new();
    let mut total = 0u64;
    let mut paths = BTreeSet::new();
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
                ) && path.canonicalize()?.starts_with(root)
                {
                    pending.push(path)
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
            if ext.eq_ignore_ascii_case("png") {
                if let Some(bytes) = architecture::png(&path)? {
                    total = total
                        .checked_add(bytes)
                        .ok_or_else(|| io::Error::other("Texture size overflow"))?;
                    if bytes >= 16 * 1024 * 1024 {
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
            if entry.metadata()?.len() > 4_000_000 {
                findings.push(format!("{rel}: skipped file over 4 MB"));
                continue;
            }
            if script {
                let meta = entry.metadata()?;
                let modified = meta
                    .modified()?
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_nanos().to_string());
                let stamp = json!([meta.len(), modified]);
                let old = &previous["files"][&rel];
                let mut facts = if index
                    && modified.is_some()
                    && old["stamp"] == stamp
                    && old["imports"].is_array()
                {
                    reused += 1;
                    old.clone()
                } else {
                    architecture::facts(&rel, &fs::read_to_string(&path)?)
                };
                facts["stamp"] = stamp;
                files.insert(rel, facts);
                continue;
            }
            if !manifest && ext != "tscn" {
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
    for (doc, line, asset) in promises {
        if !paths.contains(&asset) {
            findings.push(format!(
                "{doc}:{line}: required file missing or excluded: {asset}"
            ))
        }
    }
    let edges = architecture::review(&files, &mut findings);
    if index {
        let temp = root.join(format!(".gda-stage-{}.tmp", std::process::id()));
        let mut out = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        serde_json::to_writer(&mut out, &json!({"schema":"gda-rc6","files":files}))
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
    let (mut index, mut machine, mut markdown) = (false, false, false);
    for arg in args {
        match arg.to_str() {
            Some("--index") => index = true,
            Some("--json") => machine = true,
            Some("--markdown") => markdown = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err("Expected analyze [ROOT] [--index] [--json|--markdown]".into()),
        }
    }
    if machine && markdown {
        return Err("Choose one output format".into());
    }
    let root = root.unwrap_or(Path::new("."));
    if !root.is_dir() {
        return Err("Expected a game directory".into());
    }
    let result = root
        .canonicalize()
        .and_then(|path| scan(&path, index))
        .map_err(|e| e.to_string())?;
    if machine {
        println!("{result}")
    } else {
        if markdown {
            println!("# GDA project review\n\n    Inventory")
        }
        println!("    Local script edges: {} | Reused scripts: {} | PNGs: {} | Estimated RGBA8: {:.2} MiB",result["script_edges"],result["reused_scripts"],result["png_files"],result["png_rgba8_bytes"].as_u64().unwrap() as f64/1048576.);
        println!(
            "    Scripts: {} | Scene assets: {} | Direct packages: {}",
            result["scripts"], result["scene_assets"], result["dependencies"]
        );
        if markdown {
            println!("\n## Review candidates ({})\n\nConfirm findings in the engine before changing gameplay. Trace cycles before extracting ports. Compare large textures with import settings. Reconcile missing paths with the design owner.\n",result["findings"].as_array().unwrap().len())
        }
        for finding in result["findings"].as_array().unwrap() {
            println!(
                "    REVIEW {}",
                finding.as_str().unwrap().replace(['\n', '\r', '\t'], " ")
            )
        }
    }
    Ok(true)
}
