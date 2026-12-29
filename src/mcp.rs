use crate::{analyze, project, report, state};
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
        }
    ])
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
                "capabilities": { "tools": {} },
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
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("Method not found: {method}") }
        }),
    };
    Some(response)
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    if args
        .first()
        .and_then(|v| v.to_str())
        .is_some_and(|s| matches!(s, "-h" | "--help"))
    {
        println!(
            "Usage: gda mcp\nStarts a local JSON-RPC 2.0 MCP server over stdio exposing GDA tools."
        );
        return Ok(true);
    }
    if !args.is_empty() {
        return Err("Usage: gda mcp".into());
    }
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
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
