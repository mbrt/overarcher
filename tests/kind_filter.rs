use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("overarcher-kinds-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("lib.rs"),
            r#"
pub mod client {
    pub struct Query { pub store: super::storage::Store }
    impl Query {
        pub fn run(&self) -> super::storage::Store { super::storage::Store::new() }
    }
    pub fn helper() -> super::storage::Store { super::storage::Store::new() }
}
pub mod storage {
    pub struct Store;
    impl Store { pub fn new() -> Self { Self } }
}
"#,
        )
        .unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_overarcher"))
            .arg(self.0.join("lib.rs"))
            .args(args)
            .output()
            .unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut full = vec!["--format", "json", "--details"];
        full.extend(args);
        let output = self.run(&full);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// One fixture per test binary avoids concurrent source rewrites/removal.
#[test]
fn kind_selection_preserves_evidence_and_navigation_across_formats() {
    let fixture = Fixture::new();
    let args = ["--level", "crate", "--expand", "client", "storage", "Query"];
    let all = fixture.json(&args);
    let mut selected = args.to_vec();
    selected.extend(["--kinds", "struct"]);
    let structs = fixture.json(&selected);
    let blocks = structs["blocks"].as_array().unwrap();
    assert!(blocks.iter().any(|b| b["name"] == "Query"));
    assert!(
        blocks
            .iter()
            .all(|b| ["struct", "module"].contains(&b["kind"].as_str().unwrap()))
    );
    assert_eq!(structs["kinds"], serde_json::json!(["struct"]));
    // Filtering method/function boxes changes endpoint buckets, never evidence.
    assert_eq!(all["evidence"], structs["evidence"]);
    assert!(
        structs["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["from"] == "crate::client::Query" && r["to"] == "crate::storage::Store")
    );
    assert!(
        structs["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["from"] == "crate::client" && r["to"] == "crate::storage::Store")
    );
    for format in ["text", "mermaid"] {
        let mut args = selected.clone();
        args.extend(["--format", format]);
        let output = fixture.run(&args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("Query") && text.contains("Store"));
        assert!(!text.contains("helper (function)") && !text.contains("helper [function"));
        assert!(!text.contains("run (method)") && !text.contains("run [method"));
    }
    let focused = fixture.json(&["--level", "client", "--kinds", "none"]);
    assert!(focused["blocks"].as_array().unwrap().is_empty());
    assert!(
        focused["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["from"] == "@self" && r["to"] == "@outgoing"),
        "hidden source descendants must remain owned by the focused scope"
    );
    let deep = fixture.json(&["--level", "crate", "--expand", "Query", "--kinds", "struct"]);
    assert_eq!(deep["expanded"], serde_json::json!(["crate::client"]));
    assert!(
        deep["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["name"] == "Query"),
        "deep selection must open ancestors even when the selected type has no displayed children"
    );
    let fields = fixture.json(&["--level", "client", "--expand", "Query", "--kinds", "field"]);
    assert!(
        fields["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["name"] == "Query")
    );
    assert!(
        fields["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["kind"] == "field")
    );
    let excluded = fixture.json(&[
        "--level",
        "crate",
        "--expand",
        "client",
        "storage",
        "--kinds",
        "struct",
        "--exclude",
        "helper",
    ]);
    assert!(
        excluded["evidence"]
            .as_object()
            .unwrap()
            .values()
            .all(|u| u["from"] != "crate::client::helper")
    );
    for args in [
        vec!["--kinds", "typo"],
        vec!["--kinds", "struct", "--all"],
        vec!["--level", "helper", "--kinds", "struct"],
        vec![
            "--level", "client", "--expand", "helper", "--kinds", "struct",
        ],
    ] {
        assert!(!fixture.run(&args).status.success(), "{args:?} must fail");
    }
}
