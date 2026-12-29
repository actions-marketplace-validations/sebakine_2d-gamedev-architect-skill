//! Read-only PNG audit. Keep pixel decoding out of the fast architecture scan.
use crate::{analyze, architecture};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    fs::{self, File},
    io::{self, BufReader, Seek},
    path::{Path, PathBuf},
};

const MIB: u64 = 1 << 20;
const MAX_BYTES: u64 = 256 * MIB;

#[derive(Default)]
struct Profile {
    require_transparency: bool,
    power_of_two: bool,
    multiple_of: u32,
}

struct Policy {
    decode: u64,
    texture: Option<u64>,
    total: Option<u64>,
    ignore: BTreeSet<String>,
    profiles: BTreeMap<String, Profile>,
}

fn number(v: &Value, key: &str, max: u64) -> Result<Option<u64>, String> {
    v.get(key)
        .map(|n| {
            n.as_u64()
                .filter(|n| (1..=max).contains(n))
                .ok_or_else(|| format!("{key} must be an integer from 1 to {max}"))
        })
        .transpose()
}

fn validate_keys(v: &Value, allowed: &[&str]) -> Result<(), String> {
    for key in v
        .as_object()
        .ok_or("Expected an asset configuration object")?
        .keys()
    {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("Unknown asset option: {key}"));
        }
    }
    Ok(())
}

impl Policy {
    fn load(root: &Path) -> Result<Self, String> {
        let data = architecture::project_config(root).map_err(|e| e.to_string())?;
        if !data.is_object() {
            return Err("Expected .gdarc.json object".into());
        }
        let empty = json!({});
        let assets = data.get("assets").unwrap_or(&empty);
        validate_keys(assets, &["max_decode_bytes", "max_total_mib", "profiles"])?;
        let mut ignore = BTreeSet::new();
        if let Some(arr) = data.get("ignore_dirs") {
            for item in arr.as_array().ok_or("ignore_dirs must be an array")? {
                ignore.insert(
                    item.as_str()
                        .filter(|s| !s.is_empty())
                        .ok_or("Invalid ignore_dirs entry")?
                        .to_owned(),
                );
            }
        }
        let mut profiles = BTreeMap::new();
        for (dir, rule) in assets
            .get("profiles")
            .unwrap_or(&empty)
            .as_object()
            .ok_or("profiles must be an object")?
        {
            if dir != "."
                && (dir.contains(['\\', ':'])
                    || dir.split('/').any(|p| matches!(p, "" | "." | "..")))
            {
                return Err(format!("Invalid profile directory: {dir}"));
            }
            validate_keys(
                rule,
                &["require_transparency", "power_of_two", "multiple_of"],
            )?;
            let flag = |key: &str| {
                rule.get(key).map_or(Ok(false), |v| {
                    v.as_bool().ok_or_else(|| format!("{key} must be boolean"))
                })
            };
            profiles.insert(
                dir.clone(),
                Profile {
                    require_transparency: flag("require_transparency")?,
                    power_of_two: flag("power_of_two")?,
                    multiple_of: number(rule, "multiple_of", 65536)?.unwrap_or(1) as u32,
                },
            );
        }
        Ok(Self {
            decode: number(assets, "max_decode_bytes", MAX_BYTES)?.unwrap_or(64 * MIB),
            texture: number(&data, "max_texture_mib", u64::MAX / MIB)?.map(|n| n * MIB),
            total: number(assets, "max_total_mib", u64::MAX / MIB)?.map(|n| n * MIB),
            ignore,
            profiles,
        })
    }
    fn profile(&self, file: &str) -> Option<&Profile> {
        let mut path = file;
        while let Some((dir, _)) = path.rsplit_once('/') {
            if let Some(p) = self.profiles.get(dir) {
                return Some(p);
            }
            path = dir;
        }
        self.profiles.get(".")
    }
}

struct Image {
    width: u32,
    height: u32,
    channel: bool,
    trns: bool,
    transparent: u64,
    partial: u64,
}

enum Failure {
    Invalid(String),
    Limit(&'static str),
    Animated,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Invalid(error.to_string())
    }
}

impl From<png::DecodingError> for Failure {
    fn from(error: png::DecodingError) -> Self {
        match error {
            png::DecodingError::LimitsExceeded => {
                Self::Limit("PNG decoder allocation limit exceeded")
            }
            other => Self::Invalid(format!("PNG decode: {other}")),
        }
    }
}

