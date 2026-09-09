use serde_json::{Value, json};
use std::{path::PathBuf, process::Command};

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_overarcher"))
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dependencies/lib.rs"))
        .args(args)
        .output()
        .unwrap()
}
fn view(args: &[&str]) -> Value {
    let output = run(&[
        &[
            "--format",
            "json",
            "--details",
            "--level",
            "crate",
            "--focus",
            "selected",
        ][..],
        args,
    ]
    .concat());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
fn focus_evidence(view: &Value) -> Value {
    Value::Object(
        view["evidence"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, usage)| {
                ["from", "to", "member", "target_member"].iter().any(|key| {
                    usage[key]
                        .as_str()
                        .is_some_and(|id| id.starts_with("crate::selected::"))
                })
            })
            .map(|(id, usage)| (id.clone(), usage.clone()))
            .collect(),
    )
}
fn has_node(view: &Value, id: &str) -> bool {
    view["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["id"] == id)
}
fn has_link(view: &Value, from: &str, to: &str) -> bool {
    view["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .any(|link| link["from"] == from && link["to"] == to)
}

#[test]
fn removed_boxes_regroup_original_observations_without_excluding_them() {
    let baseline = view(&["--context", "both"]);
    let removed = view(&["--context", "both", "--remove", "dependency", "Dependency"]);
    assert_eq!(removed["view_removed"], json!(["crate::dependency"]));
    assert!(!has_node(&removed, "crate::dependency"));
    assert!(has_link(&removed, "@incoming", "crate::selected::Selected"));
    assert!(has_link(&removed, "crate::selected::Selected", "@outgoing"));
    assert_eq!(focus_evidence(&removed), focus_evidence(&baseline));
    assert!(removed.get("exclusions").is_none());
    let contents = view(&["--context", "both", "--remove", "Selected"]);
    assert!(!has_node(&contents, "crate::selected::Selected"));
    assert!(has_link(&contents, "@self", "crate::dependency"));
    assert!(has_link(&contents, "crate::dependency", "@self"));
    assert_eq!(contents["evidence"], baseline["evidence"]);
    let member = view(&["--expand", "Selected", "--remove", "value"]);
    let expanded = view(&["--expand", "Selected"]);
    assert!(!has_node(&member, "crate::selected::Selected::value"));
    assert!(has_link(&member, "crate::selected::Selected", "@outgoing"));
    assert_eq!(member["evidence"], expanded["evidence"]);
    let neighbor_contents = view(&[
        "--context",
        "both",
        "--context-expand",
        "dependency",
        "--remove",
        "Dependency",
    ]);
    assert!(has_node(&neighbor_contents, "crate::dependency"));
    assert!(!has_node(
        &neighbor_contents,
        "crate::dependency::Dependency"
    ));
    assert_eq!(neighbor_contents["evidence"], baseline["evidence"]);
    let excluded = view(&["--context", "both", "--exclude", "dependency"]);
    assert_ne!(excluded["evidence"], baseline["evidence"]);
    assert!(
        excluded["exclusions"]["removed_observations"]
            .as_u64()
            .unwrap()
            > 0
    );
}

#[test]
fn dismissing_one_direction_keeps_shared_neighbors_and_other_evidence() {
    let incoming = view(&["--context", "both", "--dismiss-context", "outgoing"]);
    assert_eq!(incoming["context"]["open"], json!(["incoming"]));
    assert_eq!(incoming["context"]["dismissed"], json!(["outgoing"]));
    assert!(has_node(&incoming, "crate::dependency"));
    assert!(has_link(
        &incoming,
        "crate::dependency",
        "crate::selected::Selected"
    ));
    assert!(!has_link(
        &incoming,
        "crate::selected::Selected",
        "crate::dependency"
    ));
    assert!(
        !incoming["roots"]
            .as_array()
            .unwrap()
            .contains(&json!("@outgoing"))
    );
    let outgoing = view(&[
        "--context",
        "both",
        "--context-expand",
        "dependency",
        "--dismiss-context",
        "incoming",
    ]);
    assert!(has_node(&outgoing, "crate::dependency::Dependency"));
    assert!(!has_node(&outgoing, "crate::consumer"));
    assert!(has_link(
        &outgoing,
        "crate::selected::Selected",
        "crate::dependency::Dependency"
    ));
    assert!(!has_link(
        &outgoing,
        "crate::dependency::Dependency",
        "crate::selected::Selected"
    ));
    let both = view(&[
        "--context",
        "both",
        "--context-expand",
        "dependency",
        "--dismiss-context",
        "both",
    ]);
    assert!(!has_node(&both, "crate::dependency"));
    assert_eq!(both["context"]["open"], json!([]));
    assert_eq!(
        both["coverage"]["unresolved_observations"],
        view(&[])["coverage"]["unresolved_observations"]
    );
    let restored = view(&[
        "--context",
        "both",
        "--dismiss-context",
        "both",
        "--dismiss-context",
        "none",
    ]);
    assert_eq!(restored, view(&["--context", "both"]));
}

#[test]
fn view_action_options_validate_and_html_preserves_the_full_snapshot() {
    for args in [
        vec!["--remove"],
        vec!["--remove", "missing"],
        vec!["--level", "selected", "--remove", "selected"],
        vec!["--level", "selected", "--remove", "crate"],
        vec!["--all", "--remove", "dependency"],
        vec!["--all", "--dismiss-context", "both"],
        vec!["--dismiss-context", "wrong"],
    ] {
        for format in ["html", "json"] {
            assert!(
                !run(&[&args[..], &["--format", format]].concat())
                    .status
                    .success(),
                "{args:?}, {format}"
            );
        }
    }
    let output = run(&[
        "--format",
        "html",
        "--level",
        "crate",
        "--focus",
        "selected",
        "--context",
        "both",
        "--remove",
        "dependency",
        "--dismiss-context",
        "incoming",
    ]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let data = text
        .split("<script id=\"snapshot\" type=\"application/json\">")
        .nth(1)
        .unwrap()
        .split("</script>")
        .next()
        .unwrap();
    let payload: Value = serde_json::from_str(data).unwrap();
    assert_eq!(
        payload["initial"]["view_removed"],
        json!(["crate::dependency"])
    );
    assert_eq!(
        payload["initial"]["context"]["dismissed"],
        json!(["incoming"])
    );
    assert!(
        payload["snapshot"]["elements"]
            .get("crate::dependency")
            .is_some()
    );
    let all: Value = serde_json::from_slice(&run(&["--format", "json", "--all"]).stdout).unwrap();
    assert_eq!(payload["snapshot"], all["snapshot"]);
}
