use std::{fs, process::Command};

#[test]
fn inspect_games_without_mutation() {
    let root = std::env::temp_dir().join(format!(
        "gda cli {} {}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let check = |cmd: &str, code: i32| {
        let out = Command::new(env!("CARGO_BIN_EXE_gda"))
            .arg(cmd)
            .arg(&root)
            .arg("--json")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    check("doctor", 0);
    check("validate", 1);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    fs::create_dir(root.join("docs")).unwrap();
    let path = root.join("docs/STATE.md");
    let valid =
        include_str!("../templates/STATE_TEMPLATE.md").replace("Engine=undecided", "Engine=godot");
    fs::write(&path, &valid).unwrap();
    fs::write(root.join("project.godot"), "[application]").unwrap();
    assert_eq!(check("validate", 0)["markers"][0][0], "godot");
    fs::create_dir(root.join("ProjectSettings")).unwrap();
    let unity = root.join("ProjectSettings/ProjectVersion.txt");
    fs::write(&unity, "m_EditorVersion: 6000.0").unwrap();
    assert_eq!(check("doctor", 1)["markers"][1][0], "unity");
    fs::remove_file(unity).unwrap();
    fs::remove_file(root.join("project.godot")).unwrap();
    for name in ["phaser", "kaplay"] {
        fs::write(
            root.join("package.json"),
            serde_json::json!({"dependencies":{(name):"^3.0"}}).to_string(),
        )
        .unwrap();
        let result = check("validate", 1);
        assert_eq!(result["markers"][0][0], "web");
        assert!(result["errors"][0].as_str().unwrap().contains("conflicts"));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), valid);
    fs::write(&path, valid.replace("Engine=godot", "Engine=web")).unwrap();
    check("validate", 0);
    for invalid in [
        valid.replace("/pitch", "/unknown"),
        format!("{valid}\nEngine=web"),
        valid.replace("Locked=none", "Locked=BadKey"),
    ] {
        fs::write(&path, invalid).unwrap();
        check("validate", 1);
    }
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn lifecycle_and_inventory() {
    let root = std::env::temp_dir().join(format!(
        "gda-lifecycle-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let run = |args: &[&str], ok: bool| {
        let output = Command::new(env!("CARGO_BIN_EXE_gda"))
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), ok, "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    run(&["install", "--host", "codex", "--dry-run"], true);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    run(&["install", "--host", "codex"], true);
    run(&["install", "--host", "antigravity"], true);
    let skill = root.join(".agents/skills/2d-gamedev-architect-skill");
    let module = skill.join("modules/12-doctor.md");
    fs::write(&module, "my edits").unwrap();
    run(&["install", "--host", "codex"], false);
    run(&["update", "--host", "codex"], true);
    assert_ne!(fs::read_to_string(module).unwrap(), "my edits");
    let old = fs::read_dir(root.join(".gda-backups"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        fs::read_to_string(old.join("modules/12-doctor.md")).unwrap(),
        "my edits"
    );
    run(&["uninstall", "--host", "codex"], true);
    assert!(!skill.exists());
    fs::write(
        root.join("room.tscn"),
        "[ext_resource path=\"res://lost.gd\"]",
    )
    .unwrap();
    fs::write(root.join("game.gd"), "pass\n".repeat(501)).unwrap();
    fs::write(
        root.join("package.json"),
        r#"{"dependencies":{"phaser":"3"}}"#,
    )
    .unwrap();
    let result: serde_json::Value =
        serde_json::from_str(&run(&["analyze", "--json"], true)).unwrap();
    assert_eq!(result["scripts"], 1);
    assert_eq!(result["scene_assets"], 1);
    assert_eq!(result["dependencies"][0], "phaser");
    assert_eq!(result["findings"].as_array().unwrap().len(), 2);
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn incremental_review() {
    let root = std::env::temp_dir().join(format!(
        "gda-review-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(
        root.join("docs/GDD.md"),
        "GDA-Requires: a.ts\nGDA-Requires: missing.ts",
    )
    .unwrap();
    fs::write(
        root.join("a.ts"),
        "import './b';\nthis.physics.add();\nthis.input.keyboard;\nthis.sound.play('ok');",
    )
    .unwrap();
    fs::write(root.join("b.ts"), "import './a';").unwrap();
    fs::write(
        root.join("sprite.png"),
        b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x08\0\0\0\x08\0",
    )
    .unwrap();
    let scan = |extra: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_gda"))
            .current_dir(&root)
            .args(["analyze", "--json"])
            .args(extra)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()
    };
    let initial = scan(&[]);
    assert!(!root.join(".gda-index-rc6.json").exists());
    assert_eq!(initial["script_edges"], 2);
    assert_eq!(initial["png_rgba8_bytes"], 16777216);
    for expected in ["God Object", "a.ts -> b.ts -> a.ts", "GDD.md:2", "16 MiB"] {
        assert!(initial["findings"].to_string().contains(expected))
    }
    assert_eq!(scan(&["--index"]), initial);
    assert_eq!(scan(&["--index"])["reused_scripts"], 2);
    fs::write(root.join("b.ts"), "export const b=0;").unwrap();
    let changed = scan(&["--index"]);
    assert_eq!(changed["reused_scripts"], 1);
    assert_eq!(changed["script_edges"], 1);
    assert_eq!(changed["findings"], scan(&[])["findings"]);
    assert!(!changed["findings"].to_string().contains("cycle"));
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn routing_respects_existing_games_and_design_gates() {
    let root = std::env::temp_dir().join(format!(
        "gda-next-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let next = |phase: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gda"));
        command.arg("next").arg(&root);
        if !phase.is_empty() {
            command.arg(phase);
        }
        let out = command.output().unwrap();
        assert!(out.status.success());
        let data: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        data["route"].as_str().unwrap().to_owned()
    };
    assert_eq!(next(""), "/pitch");
    assert!(!root.join("docs").exists());
    fs::write(root.join("project.godot"), "").unwrap();
    assert_eq!(next(""), "/doctor");
    assert_eq!(next("/review"), "/review");
    fs::create_dir(root.join("docs")).unwrap();
    let state = root.join("docs/STATE.md");
    let mut text =
        include_str!("../templates/STATE_TEMPLATE.md").replace("Phase=/pitch", "Phase=/qa");
    fs::write(&state, &text).unwrap();
    assert_eq!(next("/resume"), "/qa");
    assert_eq!(next("/prototype"), "/pitch");
    for (from, to, phase) in [
        ("Loop=undecided", "Loop=escape", "/plan"),
        ("Slice=unplanned", "Slice=room", "/arch"),
        ("Contracts=pending", "Contracts=confirmed", "/prototype"),
        ("Engine=undecided", "Engine=unity", "/doctor"),
    ] {
        text = text.replace(from, to);
        fs::write(&state, &text).unwrap();
        assert_eq!(next("/prototype"), phase);
        assert_eq!(fs::read_to_string(&state).unwrap(), text);
    }
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn review_exit_codes_and_evidence() {
    let root = std::env::temp_dir().join(format!(
        "gda-evidence-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let sample = include_str!("../templates/REVIEW_PROTOCOL.md")
        .split("```json")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let mut qa: serde_json::Value = serde_json::from_str(sample).unwrap();
    let mut gameplay = qa.clone();
    gameplay["reviewer"] = serde_json::json!("gameplay-engineer");
    gameplay["findings"] = serde_json::json!([]);
    fs::write(root.join("game.json"), gameplay.to_string()).unwrap();
    let check = |data: &serde_json::Value, code: i32| {
        fs::write(root.join("qa.json"), data.to_string()).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_gda"))
            .current_dir(&root)
            .args(["report", "game.json", "qa.json", "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        if code == 2 {
            assert!(out.stdout.is_empty());
            return;
        }
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["reviews"].as_array().unwrap().len(), 2);
        assert_eq!(report["blockers"], code);
        assert_eq!(
            report["findings"][0]["evidence"],
            data["findings"][0]["evidence"]
        );
    };
    check(&qa, 1);
    qa["findings"][0]["status"] = serde_json::json!("verified");
    qa["findings"][0]["evidence"] =
        serde_json::json!("Retest: key count remained 1 after two reloads.");
    check(&qa, 0);
    qa["revision"] = serde_json::json!("other");
    check(&qa, 2);
    fs::remove_dir_all(root).unwrap();
}
