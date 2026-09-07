use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "overarcher-module-paths-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, source: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }

    fn analyze(&self) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_overarcher"))
            .arg(self.0.join("entry.rs"))
            .args(["--all", "--format", "json"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["snapshot"].clone()
    }

    fn compile(&self) {
        // rustc is the independent oracle for the file-lookup fixture; metadata
        // emission uses no Cargo, dependencies, build scripts, or proc macros.
        let output = Command::new("rustc")
            .args([
                "--edition",
                "2024",
                "--crate-type",
                "lib",
                "--emit",
                "metadata",
            ])
            .arg(self.0.join("entry.rs"))
            .arg("-o")
            .arg(self.0.join("fixture.rmeta"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn assert_source(snapshot: &Value, id: &str, file: &str, line: u64) {
    let element = &snapshot["elements"][format!("crate::{id}")];
    assert_eq!(element["source"]["file"], file, "{id}: source file");
    assert_eq!(element["source"]["line"], line, "{id}: source line");
}

#[test]
fn paths_follow_rustc_rules_for_files_inline_modules_and_overrides() {
    let fixture = Fixture::new();
    fixture.write(
        "entry.rs",
        r##"#[path = r#"sources/real.rs"#]
pub mod renamed;
#[path = "sources/real.rs"]
pub mod alias;
pub mod ordinary;
pub mod folder;
pub mod inline { #[path = "other.rs"] pub mod routed; }
#[path = "root_override"]
pub mod overridden { #[path = "other.rs"] pub mod child; pub mod regular; }
pub struct Links {
    pub routed: renamed::Routed,
    pub child: renamed::child::Child,
    pub file_inline: renamed::inline::child::ExplicitFileInline,
    pub alias: alias::Routed,
    pub adjacent: ordinary::direct::Adjacent,
    pub ordinary_child: ordinary::child::OrdinaryChild,
    pub ordinary_inline: ordinary::inline::child::OrdinaryInline,
    pub override_inline: ordinary::overridden::child::OverrideInline,
    pub override_regular: ordinary::overridden::regular::OverrideRegular,
    pub nested_override: ordinary::outer::inner::child::NestedOverride,
    pub mod_rs_direct: folder::direct::ModRsAdjacent,
    pub mod_rs_inline: folder::inline::child::ModRsInline,
    pub mod_rs_override: folder::overridden::child::ModRsOverride,
    pub root_inline: inline::routed::RootInline,
    pub root_override: overridden::child::RootOverride,
    pub root_regular: overridden::regular::RootRegular,
}
"##,
    );
    fixture.write("sources/real.rs", "pub struct Routed { pub child: child::Child }\npub mod child;\npub mod inline { #[path = \"other.rs\"] pub mod child; }\n");
    fixture.write("ordinary.rs", "pub mod child;\n#[path = \"adjacent.rs\"] pub mod direct;\npub mod inline { #[path = \"inside.rs\"] pub mod child; }\n#[path = \"override\"] pub mod overridden { #[path = \"other.rs\"] pub mod child; pub mod regular; }\npub mod outer { #[path = \"override_nested\"] pub mod inner { #[path = \"x.rs\"] pub mod child; } }\n");
    fixture.write("folder/mod.rs", "#[path = \"near.rs\"] pub mod direct;\npub mod inline { #[path = \"other.rs\"] pub mod child; }\n#[path = \"override\"] pub mod overridden { #[path = \"other.rs\"] pub mod child; }\n");
    let sources = [
        ("renamed::child::Child", "sources/child.rs", "Child"),
        (
            "renamed::inline::child::ExplicitFileInline",
            "sources/inline/other.rs",
            "ExplicitFileInline",
        ),
        ("ordinary::direct::Adjacent", "adjacent.rs", "Adjacent"),
        (
            "ordinary::child::OrdinaryChild",
            "ordinary/child.rs",
            "OrdinaryChild",
        ),
        (
            "ordinary::inline::child::OrdinaryInline",
            "ordinary/inline/inside.rs",
            "OrdinaryInline",
        ),
        (
            "ordinary::overridden::child::OverrideInline",
            "override/other.rs",
            "OverrideInline",
        ),
        (
            "ordinary::overridden::regular::OverrideRegular",
            "override/regular.rs",
            "OverrideRegular",
        ),
        (
            "ordinary::outer::inner::child::NestedOverride",
            "ordinary/outer/override_nested/x.rs",
            "NestedOverride",
        ),
        (
            "folder::direct::ModRsAdjacent",
            "folder/near.rs",
            "ModRsAdjacent",
        ),
        (
            "folder::inline::child::ModRsInline",
            "folder/inline/other.rs",
            "ModRsInline",
        ),
        (
            "folder::overridden::child::ModRsOverride",
            "folder/override/other.rs",
            "ModRsOverride",
        ),
        (
            "inline::routed::RootInline",
            "inline/other.rs",
            "RootInline",
        ),
        (
            "overridden::child::RootOverride",
            "root_override/other.rs",
            "RootOverride",
        ),
        (
            "overridden::regular::RootRegular",
            "root_override/regular.rs",
            "RootRegular",
        ),
    ];
    for (_, path, name) in sources {
        fixture.write(
            path,
            format!("// The actual definition is on line two.\npub struct {name};\n"),
        );
    }
    // Wrong but plausible search locations must never silently win.
    for path in [
        "ordinary/adjacent.rs",
        "sources/real/child.rs",
        "ordinary/override/other.rs",
    ] {
        fixture.write(path, "pub struct WrongLocation;\n");
    }
    fixture.compile();
    let snapshot = fixture.analyze();
    for (id, file, _) in sources {
        assert_source(&snapshot, id, file, 2);
        assert!(
            snapshot["uses"].as_array().unwrap().iter().any(|usage| {
                usage["from"] == "crate::Links"
                    && usage["to"] == format!("crate::{id}")
                    && usage["source"]["file"] == "entry.rs"
            }),
            "actual field use resolves to {id}"
        );
    }
    assert_source(&snapshot, "renamed", "entry.rs", 2);
    assert_source(&snapshot, "renamed::Routed", "sources/real.rs", 1);
    assert_source(&snapshot, "alias::Routed", "sources/real.rs", 1);
    for module in ["renamed", "alias"] {
        assert!(
            snapshot["uses"].as_array().unwrap().iter().any(|usage| {
                usage["from"] == format!("crate::{module}::Routed")
                    && usage["to"] == format!("crate::{module}::child::Child")
                    && usage["source"]["file"] == "sources/real.rs"
                    && usage["source"]["line"] == 1
            }),
            "included-file evidence for {module}"
        );
    }

    assert!(
        snapshot["elements"]
            .as_object()
            .unwrap()
            .keys()
            .all(|id| !id.contains("WrongLocation"))
    );
    assert!(
        snapshot["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|note| !note.as_str().unwrap().starts_with("Module "))
    );
}

#[test]
fn unsupported_paths_keep_declarations_and_explain_skipped_sources() {
    let fixture = Fixture::new();
    fixture.write(
        "entry.rs",
        r#"#[path = 42] pub mod numeric;
#[path("route.rs")] pub mod list;
#[path = concat!("route", ".rs")] pub mod expression;
#[path = "route.rs"] #[path = "other.rs"] pub mod duplicate;
#[cfg_attr(all(), path = "route.rs")] pub mod conditional;
#[cfg_attr(all(), cfg_attr(all(), path = "route.rs"))] pub mod nested_conditional;
#[path = "route.rs"] #[cfg_attr(all(), path = "other.rs")] pub mod mixed;
#[path = "absent.rs"] pub mod missing;
#[path = "directory"] pub mod directory;
#[path = "invalid_utf8.rs"] pub mod invalid_utf8;
#[path = "invalid_utf8.rs"] pub mod invalid_again;
#[path = "parse.rs"] pub mod parse;
#[path = "cycle.rs"] pub mod cycle;
pub mod ambiguous;
#[cfg_attr(all(), allow(dead_code))] pub mod harmless;
#[cfg(any())] #[path = "route.rs"] pub mod cfg_literal;
pub struct Survivor;
"#,
    );
    fixture.write("route.rs", "pub struct Candidate;\n");
    fixture.write("other.rs", "pub struct Other;\n");
    fixture.write("conditional.rs", "pub struct IncorrectDefault;\n");
    fs::create_dir_all(fixture.0.join("directory")).unwrap();
    fixture.write("invalid_utf8.rs", [255]);
    fixture.write("parse.rs", "pub struct {\n");
    fixture.write("cycle.rs", "#[path = \"entry.rs\"] pub mod back;\n");
    fixture.write("ambiguous.rs", "pub struct Direct;\n");
    fixture.write("ambiguous/mod.rs", "pub struct Nested;\n");
    fixture.write("harmless.rs", "pub struct Harmless;\n");
    let snapshot = fixture.analyze();
    let limitations: Vec<_> = snapshot["limitations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for (module, reason) in [
        ("numeric", "invalid #[path]"),
        ("list", "invalid #[path]"),
        ("expression", "literal string"),
        ("duplicate", "multiple #[path]"),
        ("conditional", "conditional #[path]"),
        ("nested_conditional", "conditional #[path]"),
        ("mixed", "conditional #[path]"),
        ("missing", "could not read source"),
        ("directory", "could not read source"),
        ("invalid_utf8", "could not read source"),
        ("invalid_again", "could not read source"),
        ("ambiguous", "ambiguous source"),
    ] {
        assert!(
            snapshot["elements"][format!("crate::{module}")].is_object(),
            "preserve declaration {module}"
        );
        assert!(
            snapshot["elements"]
                .as_object()
                .unwrap()
                .keys()
                .all(|id| !id.starts_with(&format!("crate::{module}::"))),
            "do not guess contents of {module}"
        );
        assert!(
            limitations.iter().any(|note| note
                .contains(&format!("Module crate::{module} at entry.rs:"))
                && note.contains(reason)),
            "{module}: {limitations:?}"
        );
    }
    assert!(
        limitations
            .iter()
            .any(|note| note.contains("Could not parse") && note.contains("parse.rs"))
    );
    assert!(
        limitations
            .iter()
            .any(|note| note.contains("Recursive module source for crate::cycle::back"))
    );
    assert!(
        !limitations
            .iter()
            .any(|note| note.contains("Recursive") && note.contains("invalid_again"))
    );
    assert_source(&snapshot, "Survivor", "entry.rs", 17);
    assert_source(&snapshot, "harmless::Harmless", "harmless.rs", 1);
    assert_source(&snapshot, "cfg_literal::Candidate", "route.rs", 1);
    assert!(limitations.iter().any(
        |note| note.contains("#[cfg] is not evaluated") && note.contains("crate::cfg_literal")
    ));
}

#[test]
fn parent_and_absolute_paths_preserve_physical_source_and_logical_identity() {
    let fixture = Fixture::new();
    fixture.write("shared.rs", "pub struct Shared;\n");
    fixture.write("other.rs", "pub struct Absolute;\n");
    fixture.write("entry.rs", format!("pub mod directory;\n#[path = {:?}] pub mod absolute;\npub struct Reader {{ pub a: directory::routed::Shared, pub b: absolute::Absolute }}\n", fixture.0.join("other.rs").to_str().unwrap()));
    fixture.write(
        "directory/mod.rs",
        "#[path = \"../shared.rs\"] pub mod routed;\n",
    );
    fixture.compile();
    let snapshot = fixture.analyze();
    assert_source(&snapshot, "directory::routed::Shared", "shared.rs", 1);
    assert_source(&snapshot, "absolute::Absolute", "other.rs", 1);
}

#[test]
fn inner_file_path_attributes_use_the_already_loaded_source_directory() {
    let fixture = Fixture::new();
    fixture.write("entry.rs", "pub mod container;\npub struct Reader { pub a: container::child::Adjacent, pub b: container::inline::other::Inline }\n");
    fixture.write("container.rs", "#![path = \"does-not-relocate-the-loaded-file.rs\"]\npub mod child;\npub mod inline { #[path = \"selected.rs\"] pub mod other; }\n");
    fixture.write("child.rs", "pub struct Adjacent;\n");
    fixture.write("inline/selected.rs", "pub struct Inline;\n");
    fixture.write("container/child.rs", "pub struct Wrong;\n");
    fixture.compile();
    let snapshot = fixture.analyze();
    assert_source(&snapshot, "container::child::Adjacent", "child.rs", 1);
    assert_source(
        &snapshot,
        "container::inline::other::Inline",
        "inline/selected.rs",
        1,
    );
    fixture.write(
        "entry.rs",
        "#![path = \"unsupported-at-root\"]\npub mod child;\n",
    );
    let root = fixture.analyze();
    assert_source(&root, "child::Adjacent", "child.rs", 1);
    assert!(root["limitations"].as_array().unwrap().iter().any(|note| {
        note.as_str()
            .unwrap()
            .contains("Invalid inner #[path] on crate root")
    }));
}
