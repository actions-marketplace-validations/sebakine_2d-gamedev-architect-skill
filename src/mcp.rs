use crate::{analyze, install, project, report, slop, state};
use serde_json::{json, Value};
use std::{
    ffi::OsString,
    io::{self, BufRead, Write},
    path::Path,
};

fn tool_definitions() -> Value {
    json!([
        {
            "name": "gda_next",
            "description": "Recommend the next GDA phase from project markers, docs/STATE.md, and design prerequisites.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" },
                    "phase": { "type": "string", "description": "Optional requested route such as /prototype or /review" }
                }
            }
        },
        {
            "name": "gda_doctor",
            "description": "Inspect engine markers and validate docs/STATE.md without mutating files.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" },
                    "validate": { "type": "boolean", "description": "Require docs/STATE.md to exist (default false)" }
                }
            }
        },
        {
            "name": "gda_read_state",
            "description": "Read and validate the game's docs/STATE.md as structured JSON.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" }
                }
            }
        },
        {
            "name": "gda_update_state",
            "description": "Atomically update key=value entries in docs/STATE.md while enforcing the 30-line limit, valid Phase/Engine, and Locked keys.",
            "inputSchema": {
                "type": "object",
                "required": ["updates"],
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" },
                    "updates": {
                        "type": "object",
                        "additionalProperties": { "type": "string" },
                        "description": "Key-value pairs to update in docs/STATE.md"
                    },
                    "unlock": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Optional locked keys explicitly authorized to modify"
                    }
                }
            }
        },
        {
            "name": "gda_analyze",
            "description": "Analyze scripts, dependency cycles, God Object markers, Godot/Unity assets, PNG memory, and GDA-Requires links.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" },
                    "index": { "type": "boolean", "description": "Use .gda-index.json incremental cache (default false)" }
                }
            }
        },
        {
            "name": "gda_report",
            "description": "Consolidate one or more GDA JSON review evidence files for a single revision.",
            "inputSchema": {
                "type": "object",
                "required": ["files"],
                "properties": {
                    "files": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Paths to reviewer JSON files"
                    }
                }
            }
        },
        {
            "name": "gda_slop",
            "description": "Detect deterministic GameDev AI-slop anti-patterns (legacy Godot 3 APIs, mixed Unity input, hot-loop Find/logs, frame-rate dependent motion, pixel-art blur).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "root": { "type": "string", "description": "Game project root directory (default '.')" }
                }
            }
        }
    ])
}

fn resource_list() -> Value {
    let mut resources = vec![
        json!({
            "uri": "gda://skill",
            "name": "GDA Router (SKILL.md)",
            "description": "Core single-phase routing protocol for GameDev Architect",
            "mimeType": "text/markdown"
        }),
        json!({
            "uri": "gda://routes",
            "name": "GDA Route Index (routes.json)",
            "description": "Mapping of all 29 GDA routes to their module files",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "gda://state",
            "name": "Active Game State (docs/STATE.md)",
            "description": "Validated JSON view of docs/STATE.md in the current working directory",
            "mimeType": "application/json"
        }),
    ];
    for (route, path) in project::routes() {
        let slug = route.trim_start_matches('/');
        resources.push(json!({
            "uri": format!("gda://module/{slug}"),
            "name": format!("Phase {route}"),
            "description": format!("GDA phase module ({path})"),
            "mimeType": "text/markdown"
        }));
    }
    for path in install::bundled_paths() {
        if let Some(slug) = path
            .strip_prefix("engines/")
            .and_then(|s| s.strip_suffix("/GUIDE.md"))
        {
            resources.push(json!({
                "uri": format!("gda://engine/{slug}"),
                "name": format!("Engine guide: {slug}"),
                "description": format!("GDA 2D engine guide for {slug}"),
                "mimeType": "text/markdown"
            }));
        } else if let Some(slug) = path
            .strip_prefix("genres/")
            .and_then(|s| s.strip_suffix("/GUIDE.md"))
        {
            resources.push(json!({
                "uri": format!("gda://genre/{slug}"),
                "name": format!("Genre guide: {slug}"),
                "description": format!("GDA 2D genre guide for {slug}"),
                "mimeType": "text/markdown"
            }));
        } else if let Some(slug) = path
            .strip_prefix("agents/")
            .and_then(|s| s.strip_suffix(".md"))
        {
            resources.push(json!({
                "uri": format!("gda://agent/{slug}"),
                "name": format!("Specialist role: {slug}"),
                "description": format!("GDA specialist review profile for {slug}"),
                "mimeType": "text/markdown"
            }));
        }
    }
    Value::Array(resources)
}

