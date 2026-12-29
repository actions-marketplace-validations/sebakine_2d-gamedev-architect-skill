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
