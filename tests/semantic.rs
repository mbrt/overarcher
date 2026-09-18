use serde_json::{Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);
// Each analysis loads a compiler database, including the sysroot.
static ANALYSIS: Mutex<()> = Mutex::new(());

struct Workspace(PathBuf);

impl Workspace {
    fn copy(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "overarcher-semantic-{name}-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/semantic")
            .join(name);
        copy_directory(&source, &root);
        Self(root)
    }

    fn analyze(&self, args: &[&str]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_overarcher"))
            .arg(&self.0)
            .args(["--semantic", "--all", "--format", "json"])
            .args(args)
            .env("CARGO_TARGET_DIR", self.0.join("target"))
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "semantic analysis {args:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "invalid JSON: {error}\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        assert_eq!(report["analysis"], "semantic");
        assert_eq!(report["snapshot"]["analysis"]["backend"], "rust-analyzer");
        assert_eq!(report["snapshot"]["analysis"]["version"], "0.0.352");
        assert_eq!(
            report["snapshot"]["analysis"]["patches"],
            serde_json::json!(["local-derived-bodies"])
        );
        assert!(report["snapshot"]["analysis"]["complete"].is_boolean());
        report
    }

    fn write(&self, path: &str, contents: &str) {
        fs::write(self.0.join(path), contents).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_directory(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let destination = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_directory(&entry.path(), &destination);
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}

fn elements(report: &Value) -> &Map<String, Value> {
    report["snapshot"]["elements"].as_object().unwrap()
}

fn uses(report: &Value) -> &[Value] {
    report["snapshot"]["uses"].as_array().unwrap()
}

fn named<'a>(report: &'a Value, name: &str) -> Vec<&'a Value> {
    elements(report)
        .values()
        .filter(|element| element["name"] == name)
        .collect()
}

fn source_is(value: &Value, file: &str) -> bool {
    value["source"]["file"]
        .as_str()
        .is_some_and(|source| Path::new(source).ends_with(file))
}

fn endpoint_has_name(report: &Value, id: Option<&str>, name: &str) -> bool {
    let mut id = id;
    let mut remaining = elements(report).len() + 1;
    while let Some(current) = id {
        assert!(remaining > 0, "cycle in element containment at {current}");
        remaining -= 1;
        let Some(element) = elements(report).get(current) else {
            return false;
        };
        if element["name"] == name {
            return true;
        }
        id = element["parent"].as_str();
    }
    false
}

fn from_owner(report: &Value, usage: &Value, name: &str) -> bool {
    endpoint_has_name(
        report,
        usage["member"].as_str().or(usage["from"].as_str()),
        name,
    )
}

fn target<'a>(report: &'a Value, usage: &Value) -> Option<&'a Value> {
    usage["target_member"]
        .as_str()
        .or(usage["to"].as_str())
        .and_then(|id| elements(report).get(id))
}

fn edge<'a>(report: &'a Value, owner: &str, kind: &str, target_name: &str) -> &'a Value {
    uses(report)
        .iter()
        .find(|usage| {
            from_owner(report, usage, owner)
                && usage["kind"] == kind
                && target(report, usage).is_some_and(|target| target["name"] == target_name)
        })
        .unwrap_or_else(|| {
            let observed: Vec<_> = uses(report)
                .iter()
                .filter(|usage| from_owner(report, usage, owner))
                .collect();
            panic!("missing {owner} -> {target_name} ({kind}); observed: {observed:#?}")
        })
}

fn assert_source_line(workspace: &Workspace, usage: &Value, file: &str, snippet: &str) {
    assert!(source_is(usage, file), "wrong evidence file: {usage:#?}");
    let source = workspace.read(file);
    let expected = source
        .lines()
        .enumerate()
        .find(|(_, line)| line.contains(snippet))
        .unwrap()
        .0
        + 1;
    assert_eq!(usage["source"]["line"], expected, "{usage:#?}");
}

fn assert_runtime(report: &Value, selected: &str, excluded: &str, file: &str) {
    assert!(!named(report, selected).is_empty());
    assert!(named(report, excluded).is_empty());
    let usage = edge(report, "choose_runtime", "call", "selected_mode");
    assert!(source_is(target(report, usage).unwrap(), file));
}

