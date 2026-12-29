use std::{
    collections::BTreeMap,
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};
include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
const NAME: &str = "2d-gamedev-architect-skill";

pub fn bundled_text(rel: &str) -> Option<&'static str> {
    BUNDLE
        .iter()
        .find(|(path, _)| *path == rel)
        .and_then(|(_, bytes)| std::str::from_utf8(bytes).ok())
}

pub fn bundled_paths() -> impl Iterator<Item = &'static str> {
    BUNDLE.iter().map(|(path, _)| *path)
}

fn hosts() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!("../adapters/hosts.json")).unwrap()
}

pub fn discover(root: &Path) {
    for (host, folder) in hosts() {
        let bin = if host == "antigravity" { "agy" } else { &host };
        let cli = host != "generic"
            && env::var_os("PATH").is_some_and(|path| {
                env::split_paths(&path).any(|dir| {
                    let file = dir.join(bin);
                    file.is_file()
                        || (cfg!(windows)
                            && ["exe", "cmd", "bat", "ps1"]
                                .iter()
                                .any(|ext| file.with_extension(ext).is_file()))
                })
            });
        println!(
            "{host}: cli_on_path={cli} skills_dir={} gda={}",
            root.join(&folder).is_dir(),
            root.join(folder).join(NAME).join("SKILL.md").is_file()
        );
    }
}

fn safe_dir(root: &Path, rel: &str, create: bool) -> io::Result<PathBuf> {
    let mut dir = root.to_owned();
    for part in rel.split('/') {
        dir.push(part);
        if let Ok(meta) = dir.symlink_metadata() {
            if !meta.is_dir() || meta.is_symlink() || dir.canonicalize()? != dir {
                return Err(io::Error::other(format!(
                    "Refusing redirected path {}",
                    dir.display()
                )));
            }
        } else if create {
            fs::create_dir(&dir)?;
        }
    }
    Ok(dir)
}

fn apply(action: &str, root: &Path, folder: &str, dry: bool) -> io::Result<()> {
    let root = root.canonicalize()?;
    let target = format!("{folder}/{NAME}");
    let dest = safe_dir(&root, &target, false)?;
    let exists = dest.try_exists()?;
    if exists {
        let marker = dest.join("SKILL.md");
        if marker.symlink_metadata()?.is_symlink()
            || !marker.is_file()
            || !fs::read_to_string(marker)?
                .lines()
                .take(6)
                .any(|l| l == "name: 2d-gamedev-architect-skill")
        {
            return Err(io::Error::other("Unrecognized skill. No changes made."));
        }
        if action != "uninstall"
            && BUNDLE.iter().all(|(name, data)| {
                let file = dest.join(name);
                file.canonicalize().is_ok_and(|p| p == file)
                    && fs::read(file).is_ok_and(|b| b == *data)
            })
        {
            println!("Already installed: {}", dest.display());
            return Ok(());
        }
        if action == "install" {
            return Err(io::Error::other(
                "Installation differs. Use update to back up and replace it.",
            ));
        }
    } else if action != "install" {
        return Err(io::Error::other("GDA is not installed here"));
    }
    println!("{action}: {}", dest.display());
    if dry {
        println!("Preview only. Existing installations are moved to .gda-backups.");
        return Ok(());
    }
    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let stage = root.join(format!(".gda-stage-{id}"));
    if action != "uninstall" {
        safe_dir(&root, folder, true)?;
        fs::create_dir(&stage)?;
        let staged = (|| -> io::Result<()> {
            for (name, data) in BUNDLE {
                let file = stage.join(name);
                fs::create_dir_all(file.parent().unwrap())?;
                fs::write(file, data)?;
            }
            Ok(())
        })();
        if let Err(err) = staged {
            let _ = fs::remove_dir_all(&stage);
            return Err(err);
        }
    }
    let backup = root.join(".gda-backups").join(format!("{NAME}-{id}"));
    if exists {
        safe_dir(&root, ".gda-backups", true)?;
        if let Err(err) = crate::architecture::rename_with_retry(&dest, &backup) {
            if action != "uninstall" {
                let _ = fs::remove_dir_all(&stage);
            }
            return Err(err);
        }
        println!("Backup: {}", backup.display());
    }
    if action != "uninstall" {
        if let Err(e) = crate::architecture::rename_with_retry(&stage, &dest) {
            let _ = fs::remove_dir_all(&stage);
            if exists {
                crate::architecture::rename_with_retry(&backup, &dest)?;
            }
            return Err(e);
        }
    }
    Ok(())
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let mut root = PathBuf::from(".");
    let mut host = None;
    let mut dry = false;
    let mut iter = args[1..].iter();
    while let Some(opt) = iter.next() {
        match opt.to_str() {
            Some("--root") => root = PathBuf::from(iter.next().ok_or("Missing root")?),
            Some("--host") => host = iter.next().and_then(|v| v.to_str()),
            Some("--dry-run") => dry = true,
            _ => return Err("Expected --host NAME [--root DIR] [--dry-run]".into()),
        }
    }
    if !root.is_dir() {
        return Err("Choose an existing game directory".into());
    }
    if args[0] == "hosts" {
        discover(&root);
        return Ok(true);
    }
    let map = hosts();
    let folder = map
        .get(host.ok_or("Specify --host. Run gda hosts to see choices.")?)
        .ok_or("Unknown host")?;
    if folder == ".agents/skills" {
        println!("Shared by Codex and Antigravity.")
    }
    apply(args[0].to_str().unwrap(), &root, folder, dry).map_err(|e| e.to_string())?;
    Ok(true)
}
