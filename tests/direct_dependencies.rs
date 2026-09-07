use serde_json::Value;
use std::{path::PathBuf, process::Command};

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dependencies/lib.rs"))
        .args(args)
        .output()
        .unwrap()
}

fn json(args: &[&str]) -> Value {
    let output = run(&[&["--format", "json", "--details"], args].concat());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn names(view: &Value) -> Vec<&str> {
    view["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["name"].as_str().unwrap())
        .collect()
}

#[test]
fn outgoing_selection_captures_current_components_then_expands_without_another_hop() {
    let base = ["--level", "crate", "--dependencies", "selected"];
    let collapsed = json(&base);
    assert_eq!(names(&collapsed), ["dependency", "selected"]);
    assert_eq!(collapsed["expanded"], serde_json::json!([]));
    assert!(
        collapsed["evidence"]
            .as_object()
            .unwrap()
            .values()
            .any(|use_| use_["to"].is_null()),
        "unresolved source evidence remains available"
    );
    let calls = collapsed["evidence"]
        .as_object()
        .unwrap()
        .values()
        .filter(|use_| use_["kind"] == "call")
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2, "identical calls keep their multiplicity");
    assert_eq!(calls[0], calls[1]);
    assert!(
        collapsed["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|link| link["from"] == "crate::dependency" && link["to"] == "crate::selected"),
        "reciprocal evidence within retained components is preserved"
    );
    for expansion in ["selected", "dependency", "Selected", "Dependency"] {
        let expanded = json(&[&base[..], &["--dependency-expand", expansion]].concat());
        assert_eq!(expanded["dependencies"], collapsed["dependencies"]);
        assert_eq!(expanded["roots"], collapsed["roots"]);
        assert!(
            !names(&expanded)
                .iter()
                .any(|name| ["consumer", "transitive", "unrelated"].contains(name))
        );
    }
    let initially_open = json(&[&base[..], &["--expand", "selected"]].concat());
    assert_eq!(
        initially_open["blocks"], collapsed["blocks"],
        "collapse happens after capturing the source subtree"
    );
    let types = json(&[
        "--level",
        "crate",
        "--expand",
        "selected",
        "dependency",
        "--dependencies",
        "Selected",
    ]);
    assert_eq!(names(&types), ["Dependency", "Selected"]);
    assert_eq!(
        types["blocks"][0]["parent"], "crate::dependency",
        "projection does not rewrite source containment"
    );
    let context = json(&["--level", "selected", "--dependencies", "Selected"]);
    assert_eq!(
        context["roots"],
        serde_json::json!(["@outside", "crate::selected::Selected"])
    );
    assert!(
        context["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .all(|link| link["from"] != "@outside"),
        "incoming consumers must not leak through a captured outside boundary"
    );
    assert!(
        context["evidence"]
            .as_object()
            .unwrap()
            .values()
            .all(|use_| use_["from"] == "crate::selected::Selected")
    );
    let kinds = json(&[&base[..], &["--kinds", "struct"]].concat());
    assert_eq!(
        kinds["evidence"], collapsed["evidence"],
        "hidden functions retain their observations"
    );
    let excluded = json(&[&base[..], &["--exclude", "helper", "run"]].concat());
    assert!(
        excluded["evidence"]
            .as_object()
            .unwrap()
            .values()
            .all(|use_| use_["from"] != "crate::selected::helper"
                && use_["member"] != "crate::selected::Selected::run")
    );
    let none = json(&[&base[..], &["--exclude", "dependency"]].concat());
    assert_eq!(names(&none), ["selected"]);
    assert!(none["relationships"].as_array().unwrap().is_empty());
    assert_eq!(
        names(&json(&["--level", "crate", "--dependencies", "isolated"])),
        ["isolated"]
    );
    for format in ["text", "mermaid"] {
        let output = run(&[&base[..], &["--format", format]].concat());
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("selected") && text.contains("dependency"));
        assert!(
            !text.contains("consumer")
                && !text.contains("transitive")
                && !text.contains("unrelated")
        );
    }
    for invalid in [
        vec!["--dependencies", "selected"], // hidden inside collapsed crate
        vec!["--level", "crate", "--dependencies", "missing"],
        vec![
            "--level",
            "crate",
            "--dependencies",
            "selected",
            "--exclude",
            "selected",
        ],
        vec![
            "--level",
            "crate",
            "--dependencies",
            "selected",
            "--dependency-expand",
            "transitive",
        ],
        vec!["--dependency-expand", "selected"],
        vec!["--all", "--dependencies", "selected"],
    ] {
        for format in ["json", "html"] {
            assert!(
                !run(&[&invalid[..], &["--format", format]].concat())
                    .status
                    .success(),
                "{invalid:?} must fail for {format}"
            );
        }
    }
}