#[test]
fn semantic_observes_members_impl_bodies_globs_values_and_macro_expansions() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("core");
    let consumer = "consumer/src/lib.rs";
    // Ordinary syntax nesting must not consume the macro-expansion depth limit.
    let nested_call = format!(
        "{}semantic_provider::records::make_record(){}",
        "(".repeat(160),
        ")".repeat(160)
    );
    workspace.write(
        consumer,
        &format!(
            "{}\n#[allow(unused_parens)]\npub fn deep_ordinary_source() -> Record {{\n    {nested_call}\n}}\n",
            workspace.read(consumer)
        ),
    );
    let report = workspace.analyze(&[]);

    let call = edge(&report, "direct_edges", "method_call", "amount");
    assert_source_line(&workspace, call, consumer, "record.amount() + record.value");
    assert!(endpoint_has_name(
        &report,
        call["target_member"].as_str(),
        "Record"
    ));
    assert_source_line(
        &workspace,
        edge(&report, "direct_edges", "field_access", "value"),
        consumer,
        "record.amount() + record.value",
    );
    assert_source_line(
        &workspace,
        edge(&report, "Reader", "method_call", "amount"),
        consumer,
        "self.record.amount()",
    );
    assert_source_line(
        &workspace,
        edge(&report, "external_method", "method_call", "is_empty"),
        consumer,
        "value.is_empty()",
    );

    for owner in ["dynamic_dispatch", "generic_dispatch"] {
        let call = edge(&report, owner, "method_call", "read_value");
        assert!(endpoint_has_name(
            &report,
            call["target_member"].as_str().or(call["to"].as_str()),
            "ReadValue"
        ));
        assert!(source_is(
            target(&report, call).unwrap(),
            "provider/src/records.rs"
        ));
    }
    for owner in ["generic_identity", "generic_dispatch", "local_shadow"] {
        assert!(!named(&report, owner).is_empty());
        assert!(
            uses(&report)
                .iter()
                .filter(|usage| from_owner(&report, usage, owner))
                .all(|usage| usage["resolution"] != "unresolved"),
            "known generic/local bindings were counted as unresolved in {owner}"
        );
    }
    for (spelling, resolution) in [("T", "generic_parameter"), ("value", "local_binding")] {
        assert!(
            uses(&report).iter().any(|usage| {
                from_owner(&report, usage, "generic_identity")
                    && usage["spelling"] == spelling
                    && usage["resolution"] == resolution
            }),
            "a known binding was dropped instead of classified: {spelling}"
        );
    }
    assert!(
        uses(&report)
            .iter()
            .filter(|usage| from_owner(&report, usage, "local_shadow"))
            .all(
                |usage| target(&report, usage).is_none_or(|target| target["name"] != "make_record")
            ),
        "a local closure was incorrectly resolved to the imported function"
    );

    for owner in ["via_private_glob", "via_block_glob"] {
        let usage = edge(&report, owner, "call", "make_record");
        assert!(source_is(
            target(&report, usage).unwrap(),
            "provider/src/records.rs"
        ));
    }
    edge(&report, "via_enum_glob", "value", "Production");
    for target_name in ["DEFAULT_AMOUNT", "STATIC_AMOUNT", "make_record"] {
        edge(&report, "value_paths", "value", target_name);
    }

    let expanded = edge(&report, "through_macro", "method_call", "amount");
    assert!(
        source_is(expanded, consumer),
        "macro evidence lost its source: {expanded:#?}"
    );
    assert!(
        expanded["source"]["line"]
            .as_u64()
            .is_some_and(|line| line > 0)
    );

    // The derived body calls the field's handwritten implementation, even
    // though nothing in the fixture explicitly invokes CloneHolder::clone.
    let derived = edge(&report, "CloneHolder", "method_call", "clone");
    assert_eq!(derived["resolution"], "semantic");
    assert_eq!(derived["source_precision"], "macro_callsite");
    assert!(endpoint_has_name(
        &report,
        derived["target_member"].as_str(),
        "CloneLeaf"
    ));
    assert_source_line(
        &workspace,
        derived,
        "provider/src/derived.rs",
        "pub leaf: CloneLeaf",
    );
    assert_source_line(
        &workspace,
        target(&report, derived).unwrap(),
        "provider/src/derived.rs",
        "fn clone(&self)",
    );

    let deep = edge(&report, "deep_ordinary_source", "call", "make_record");
    assert_eq!(deep["resolution"], "semantic");
    assert_eq!(deep["source_precision"], "exact");
    assert_source_line(&workspace, deep, consumer, &nested_call);
    assert!(
        uses(&report).iter().all(|usage| {
            target(&report, usage).is_none_or(|target| target["name"] != "UnusedImport")
        }),
        "an unused import created an actual-use relationship"
    );

    // Every concrete endpoint must stay navigable in the complete snapshot.
    for usage in uses(&report) {
        for endpoint in ["from", "to", "member", "target_member"] {
            if let Some(id) = usage[endpoint].as_str() {
                assert!(
                    elements(&report).contains_key(id),
                    "dangling {endpoint}: {usage:#?}"
                );
            }
        }
    }
    assert_eq!(
        report["snapshot"]["analysis"]["complete"], true,
        "the core fixture has no deliberate gaps: {:#?}",
        report["snapshot"]["limitations"]
    );
}