fn resource_templates() -> Value {
    json!([
        {
            "uriTemplate": "gda://module/{phase}",
            "name": "GDA Phase Module",
            "description": "Load a single GDA phase module by route name (e.g. pitch, arch, qa)",
            "mimeType": "text/markdown"
        },
        {
            "uriTemplate": "gda://engine/{engine}",
            "name": "GDA Engine Guide",
            "description": "Load an engine guide (godot, unity, phaser, kaplay)",
            "mimeType": "text/markdown"
        },
        {
            "uriTemplate": "gda://genre/{genre}",
            "name": "GDA Genre Guide",
            "description": "Load a 2D genre guide (e.g. platformer, roguelike, metroidvania)",
            "mimeType": "text/markdown"
        },
        {
            "uriTemplate": "gda://agent/{role}",
            "name": "GDA Specialist Profile",
            "description": "Load a specialist review role (e.g. qa-engineer, gameplay-engineer)",
            "mimeType": "text/markdown"
        }
    ])
}

fn read_resource(uri: &str) -> Result<Value, String> {
    let (mime, text) = match uri {
        "gda://skill" => (
            "text/markdown",
            install::bundled_text("SKILL.md")
                .ok_or("Bundled SKILL.md not found")?
                .to_owned(),
        ),
        "gda://routes" => (
            "application/json",
            install::bundled_text("routes.json")
                .ok_or("Bundled routes.json not found")?
                .to_owned(),
        ),
        "gda://state" => {
            let text = match state::read_state_json(Path::new(".")) {
                Ok(v) => v.to_string(),
                Err(msg) => json!({ "initialized": false, "message": msg }).to_string(),
            };
            ("application/json", text)
        }
        _ if uri.starts_with("gda://module/") => {
            let slug = uri.strip_prefix("gda://module/").unwrap();
            let route = format!("/{slug}");
            let routes = project::routes();
            let rel = routes
                .get(&route)
                .ok_or_else(|| format!("Unknown phase module: {slug}"))?;
            let body = install::bundled_text(rel)
                .ok_or_else(|| format!("Bundled module missing: {rel}"))?;
            ("text/markdown", body.to_owned())
        }
        _ if uri.starts_with("gda://engine/") => {
            let slug = uri.strip_prefix("gda://engine/").unwrap();
            let rel = format!("engines/{slug}/GUIDE.md");
            let body = install::bundled_text(&rel)
                .ok_or_else(|| format!("Unknown engine guide: {slug}"))?;
            ("text/markdown", body.to_owned())
        }
        _ if uri.starts_with("gda://genre/") => {
            let slug = uri.strip_prefix("gda://genre/").unwrap();
            let rel = format!("genres/{slug}/GUIDE.md");
            let body = install::bundled_text(&rel)
                .ok_or_else(|| format!("Unknown genre guide: {slug}"))?;
            ("text/markdown", body.to_owned())
        }
        _ if uri.starts_with("gda://agent/") => {
            let slug = uri.strip_prefix("gda://agent/").unwrap();
            let rel = format!("agents/{slug}.md");
            let body = install::bundled_text(&rel)
                .ok_or_else(|| format!("Unknown specialist role: {slug}"))?;
            ("text/markdown", body.to_owned())
        }
        _ => return Err(format!("Unknown resource URI: {uri}")),
    };
    Ok(json!({
        "contents": [{
            "uri": uri,
            "mimeType": mime,
            "text": text
        }]
    }))
}

fn prompt_list() -> Value {
    let prompts: Vec<Value> = project::routes()
        .into_iter()
        .map(|(route, path)| {
            let slug = route.trim_start_matches('/');
            let heading = install::bundled_text(&path)
                .and_then(|t| t.lines().next())
                .unwrap_or(&route)
                .trim_start_matches('#')
                .trim();
            json!({
                "name": slug,
                "description": format!("Run GDA phase {route}: {heading}"),
                "arguments": [
                    {
                        "name": "goal",
                        "description": "Concrete player or engineering goal for this session",
                        "required": false
                    },
                    {
                        "name": "root",
                        "description": "Optional game project directory (default '.')",
                        "required": false
                    }
                ]
            })
        })
        .collect();
    Value::Array(prompts)
}

fn get_prompt(name: &str, args: &Value) -> Result<Value, String> {
    let route = if name.starts_with('/') {
        name.to_owned()
    } else {
        format!("/{name}")
    };
    let routes = project::routes();
    let rel = routes
        .get(&route)
        .ok_or_else(|| format!("Unknown GDA prompt: {name}"))?;
    let module =
        install::bundled_text(rel).ok_or_else(|| format!("Bundled module missing: {rel}"))?;
    let root = args.get("root").and_then(Value::as_str).unwrap_or(".");
    let goal = args
        .get("goal")
        .and_then(Value::as_str)
        .unwrap_or("Follow the active phase protocol and report the next step.");
    let state_block = match state::read_state_json(Path::new(root)) {
        Ok(s) => format!("Current docs/STATE.md:\n```json\n{s}\n```"),
        Err(msg) => format!("Current docs/STATE.md: unavailable ({msg})"),
    };
    let text = format!(
        "Execute ONLY GDA phase `{route}` ({rel}). Do not load any second phase module in this context.\n\n{state_block}\n\n## Phase Module\n\n{module}\n\n## User Goal\n\n{goal}"
    );
    Ok(json!({
        "description": format!("Single-phase GDA prompt for {route}"),
        "messages": [{
            "role": "user",
            "content": {
                "type": "text",
                "text": text
            }
        }]
    }))
}