fn decode(path: &Path, limit: u64) -> Result<Image, Failure> {
    let mut file = File::open(path)?;
    if file.metadata()?.len() > MAX_BYTES {
        return Err(Failure::Limit("PNG input exceeds 256 MiB"));
    }
    let (width, height) = architecture::png_header(&mut file)?
        .ok_or_else(|| Failure::Invalid("Invalid PNG header".into()))?;
    let base = architecture::rgba8_bytes(width, height);
    if base > limit || width > 65536 || height > 65536 {
        return Err(Failure::Limit("PNG exceeds decode or dimension limit"));
    }
    file.rewind()?;
    let mut opts = png::DecodeOptions::default();
    opts.set_ignore_text_chunk(true);
    opts.set_ignore_iccp_chunk(true);
    opts.set_ignore_checksums(false);
    opts.set_skip_ancillary_crc_failures(false);
    let mut decoder = png::Decoder::new_with_options(BufReader::new(file), opts);
    decoder.set_limits(png::Limits {
        bytes: 16 * 1024 * 1024,
    });
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info()?;
    let info = reader.info();
    if (info.width, info.height) != (width, height) {
        return Err(Failure::Invalid("PNG header changed".into()));
    }
    if info.animation_control.is_some() {
        return Err(Failure::Animated);
    }
    if reader
        .output_buffer_size()
        .is_none_or(|size| size as u64 > limit)
    {
        return Err(Failure::Limit("Expanded pixels exceed decode limit"));
    }
    let alpha = |color| matches!(color, png::ColorType::Rgba | png::ColorType::GrayscaleAlpha);
    let mut image = Image {
        width,
        height,
        channel: alpha(info.color_type),
        trns: info.trns.is_some(),
        transparent: 0,
        partial: 0,
    };
    let (color, depth) = reader.output_color_type();
    let unit = if depth == png::BitDepth::Sixteen {
        2
    } else {
        1
    };
    let stride = color.samples() * unit;
    let mut pixels = 0u64;
    // Adam7 yields pass rows. Count each sample once, independent of raster order.
    while let Some(row) = reader.next_row()? {
        pixels += (row.data().len() / stride) as u64;
        if alpha(color) {
            for pixel in row.data().chunks_exact(stride) {
                let a = &pixel[stride - unit..];
                if a.iter().all(|&v| v == 0) {
                    image.transparent += 1
                } else if a.iter().any(|&v| v != 255) {
                    image.partial += 1
                }
            }
        }
    }
    reader.finish()?;
    if pixels != base / 4 {
        return Err(Failure::Invalid("Incomplete PNG pixel data".into()));
    }
    Ok(image)
}

// Keep output deterministic and do not follow directory redirects.
fn files(
    root: &Path,
    policy: &Policy,
    skipped_links: &mut usize,
) -> io::Result<BTreeMap<String, PathBuf>> {
    let mut stack = vec![(root.to_owned(), 0)];
    let mut paths = BTreeMap::new();
    let mut visited = 0;
    while let Some((dir, depth)) = stack.pop() {
        if depth > analyze::MAX_DEPTH {
            return Err(io::Error::other("Asset scan depth exceeded"));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if entry.metadata()?.file_attributes() & 0x400 != 0 {
                    *skipped_links += 1;
                    continue;
                }
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_symlink() {
                *skipped_links += 1;
                continue;
            }
            if name.starts_with('.') {
                continue;
            }
            if kind.is_dir()
                && (analyze::excluded_dir(&name) || policy.ignore.contains(name.as_ref()))
            {
                continue;
            }
            visited += 1;
            if visited > analyze::MAX_FILES {
                return Err(io::Error::other("Asset scan entry limit exceeded"));
            }
            let path = entry.path();
            if kind.is_dir() {
                stack.push((path, depth + 1))
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("png"))
            {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .ok_or(io::Error::other("Non-UTF8 PNG path"))?
                    .replace(std::path::MAIN_SEPARATOR, "/");
                paths.insert(rel, path);
            }
        }
    }
    Ok(paths)
}