#[test]
fn semantic_selects_cfg_and_features_without_importing_test_or_fuzz_code() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("core");
    let native = workspace.analyze(&[]);
    assert_runtime(
        &native,
        "NativeSelection",
        "SimulationSelection",
        "provider/src/runtime/native.rs",
    );
    for name in [
        "UnitTestOnly",
        "IntegrationTestOnly",
        "DetachedFuzzOnly",
        "feature_active",
        "from_feature_binary",
    ] {
        assert!(
            named(&native, name).is_empty(),
            "excluded code was inventoried: {name}"
        );
    }
    for (name, file) in [
        ("from_binary", "consumer/src/main.rs"),
        ("from_example", "consumer/examples/inspect.rs"),
        ("from_benchmark", "consumer/benches/measure.rs"),
    ] {
        assert!(
            named(&native, name)
                .iter()
                .any(|element| source_is(element, file)),
            "selected target missing: {name}"
        );
    }
    edge(&native, "from_benchmark", "method_call", "amount");
    edge(&native, "from_example", "method_call", "amount");

    let simulation = workspace.analyze(&["--all-features", "--cfg", "sim"]);
    assert_runtime(
        &simulation,
        "SimulationSelection",
        "NativeSelection",
        "provider/src/runtime/sim.rs",
    );
    assert!(!named(&simulation, "feature_active").is_empty());
    edge(&simulation, "from_feature_binary", "call", "feature_active");
    for name in ["UnitTestOnly", "IntegrationTestOnly", "DetachedFuzzOnly"] {
        assert!(
            named(&simulation, name).is_empty(),
            "excluded code was inventoried: {name}"
        );
    }

    let feature = workspace.analyze(&["--features", "extra"]);
    assert_runtime(
        &feature,
        "NativeSelection",
        "SimulationSelection",
        "provider/src/runtime/native.rs",
    );
    edge(&feature, "from_feature_binary", "call", "feature_active");
}

#[test]
fn semantic_keeps_an_unresolved_call_visible_in_partial_output() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("core");
    let file = "consumer/src/lib.rs";
    workspace.write(
        file,
        &format!(
            "{}\npub fn missing_target() {{ missing_provider::unavailable(); }}\n",
            workspace.read(file)
        ),
    );
    let report = workspace.analyze(&[]);
    let missing = uses(&report)
        .iter()
        .find(|usage| from_owner(&report, usage, "missing_target") && usage["kind"] == "call")
        .expect("the unresolved call must remain an observation");
    assert!(missing["to"].is_null());
    assert_eq!(missing["resolution"], "unresolved");
    assert_source_line(&workspace, missing, file, "missing_provider::unavailable()");
    assert_eq!(report["snapshot"]["analysis"]["complete"], false);
    edge(&report, "direct_edges", "method_call", "amount");
}

