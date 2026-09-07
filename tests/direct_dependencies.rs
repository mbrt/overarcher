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
fn relation(view: &Value, from: &str, to: &str) -> bool {
    view["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .any(|link| link["from"] == from && link["to"] == to)
}

#[test]
fn focused_context_discloses_each_direction_without_another_hop() {
    let base = ["--level", "crate", "--focus", "selected"];
    let collapsed = json(&base);
    assert_eq!(names(&collapsed), ["Selected", "helper", "unresolved"]);
    assert_eq!(collapsed["expanded"], serde_json::json!([]));
    assert!(relation(
        &collapsed,
        "@incoming",
        "crate::selected::Selected"
    ));
    assert!(relation(
        &collapsed,
        "crate::selected::Selected",
        "@outgoing"
    ));
    assert!(
        collapsed["evidence"]
            .as_object()
            .unwrap()
            .values()
            .any(|use_| use_["to"].is_null())
    );
    let calls = collapsed["evidence"]
        .as_object()
        .unwrap()
        .values()
        .filter(|use_| use_["kind"] == "call")
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], calls[1]);
    let outgoing = json(&[&base[..], &["--context", "outgoing"]].concat());
    assert_eq!(
        names(&outgoing),
        ["dependency", "Selected", "helper", "unresolved"]
    );
    assert!(relation(
        &outgoing,
        "crate::selected::Selected",
        "crate::dependency"
    ));
    assert!(
        relation(&outgoing, "@incoming", "crate::selected::Selected"),
        "closed incoming side stays grouped despite shared visible dependency"
    );
    let incoming = json(&[&base[..], &["--context", "incoming"]].concat());
    assert_eq!(
        names(&incoming),
        ["consumer", "dependency", "Selected", "helper", "unresolved"]
    );
    assert!(relation(
        &incoming,
        "crate::dependency",
        "crate::selected::Selected"
    ));
    assert!(relation(
        &incoming,
        "crate::selected::Selected",
        "@outgoing"
    ));
    let both = json(&[&base[..], &["--context", "both"]].concat());
    assert_eq!(
        names(&both)
            .iter()
            .filter(|&&name| name == "dependency")
            .count(),
        1
    );
    assert!(relation(
        &both,
        "crate::dependency",
        "crate::selected::Selected"
    ));
    assert!(relation(
        &both,
        "crate::selected::Selected",
        "crate::dependency"
    ));
    for expansion in ["dependency", "Dependency"] {
        let expanded = json(
            &[
                &base[..],
                &["--context", "both", "--context-expand", expansion],
            ]
            .concat(),
        );
        assert_eq!(expanded["context"], both["context"]);
        assert_eq!(expanded["roots"], both["roots"]);
        assert!(
            !names(&expanded)
                .iter()
                .any(|name| ["transitive", "unrelated"].contains(name))
        );
    }
    let initially_open = json(&[&base[..], &["--expand", "selected"]].concat());
    assert_eq!(initially_open["blocks"], collapsed["blocks"]);
    let types = json(&[
        "--level",
        "crate",
        "--expand",
        "selected",
        "dependency",
        "--focus",
        "Selected",
        "--context",
        "outgoing",
    ]);
    assert!(names(&types).contains(&"Dependency"));
    assert!(!names(&types).contains(&"dependency"));
    assert_eq!(types["blocks"][0]["parent"], "crate::dependency");
    let kinds = json(&[&base[..], &["--kinds", "struct"]].concat());
    assert_eq!(kinds["evidence"], collapsed["evidence"]);
    let excluded = json(&[&base[..], &["--exclude", "helper", "run"]].concat());
    assert!(
        excluded["evidence"]
            .as_object()
            .unwrap()
            .values()
            .all(|use_| use_["from"] != "crate::selected::helper"
                && use_["member"] != "crate::selected::Selected::run")
    );
    let missing_target =
        json(&[&base[..], &["--context", "both", "--exclude", "dependency"]].concat());
    assert!(!names(&missing_target).contains(&"dependency"));
    assert!(
        !missing_target["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|link| link["to"] == "@outgoing")
    );
    assert_eq!(
        names(&json(&["--level", "crate", "--focus", "isolated"])),
        ["Alone"]
    );
    for format in ["text", "mermaid"] {
        let output = run(&[&base[..], &["--format", format]].concat());
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(
            text.contains("Selected")
                && text.contains("Incoming context")
                && text.contains("Outgoing context")
        );
        assert!(!text.contains("transitive") && !text.contains("unrelated"));
    }
    for invalid in [
        vec!["--focus", "selected"],
        vec!["--level", "crate", "--focus", "missing"],
        vec![
            "--level",
            "crate",
            "--focus",
            "selected",
            "--context",
            "outgoing",
            "--context-expand",
            "transitive",
        ],
        vec!["--context-expand", "selected"],
        vec!["--context", "wrong"],
        vec!["--all", "--focus", "selected"],
        vec!["--all", "--context", "incoming"],
        vec!["--dependencies", "selected"],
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
