use std::{fs, process::Command};

#[test]
fn binary_embeds_bundle_and_json_reports_actual_initialization_state() {
    let tmp = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rewrite-in-rust"))
            .args(args)
            .current_dir(tmp.path())
            .output()
            .unwrap()
    };
    for args in [
        vec!["tree", "--json"],
        vec!["validate", "--json"],
        vec!["guide", "python", "--json"],
        vec!["guide", "rust", "--json"],
        vec!["guide", "library-api", "--json"],
        vec!["guide", "ownership", "--json"],
        vec!["guide", "errors", "--json"],
        vec!["guide", "concurrency", "--json"],
        vec!["guide", "dependencies", "--json"],
        vec!["guide", "ffi", "--json"],
        vec!["guide", "testing", "--json"],
        vec!["guide", "performance", "--json"],
        vec!["skill", "rir-analyze", "--json"],
    ] {
        let result = run(&args);
        assert!(result.status.success());
        assert!(result.stderr.is_empty());
        let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(json["schema_version"], 1);
    }
    let result = run(&["skill", "missing", "--json"]);
    assert!(!result.status.success() && result.stdout.is_empty());
    let error: serde_json::Value = serde_json::from_slice(&result.stderr).unwrap();
    assert_eq!(error["kind"], "error");
    fs::create_dir(tmp.path().join("source")).unwrap();
    let result = run(&[
        "init",
        "--source",
        "source",
        "--output",
        "migration",
        "--from",
        "python",
        "--json",
    ]);
    assert!(result.status.success());
    let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json["data"]["state"], "not_started");
    assert_eq!(json["data"]["code_converted"], false);
    assert!(tmp.path().join("migration/AGENTS.md").is_file());
    let exported = fs::read_to_string(tmp.path().join("migration/guides/rust/errors.md")).unwrap();
    let guide_output = run(&["guide", "errors", "--json"]);
    let guide: serde_json::Value = serde_json::from_slice(&guide_output.stdout).unwrap();
    assert_eq!(guide["data"]["content"].as_str().unwrap(), exported);
    assert_eq!(fs::read_dir(tmp.path().join("source")).unwrap().count(), 0);
    assert!(
        !run(&[
            "init",
            "--source",
            "source",
            "--output",
            "migration",
            "--from",
            "python"
        ])
        .status
        .success()
    );
}