fn call_tool(name: &str, args: &Value) -> Result<Value, String> {
    let root_str = args.get("root").and_then(Value::as_str).unwrap_or(".");
    let root = Path::new(root_str);
    match name {
        "gda_next" => {
            let phase = args.get("phase").and_then(Value::as_str);
            project::next_data(root, phase)
        }
        "gda_doctor" => {
            let validate = args
                .get("validate")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let (_, data) = project::inspect_data(root, validate)?;
            Ok(data)
        }
        "gda_read_state" => state::read_state_json(root),
        "gda_update_state" => {
            let obj = args
                .get("updates")
                .and_then(Value::as_object)
                .ok_or("Missing updates object")?;
            let updates: Vec<(String, String)> = obj
                .iter()
                .map(|(k, v)| {
                    v.as_str()
                        .map(|s| (k.clone(), s.to_owned()))
                        .ok_or_else(|| format!("Value for {k} must be a string"))
                })
                .collect::<Result<_, _>>()?;
            let unlock: Vec<String> = args
                .get("unlock")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            state::update_state_json(root, &updates, &unlock)
        }
        "gda_analyze" => {
            let index = args.get("index").and_then(Value::as_bool).unwrap_or(false);
            analyze::analyze_project(root, index).map_err(|e| e.to_string())
        }
        "gda_report" => {
            let files: Vec<String> = args
                .get("files")
                .and_then(Value::as_array)
                .ok_or("Missing files array")?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| "File path must be a string".to_owned())
                })
                .collect::<Result<_, _>>()?;
            report::merge_files(&files)
        }
        "gda_slop" => slop::scan_slop(root).map_err(|e| e.to_string()),
        _ => Err(format!("Unknown tool: {name}")),
    }
}

fn handle_request(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    if id.is_none() && method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap_or(Value::Null);
    let response = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {},
                    "resources": {},
                    "prompts": {}
                },
                "serverInfo": {
                    "name": "gda",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": tool_definitions() }
        }),
        "tools/call" => {
            let params = req.get("params").unwrap_or(&Value::Null);
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").unwrap_or(&Value::Null);
            match call_tool(name, args) {
                Ok(data) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": data.to_string() }],
                        "isError": false
                    }
                }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": msg }],
                        "isError": true
                    }
                }),
            }
        }
        "resources/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "resources": resource_list() }
        }),
        "resources/templates/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "resourceTemplates": resource_templates() }
        }),
        "resources/read" => {
            let uri = req
                .get("params")
                .and_then(|p| p.get("uri"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match read_resource(uri) {
                Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32602, "message": msg }
                }),
            }
        }
        "prompts/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "prompts": prompt_list() }
        }),
        "prompts/get" => {
            let params = req.get("params").unwrap_or(&Value::Null);
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").unwrap_or(&Value::Null);
            match get_prompt(name, args) {
                Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32602, "message": msg }
                }),
            }
        }
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        }),
    };
    Some(response)
}

fn print_config(host: &str) -> Result<bool, String> {
    match host {
        "claude" | "cursor" | "antigravity" | "generic" => {
            let cfg = json!({
                "mcpServers": {
                    "gda": {
                        "command": "gda",
                        "args": ["mcp"]
                    }
                }
            });
            println!("{}", serde_json::to_string_pretty(&cfg).unwrap());
            Ok(true)
        }
        "codex" => {
            println!("[mcp_servers.gda]\ncommand = \"gda\"\nargs = [\"mcp\"]");
            Ok(true)
        }
        _ => Err("Usage: gda mcp config --host <claude|cursor|antigravity|codex|generic>".into()),
    }
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let usage =
        "Usage:\n  gda mcp\n  gda mcp config --host <claude|cursor|antigravity|codex|generic>";
    match args.first().and_then(|v| v.to_str()) {
        Some("-h" | "--help") => {
            println!("{usage}");
            return Ok(true);
        }
        Some("config") => {
            let mut host = "generic";
            let mut i = 1;
            while i < args.len() {
                match args[i].to_str() {
                    Some("-h" | "--help") => {
                        println!("{usage}");
                        return Ok(true);
                    }
                    Some("--host") => {
                        i += 1;
                        host = args
                            .get(i)
                            .and_then(|v| v.to_str())
                            .ok_or("Missing --host value")?;
                    }
                    _ => return Err(usage.into()),
                }
                i += 1;
            }
            return print_config(host);
        }
        None => {}
        _ => return Err(usage.into()),
    }

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.len() > 1_048_576 {
            writeln!(
                out,
                "{}",
                json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32600, "message": "Request exceeds 1 MiB limit" }
                })
            )
            .map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_request(&req),
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            })),
        };
        if let Some(payload) = resp {
            writeln!(out, "{payload}").map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(true)
}