#[test]
fn semantic_exposes_unsupported_lexical_macro_shadowing() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("shadowing");
    let check = Command::new("cargo")
        .args(["check", "--offline", "--locked"])
        .current_dir(&workspace.0)
        .env("CARGO_TARGET_DIR", workspace.0.join("target"))
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "the compiler must confirm the fixture's lexical bindings:\n{}",
        String::from_utf8_lossy(&check.stderr)
    );

    let report = workspace.analyze(&["--allow-build"]);
    assert_eq!(report["snapshot"]["analysis"]["complete"], false);
    for owner in [
        "module_before",
        "module_after",
        "local_scope",
        "nested_before",
        "nested_after",
        "before_import_shadow",
        "generated_before",
    ] {
        let unresolved: Vec<_> = uses(&report)
            .iter()
            .filter(|usage| {
                from_owner(&report, usage, owner)
                    && usage["kind"] == "macro"
                    && usage["resolution"] == "unresolved"
            })
            .collect();
        assert!(!unresolved.is_empty(), "missing shadowing gap for {owner}");
        for usage in unresolved {
            assert!(usage["to"].is_null());
            assert!(usage["reason"].as_str().unwrap().contains("lexical macro"));
            assert!(source_is(usage, "src/lib.rs"));
        }
        assert!(
            !uses(&report)
                .iter()
                .any(|usage| from_owner(&report, usage, owner) && usage["kind"] == "call"),
            "unsupported macro bodies must not contribute guessed calls for {owner}"
        );
    }
    edge(&report, "unshadowed_control", "call", "one");
    edge(&report, "qualified_control", "call", "one");
    edge(&report, "qualified_control", "call", "two");
    edge(&report, "after_import_shadow", "call", "two");
    edge(&report, "generated_after", "call", "two");
}

