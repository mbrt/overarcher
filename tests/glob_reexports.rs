use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Workspace(PathBuf);

impl Workspace {
    fn new(provider: &str, consumer: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "overarcher-globs-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let workspace = Self(root);
        workspace.write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"glassdb-proto\", \"consumer\"]\nresolver = \"2\"\n",
        );
        workspace.write(
            "glassdb-proto/Cargo.toml",
            "[package]\nname = \"glassdb-proto\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        );
        workspace.write("consumer/Cargo.toml", "[package]\nname = \"consumer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nglassdb-proto = { path = \"../glassdb-proto\" }\n");
        workspace.write("glassdb-proto/src/lib.rs", provider);
        workspace.write("glassdb-proto/src/generated.rs", "pub struct Record;\npub struct Unused;\nstruct Hidden;\npub(crate) struct Restricted;\n");
        workspace.write("consumer/src/lib.rs", consumer);
        workspace
    }

    fn write(&self, file: &str, source: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }

    fn analyze(&self, all: bool) -> Value {
        let mut command = Command::new(env!("CARGO_BIN_EXE_overarcher"));
        command.arg(&self.0).args(["--format", "json"]);
        if all {
            command.arg("--all");
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn record_target(snapshot: &Value) -> Option<&str> {
    snapshot["snapshot"]["uses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["from"] == "consumer:lib:consumer::Reader" && u["spelling"] == "pb::Record")
        .and_then(|u| u["to"].as_str())
}

#[test]
fn public_glob_reexport_preserves_actual_use_across_packages() {
    let workspace = Workspace::new(
        "mod generated;\npub use generated::*;\n",
        "use glassdb_proto as pb;\npub struct Reader { pub record: pb::Record }\n",
    );
    let snapshot = workspace.analyze(true);
    assert_eq!(
        record_target(&snapshot),
        Some("glassdb-proto:lib:glassdb_proto::generated::Record")
    );
    assert_eq!(
        snapshot["snapshot"]["elements"]["glassdb-proto:lib:glassdb_proto::generated::Record"]["source"]
            ["file"],
        "glassdb-proto/src/generated.rs"
    );
    let view = workspace.analyze(false);
    assert!(
        view["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["from"] == "package:consumer"
                && r["to"] == "package:glassdb-proto"
                && r["kind"] == "field_type")
    );

    workspace.write(
        "consumer/src/lib.rs",
        "use glassdb_proto as pb;\npub struct Reader;\n",
    );
    assert!(
        workspace.analyze(false)["relationships"]
            .as_array()
            .unwrap()
            .is_empty(),
        "an unused import must not create a dependency"
    );
}

#[test]
fn chained_and_cyclic_public_globs_converge() {
    let workspace = Workspace::new(
        "mod generated;\nmod left { pub use super::generated::*; pub use super::right::*; }\nmod right { pub use super::left::*; }\npub use right::*;\n",
        "use glassdb_proto as pb;\npub struct Reader { pub record: pb::Record }\n",
    );
    assert_eq!(
        record_target(&workspace.analyze(true)),
        Some("glassdb-proto:lib:glassdb_proto::generated::Record")
    );
}

#[test]
fn ambiguous_globs_stay_unresolved_and_named_bindings_take_precedence() {
    let base = "mod generated;\nmod other { pub struct Record; }\npub use generated::*;\npub use other::*;\n";
    let workspace = Workspace::new(
        base,
        "use glassdb_proto as pb;\npub struct Reader { pub record: pb::Record }\n",
    );
    assert_eq!(record_target(&workspace.analyze(true)), None);
    workspace.write(
        "glassdb-proto/src/lib.rs",
        &format!("{base}pub use generated::Record;\n"),
    );
    assert_eq!(
        record_target(&workspace.analyze(true)),
        Some("glassdb-proto:lib:glassdb_proto::generated::Record")
    );
    workspace.write(
        "glassdb-proto/src/lib.rs",
        &format!("{base}pub struct Record;\n"),
    );
    assert_eq!(
        record_target(&workspace.analyze(true)),
        Some("glassdb-proto:lib:glassdb_proto::Record")
    );
}

#[test]
fn public_globs_do_not_promote_private_or_restricted_items() {
    // Deliberately incomplete source: invalid accesses must remain unresolved.
    let workspace = Workspace::new(
        "mod generated;\npub use generated::*;\n",
        "use glassdb_proto as pb;\npub struct Reader { pub record: pb::Record, hidden: pb::Hidden, restricted: pb::Restricted }\n",
    );
    let snapshot = workspace.analyze(true);
    assert!(record_target(&snapshot).is_some());
    for spelling in ["pb::Hidden", "pb::Restricted"] {
        let usage = snapshot["snapshot"]["uses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|u| u["spelling"] == spelling)
            .unwrap();
        assert!(
            usage["to"].is_null(),
            "{spelling} is not publicly re-exported"
        );
    }
}
