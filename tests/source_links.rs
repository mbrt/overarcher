use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "overarcher-source-links-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self(fs::canonicalize(root).unwrap())
    }

    fn write(&self, path: &str, source: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn output(input: &Path, args: &[&str]) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(input)
        .args(args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

fn html_payload(input: &Path) -> Value {
    let html = output(input, &["--format", "html"]);
    let json = html
        .split_once("<script id=\"snapshot\" type=\"application/json\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    serde_json::from_str(json).unwrap()
}

fn assert_metadata(payload: &Value, root: &Path) {
    assert_eq!(payload["source_root"], root.display().to_string());
    assert!(Path::new(payload["source_root"].as_str().unwrap()).is_absolute());
    assert_eq!(
        payload["source_path_style"],
        if cfg!(windows) { "windows" } else { "unix" }
    );
}

fn assert_snapshot_unchanged(payload: &Value, input: &Path) {
    let json: Value = serde_json::from_str(&output(input, &["--format", "json", "--all"])).unwrap();
    assert_eq!(payload["snapshot"], json["snapshot"]);
    for value in [&payload["snapshot"], &json, &json["snapshot"]] {
        assert!(value.get("source_root").is_none());
        assert!(value.get("source_path_style").is_none());
    }
}

fn assert_use_source(payload: &Value, spelling: &str, file: &Path, line: u64) {
    assert!(
        payload["snapshot"]["uses"]
            .as_array()
            .unwrap()
            .iter()
            .any(|usage| {
                usage["spelling"] == spelling
                    && usage["source"]["file"] == file.display().to_string()
                    && usage["source"]["line"] == line
            }),
        "missing evidence for {spelling} at {}:{line}",
        file.display()
    );
}

#[test]
fn standalone_source_uses_the_file_parent_and_keeps_external_paths_absolute() {
    let fixture = Fixture::new();
    // Exercise JSON/script escaping and preserve native path spelling.
    let source_dir = if cfg!(windows) {
        "source # ü"
    } else {
        "source # <ü> \\"
    };
    let root = fixture.0.join(source_dir);
    let outside = fixture.0.join("outside.rs");
    fixture.write("outside.rs", "pub fn uses() { crate::target(); }\n");
    fixture.write(
        &format!("{source_dir}/entry.rs"),
        format!(
            "#[path = {:?}] pub mod external;\npub fn target() {{}}\npub fn uses() {{ target(); }}\n",
            outside.to_str().unwrap()
        ),
    );
    let input = root.join("entry.rs");
    let payload = html_payload(&input);
    assert_metadata(&payload, &root);
    assert_use_source(&payload, "target", Path::new("entry.rs"), 3);
    assert_use_source(&payload, "crate::target", &outside, 1);
    assert_snapshot_unchanged(&payload, &input);
}

#[test]
fn cargo_inputs_use_workspace_root_even_when_invoked_on_a_member() {
    let fixture = Fixture::new();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"member\"]\nresolver = \"2\"\n",
    );
    fixture.write(
        "member/Cargo.toml",
        "[package]\nname = \"source-links-member\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    fixture.write(
        "member/src/lib.rs",
        "pub fn target() {}\npub fn uses() { target(); }\n",
    );
    let mut expected_snapshot = None;
    for relative_input in [".", "Cargo.toml", "member", "member/Cargo.toml"] {
        let input = fixture.0.join(relative_input);
        let payload = html_payload(&input);
        assert_metadata(&payload, &fixture.0);
        assert_use_source(
            &payload,
            "target",
            &Path::new("member").join("src").join("lib.rs"),
            2,
        );
        assert_snapshot_unchanged(&payload, &input);
        if let Some(snapshot) = &expected_snapshot {
            assert_eq!(&payload["snapshot"], snapshot);
        } else {
            expected_snapshot = Some(payload["snapshot"].clone());
        }
    }
}