#[test]
fn semantic_preserves_expansion_identity_and_collects_implicit_uses() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("review");
    let report = workspace.analyze(&["--allow-build"]);
    let file = "app/src/lib.rs";

    // Two derives introduce identically named methods at the same input span.
    // Their callers and distinct generated bodies must stay connected.
    let first = target(&report, edge(&report, "first", "call", "ping")).unwrap();
    let second = target(&report, edge(&report, "second", "call", "ping")).unwrap();
    assert_ne!(first["id"], second["id"]);
    for (method, callee, other) in [(first, "one", "two"), (second, "two", "one")] {
        let body: Vec<_> = uses(&report)
            .iter()
            .filter(|usage| usage["member"] == method["id"] && usage["kind"] == "call")
            .collect();
        assert!(body.iter().any(|usage| {
            target(&report, usage).is_some_and(|target| target["name"] == callee)
        }));
        assert!(
            !body.iter().any(|usage| {
                target(&report, usage).is_some_and(|target| target["name"] == other)
            })
        );
    }
    let inner_a = target(&report, edge(&report, "nested_a", "call", "inner")).unwrap();
    let inner_b = target(&report, edge(&report, "nested_b", "call", "inner")).unwrap();
    assert_ne!(inner_a["id"], inner_b["id"]);
    for (inner, callee) in [(inner_a, "one"), (inner_b, "two")] {
        assert!(uses(&report).iter().any(|usage| {
            usage["from"] == inner["id"]
                && usage["kind"] == "call"
                && target(&report, usage).is_some_and(|target| target["name"] == callee)
        }));
    }

    let anonymous_call = |name: &str| {
        uses(&report)
            .iter()
            .find(|usage| {
                usage["kind"] == "call"
                    && target(&report, usage).is_some_and(|target| target["name"] == name)
            })
            .unwrap()
    };
    let one = anonymous_call("constant_one");
    let two = anonymous_call("constant_two");
    assert_eq!(one["source"], two["source"]);
    assert_ne!(one["from"], two["from"]);
    for usage in [one, two] {
        let owner = &elements(&report)[usage["from"].as_str().unwrap()];
        assert_eq!(owner["kind"], "constant");
        assert_eq!(owner["name"], "<anonymous const>");
        assert_eq!(
            uses(&report)
                .iter()
                .filter(|other| other["from"] == usage["from"] && other["kind"] == "call")
                .count(),
            1,
            "anonymous constants must retain their individual bodies"
        );
    }

    for name in ["Marker", "Associated", "u8"] {
        let paths: Vec<_> = uses(&report)
            .iter()
            .filter(|usage| {
                from_owner(&report, usage, "qualified_types")
                    && target(&report, usage).is_some_and(|target| target["name"] == name)
            })
            .collect();
        assert!(!paths.is_empty(), "missing qualified type {name}");
        assert!(
            paths
                .iter()
                .all(|usage| { matches!(usage["kind"].as_str(), Some("type" | "signature")) }),
            "a qualified type was recorded as a call or value: {paths:#?}"
        );
    }
    assert!(uses(&report).iter().any(|usage| {
        from_owner(&report, usage, "turbofish_types")
            && usage["kind"] == "type"
            && target(&report, usage).is_some_and(|target| target["name"] == "Marker")
    }));
    edge(&report, "turbofish_types", "call", "new");

    for (owner, method, receiver) in [
        ("implicit_for", "into_iter", "Iter"),
        ("implicit_for", "next", "Cursor"),
        ("generic_for", "into_iter", "IntoIterator"),
        ("generic_for", "next", "Iterator"),
        ("awaiting", "into_future", "ReadyValue"),
        ("awaiting", "poll", "FutureValue"),
        ("residual", "branch", "Result"),
        ("residual", "from_residual", "Result"),
        ("implicit_deref", "deref", "Wrapper"),
        ("implicit_deref_mut", "deref_mut", "Wrapper"),
    ] {
        let usage = edge(&report, owner, "operator", method);
        assert!(
            endpoint_has_name(&report, usage["target_member"].as_str(), receiver),
            "wrong implicit method endpoint: {usage:#?}"
        );
        assert!(source_is(usage, file));
    }
    for (owner, receiver, expected) in [
        ("destructure", "Triple", vec!["0", "1", "2"]),
        ("destructure_rest", "Payload", vec!["0", "3"]),
    ] {
        let mut fields: Vec<_> = uses(&report)
            .iter()
            .filter(|usage| {
                from_owner(&report, usage, owner)
                    && usage["kind"] == "field_access"
                    && endpoint_has_name(&report, usage["target_member"].as_str(), receiver)
            })
            .map(|usage| {
                let field = target(&report, usage).unwrap();
                assert_eq!(field["kind"], "field");
                field["name"].as_str().unwrap()
            })
            .collect();
        fields.sort_unstable();
        fields.dedup();
        assert_eq!(fields, expected, "wrong tuple fields for {owner}");
    }

    let formatted = |owner: &str| -> Vec<&Value> {
        uses(&report)
            .iter()
            .filter(|usage| {
                from_owner(&report, usage, owner)
                    && usage["kind"] == "operator"
                    && target(&report, usage).is_some_and(|target| target["name"] == "fmt")
            })
            .collect()
    };
    let formatting = formatted("formatting");
    assert_eq!(
        formatting.len(),
        2,
        "width and precision must not dispatch fmt"
    );
    let mut methods = std::collections::BTreeSet::new();
    for usage in formatting {
        let method = target(&report, usage).unwrap();
        assert!(endpoint_has_name(&report, method["id"].as_str(), "Show"));
        methods.insert(method["source"]["line"].as_u64().unwrap());
        assert_source_line(&workspace, usage, file, "{s:width$.precision$} {s:?}");
    }
    for snippet in [
        "fn fmt(&self, display_formatter:",
        "fn fmt(&self, debug_formatter:",
    ] {
        let line = workspace
            .read(file)
            .lines()
            .position(|line| line.contains(snippet))
            .unwrap()
            + 1;
        assert!(
            methods.contains(&(line as u64)),
            "missing handwritten {snippet}"
        );
    }
    for name in ["s", "width", "precision"] {
        let capture = uses(&report)
            .iter()
            .find(|usage| {
                from_owner(&report, usage, "formatting")
                    && usage["kind"] == "value"
                    && usage["spelling"] == name
                    && usage["resolution"] == "local_binding"
            })
            .unwrap_or_else(|| panic!("missing captured formatting name {name}"));
        assert_source_line(&workspace, capture, file, "{s:width$.precision$} {s:?}");
    }
    let named = formatted("formatting_named");
    assert_eq!(named.len(), 1);
    assert!(endpoint_has_name(
        &report,
        named[0]["target_member"].as_str(),
        "Named"
    ));
    assert!(
        !uses(&report).iter().any(|usage| {
            from_owner(&report, usage, "formatting_named")
                && usage["spelling"] == "s"
                && usage["resolution"] == "local_binding"
        }),
        "explicit named arguments must override same-named locals"
    );
    let raw_named = formatted("formatting_named_raw");
    assert_eq!(raw_named.len(), 1);
    assert!(endpoint_has_name(
        &report,
        raw_named[0]["target_member"].as_str(),
        "Named"
    ));
    assert!(!uses(&report).iter().any(|usage| {
        from_owner(&report, usage, "formatting_named_raw")
            && usage["spelling"] == "type"
            && usage["resolution"] == "local_binding"
    }));
    for owner in [
        "formatting_positional",
        "formatting_star",
        "formatting_concat",
        "formatting_multiline",
        "formatting_escaped",
    ] {
        let methods = formatted(owner);
        assert_eq!(methods.len(), 1, "wrong formatting dispatch for {owner}");
        assert_source_line(
            &workspace,
            target(&report, methods[0]).unwrap(),
            file,
            "fn fmt(&self, display_formatter:",
        );
    }
    let multiline_capture = uses(&report)
        .iter()
        .find(|usage| {
            from_owner(&report, usage, "formatting_multiline")
                && usage["spelling"] == "s"
                && usage["resolution"] == "local_binding"
        })
        .unwrap();
    assert_source_line(&workspace, multiline_capture, file, "capture:{s}");
    let generic = formatted("formatting_generic");
    assert_eq!(generic.len(), 1);
    assert!(endpoint_has_name(
        &report,
        generic[0]["target_member"].as_str(),
        "Display"
    ));
    assert_eq!(formatted("formatting_styles").len(), 9);

    assert_eq!(
        report["snapshot"]["analysis"]["complete"], true,
        "valid review fixture has missing coverage: {:#?}",
        report["snapshot"]["limitations"]
    );
    assert!(
        uses(&report)
            .iter()
            .all(|usage| usage["resolution"] != "unresolved")
    );
}

