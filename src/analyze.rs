use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, io, path::Path};

fn scan(root: &Path) -> io::Result<Value> {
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
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("");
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
            if script && text.lines().count() > 500 {
                findings.push(format!(
                    "{rel}: {} lines, review responsibilities",
                    text.lines().count()
                ))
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
    findings.sort();
    Ok(
        json!({"scripts":scripts,"scene_assets":scenes,"dependencies":dependencies,"findings":findings}),
    )
}
pub fn run(root: &Path, machine: bool) -> Result<bool, String> {
    let result = root
        .canonicalize()
        .and_then(|path| scan(&path))
        .map_err(|e| e.to_string())?;
    if machine {
        println!("{result}")
    } else {
        println!(
            "Scripts: {} | Scene assets: {} | Direct packages: {}",
            result["scripts"], result["scene_assets"], result["dependencies"]
        );
        for finding in result["findings"].as_array().unwrap() {
            println!("REVIEW {}", finding.as_str().unwrap())
        }
    }
    Ok(true)
}