fn scan(root: &Path, strict: bool) -> Result<Value, String> {
    let policy = Policy::load(root)?;
    let mut skipped_links = 0;
    let paths = files(root, &policy, &mut skipped_links).map_err(|e| e.to_string())?;
    let mut findings = Vec::new();
    let mut images = Vec::new();
    let mut total = 0u64;
    let mut add = |id: u8, severity: &str, file: &str, message: &str| {
        findings.push(json!({"rule":format!("GDA-ASSET-{id:03}"),"severity":severity,"file":file,"message":message}));
    };
    for (file, path) in &paths {
        let img = match decode(path, policy.decode) {
            Ok(image) => image,
            Err(error) => {
                match error {
                    Failure::Invalid(message) => add(1, "error", file, &message),
                    Failure::Limit(message) => add(11, "error", file, message),
                    Failure::Animated => add(
                        12,
                        "error",
                        file,
                        "Animated PNG is outside static PNG coverage",
                    ),
                }
                continue;
            }
        };
        let (w, h) = (img.width, img.height);
        let bytes = architecture::rgba8_bytes(w, h);
        total += bytes;
        let visible_alpha = img.transparent + img.partial > 0;
        if let Some(limit) = policy.texture.filter(|&n| bytes > n) {
            add(
                2,
                "error",
                file,
                &format!("{bytes} RGBA8 bytes exceed {limit}"),
            );
        }
        if let Some(p) = policy.profile(file) {
            if p.require_transparency && !visible_alpha {
                add(
                    3,
                    "error",
                    file,
                    "Profile requires at least one non-opaque pixel",
                )
            }
            if (p.power_of_two && (!w.is_power_of_two() || !h.is_power_of_two()))
                || w % p.multiple_of != 0
                || h % p.multiple_of != 0
            {
                add(
                    7,
                    "warning",
                    file,
                    &format!(
                        "{w}x{h} violates profile (multiple_of={}, power_of_two={})",
                        p.multiple_of, p.power_of_two
                    ),
                )
            }
        }
        if img.channel && !visible_alpha {
            add(4, "info", file, "Alpha channel is entirely opaque")
        }
        if img.transparent == bytes / 4 {
            add(9, "info", file, "All pixels are transparent")
        }
        images.push(json!({"file":file,"width":w,"height":h,"rgba8_bytes":bytes,
            "alpha_channel":img.channel,"trns":img.trns,"has_transparency":visible_alpha,
            "transparent_pixels":img.transparent,"partial_pixels":img.partial}));
    }
    if let Some(limit) = policy.total.filter(|&n| total > n) {
        add(
            10,
            "error",
            ".gdarc.json",
            &format!("{total} decoded RGBA8 bytes exceed project budget of {limit}"),
        );
    }
    let errors = findings.iter().filter(|f| f["severity"] == "error").count();
    let warnings = findings
        .iter()
        .filter(|f| f["severity"] == "warning")
        .count();
    let ok = errors == 0 && (!strict || warnings == 0);
    Ok(
        json!({"ok":ok,"strict":strict,"skipped_links":skipped_links,"png_files":paths.len(),"decoded":images.len(),
        "png_rgba8_bytes":total,"images":images,"findings":findings,"errors":errors,"warnings":warnings}),
    )
}

fn uri(path: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::new();
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            encoded.push(b as char)
        } else {
            write!(encoded, "%{b:02X}").unwrap()
        }
    }
    encoded
}

fn sarif(report: &Value) -> Value {
    let results:Vec<_>=report["findings"].as_array().unwrap().iter().map(|f|{
        let level=if f["severity"]=="info" { "note" }else{f["severity"].as_str().unwrap()};
        json!({"ruleId":f["rule"],"level":level,"message":{"text":f["message"]},
            "locations":[{"physicalLocation":{"artifactLocation":{"uri":uri(f["file"].as_str().unwrap())}}}]})
    }).collect();
    json!({"$schema":"https://json.schemastore.org/sarif-2.1.0.json","version":"2.1.0",
        "runs":[{"tool":{"driver":{"name":"GDA","version":env!("CARGO_PKG_VERSION")}},
        "results":results,"properties":{"pngFiles":report["png_files"],"decoded":report["decoded"],"skippedLinks":report["skipped_links"],"ok":report["ok"]}}]})
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage = "Usage: gda assets [ROOT] [--json|--sarif] [--strict]";
    let mut root = None;
    let mut output = None;
    let mut strict = false;
    for arg in args {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{usage}");
                return Ok(true);
            }
            Some(mode @ ("--json" | "--sarif")) if output.is_none() => output = Some(mode),
            Some("--strict") if !strict => strict = true,
            _ if root.is_none() && !arg.to_string_lossy().starts_with('-') => {
                root = Some(Path::new(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let report = scan(root.unwrap_or(Path::new(".")), strict)?;
    match output {
        Some("--json") => println!("{report}"),
        Some("--sarif") => println!("{}", sarif(&report)),
        _ => {
            println!(
                "gda assets: decoded={}/{} RGBA8={} bytes errors={} warnings={}",
                report["decoded"],
                report["png_files"],
                report["png_rgba8_bytes"],
                report["errors"],
                report["warnings"]
            );
            if report["skipped_links"] != 0 {
                println!(
                    "Skipped links or reparse points: {}",
                    report["skipped_links"]
                );
            }
            for f in report["findings"].as_array().unwrap() {
                println!(
                    "  [{}] {} {}: {}",
                    f["severity"].as_str().unwrap(),
                    f["rule"].as_str().unwrap(),
                    f["file"].as_str().unwrap(),
                    f["message"].as_str().unwrap()
                );
            }
        }
    }
    Ok(report["ok"] == true)
}