#[test]
fn semantic_build_and_proc_macro_execution_requires_each_invocations_opt_in() {
    let _analysis = ANALYSIS.lock().unwrap_or_else(|error| error.into_inner());
    let workspace = Workspace::copy("execution");
    let file = "generated/src/lib.rs";
    let proc_marker = workspace.0.join("proc-macro-executed");
    let build_marker = workspace.0.join("generated/build-executed");
    workspace.write(
        file,
        &workspace.read(file).replace(
            "\"@PROC_MARKER@\"",
            &serde_json::to_string(proc_marker.to_str().unwrap()).unwrap(),
        ),
    );

    let disabled = workspace.analyze(&[]);
    assert!(
        !build_marker.exists(),
        "analysis ran a build script without opt-in"
    );
    assert!(
        !proc_marker.exists(),
        "analysis ran a proc macro without opt-in"
    );
    assert!(
        !named(&disabled, "use_generated").is_empty(),
        "partial analysis lost handwritten source"
    );
    assert_eq!(disabled["snapshot"]["analysis"]["complete"], false);
    assert!(
        uses(&disabled).iter().any(|usage| {
            from_owner(&disabled, usage, "use_generated")
                && usage["kind"] == "method_call"
                && usage["resolution"] == "unresolved"
        }),
        "disabled expansion caused a handwritten use to disappear"
    );

    let enabled = workspace.analyze(&["--allow-build"]);
    assert!(
        build_marker.exists(),
        "build-script loading did not execute the fixture"
    );
    assert!(
        proc_marker.exists(),
        "proc-macro expansion did not execute the fixture"
    );
    assert!(!named(&enabled, "BuildGenerated").is_empty());
    assert!(!named(&enabled, "MacroGenerated").is_empty());
    assert_source_line(
        &workspace,
        edge(&enabled, "use_generated", "method_call", "generated_value"),
        file,
        "record.generated_value()",
    );

    fs::remove_file(&proc_marker).unwrap();
    fs::remove_file(&build_marker).unwrap();
    workspace.analyze(&[]);
    assert!(
        !build_marker.exists(),
        "cached build outputs bypassed a new invocation's policy"
    );
    assert!(
        !proc_marker.exists(),
        "cached proc-macro outputs bypassed a new invocation's policy"
    );
}
