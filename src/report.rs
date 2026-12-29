use serde_json::{json, Value};
use std::{collections::BTreeSet, ffi::OsString, fs};

const SEVERITY: [&str; 4] = ["critical", "high", "medium", "low"];

fn field<'a>(row: &'a Value, key: &str) -> Result<&'a str, String> {
    row[key]
        .as_str()
        .filter(|s| !s.is_empty() && s.trim() == *s && !s.chars().any(char::is_control))
        .ok_or_else(|| format!("Missing or invalid field: {key}"))
}

fn merge(reports: &[Value]) -> Result<Value, String> {
    let revision = field(
        reports
            .first()
            .ok_or("Provide at least one reviewer file")?,
        "revision",
    )?;
    let mut names = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut reviews = Vec::new();
    let mut findings = Vec::new();
    let mut blockers = 0;
    for report in reports {
        if field(report, "revision")? != revision {
            return Err("Mixed revisions".into());
        }
        let name = field(report, "reviewer")?;
        if !names.insert(name) {
            return Err(format!("Repeated reviewer: {name}"));
        }
        let mode = field(report, "mode")?;
        if !matches!(mode, "self-review" | "independent") {
            return Err("Invalid review mode".into());
        }
        reviews.push(json!({"reviewer":name,"mode":mode,"scope":field(report,"scope")?}));
        for item in report["findings"]
            .as_array()
            .ok_or("Expected findings array")?
        {
            let id = field(item, "id")?;
            if !ids.insert(id) {
                return Err(format!("Repeated finding ID: {id}"));
            }
            let severity = field(item, "severity")?;
            if !SEVERITY.contains(&severity) {
                return Err(format!("{id}: invalid severity"));
            }
            let status = field(item, "status")?;
            if !matches!(status, "open" | "unverified" | "verified") {
                return Err(format!("{id}: invalid status"));
            }
            if status != "verified" && matches!(severity, "critical" | "high") {
                blockers += 1;
            }
            findings.push(
                json!({"id":id,"reviewer":name,"severity":severity,"status":status,
 "summary":field(item,"summary")?,"location":field(item,"location")?,
 "evidence":field(item,"evidence")?,"action":field(item,"action")?}),
            );
        }
    }
    findings.sort_by_key(|item| {
        (
            SEVERITY.iter().position(|v| item["severity"] == *v),
            item["id"].to_string(),
        )
    });
    Ok(json!({"revision":revision,"reviews":reviews,"findings":findings,"blockers":blockers}))
}

fn print_report(report: &Value) {
    println!(
        "# GDA review\n\n    Revision: {}\n    Unresolved critical/high: {}\n\n## Coverage\n",
        report["revision"].as_str().unwrap(),
        report["blockers"]
    );
    for row in report["reviews"].as_array().unwrap() {
        println!(
            "    {} ({}) — {}",
            row["reviewer"].as_str().unwrap(),
            row["mode"].as_str().unwrap(),
            row["scope"].as_str().unwrap()
        );
    }
    println!("\n## Findings\n");
    for item in report["findings"].as_array().unwrap() {
        for label in [
            "id", "severity", "status", "reviewer", "summary", "location", "evidence", "action",
        ] {
            println!("    {label}: {}", item[label].as_str().unwrap());
        }
        println!();
    }
    println!("Coverage and retest evidence require human review. This report does not authorize publication.");
}

pub fn run(args: &[OsString]) -> Result<bool, String> {
    let machine = args.last().is_some_and(|v| v == "--json");
    let mut reports = Vec::new();
    for file in &args[..args.len() - usize::from(machine)] {
        let read = || -> Result<Value, String> {
            let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
            serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())
        };
        reports.push(read().map_err(|e| format!("{file:?}: {e}"))?);
    }
    let report = merge(&reports)?;
    if machine {
        println!("{report}")
    } else {
        print_report(&report)
    }
    Ok(report["blockers"] == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Value {
        let sample = include_str!("../templates/REVIEW_PROTOCOL.md")
            .split("```json")
            .nth(1)
            .unwrap()
            .split("```")
            .next()
            .unwrap();
        serde_json::from_str(sample).unwrap()
    }
    #[test]
    fn gate_and_order() {
        let a = example();
        let mut b = example();
        b["reviewer"] = json!("designer");
        b["findings"][0]["id"] = json!("DES-01");
        b["findings"][0]["severity"] = json!("critical");
        b["findings"][0]["status"] = json!("unverified");
        let report = merge(&[a, b.clone()]).unwrap();
        assert_eq!(report["blockers"], 2);
        assert_eq!(report["findings"][0]["id"], "DES-01");
        b["findings"][0]["status"] = json!("verified");
        assert_eq!(merge(&[b]).unwrap()["blockers"], 0);
    }
    #[test]
    fn rejects_conflicts() {
        assert!(merge(&[]).is_err());
        let a = example();
        let mut b = a.clone();
        assert!(merge(&[a.clone(), b.clone()]).is_err());
        b["reviewer"] = json!("designer");
        assert!(merge(&[a.clone(), b.clone()]).is_err());
        b["findings"] = json!([]);
        b["revision"] = json!("other");
        assert!(merge(&[a, b]).is_err());
        let mut bad = example();
        bad["findings"][0]["evidence"] = json!("");
        assert!(merge(&[bad]).is_err());
    }
}
