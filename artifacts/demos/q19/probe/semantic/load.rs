//! Load one Cargo configuration and select unambiguous target contexts.

use std::collections::{HashSet, hash_map::DefaultHasher};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use ra_ap_base_db::{CrateBuilderId, CrateGraphBuilder, ProcMacroLoadingError, ProcMacroPaths};
use ra_ap_cfg::{CfgAtom, CfgDiff};
use ra_ap_hir::{Crate, ProcMacrosBuilder};
use ra_ap_ide_db::{ChangeWithProcMacros, RootDatabase};
use ra_ap_intern::Symbol;
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice};
use ra_ap_proc_macro_api::ProcMacroClient;
use ra_ap_project_model::{
    CargoConfig, CargoFeatures, ProjectManifest, ProjectWorkspace, ProjectWorkspaceKind,
    RustLibSource, TargetDirectoryConfig, TargetKind,
};
use ra_ap_span::{Edition, FileId};
use ra_ap_vfs::{AbsPath, AbsPathBuf, FileExcluded, Vfs, VfsPath};

#[derive(Clone, Debug, Default, Hash)]
pub struct Options {
    pub allow_build: bool,
    pub all_features: bool,
    pub features: Vec<String>,
    pub cfg: Vec<String>,
    pub target: Option<String>,
    /// Exact target IDs or unambiguous Cargo target names; empty selects all.
    pub cargo_targets: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub id: String,
    pub package: String,
    pub name: String,
    pub kind: String,
    pub root_path: PathBuf,
    pub root_file: FileId,
    pub edition: Edition,
    pub active_features: Vec<String>,
    pub effective_cfgs: Vec<String>,
    graph_id: CrateBuilderId,
}

pub struct Workspace {
    pub db: RootDatabase,
    pub vfs: Vfs,
    pub source_root: PathBuf,
    pub configuration: Vec<String>,
    pub notes: Vec<String>,
    targets: Vec<Target>,
    graph: CrateGraphBuilder,
    proc_macros: ProcMacroPaths,
    // The process must outlive all semantic queries that can expand macros.
    proc_macro_server: Option<ProcMacroClient>,
    allow_build: bool,
}

impl Workspace {
    pub fn targets(&self) -> &[Target] {
        &self.targets
    }

    /// Install this target and its dependencies before constructing `Semantics`.
    ///
    /// Source shared by different targets otherwise resolves in the first crate
    /// rust-analyzer finds. Queries and HIR handles must not cross selections.
    pub fn select_target(&mut self, target: &Target) -> Result<Crate> {
        let owned = self
            .targets
            .iter()
            .find(|candidate| candidate.id == target.id)
            .context("target does not belong to this workspace")?;
        if owned != target {
            bail!("target belongs to a different loaded workspace");
        }

        let mut graph = self.graph.clone();
        let keep: Vec<_> = graph.transitive_deps(target.graph_id).collect();
        let remap = graph.remove_crates_except(&keep);
        let mut proc_macros = ProcMacrosBuilder::default();
        for (old_id, path) in &self.proc_macros {
            let Some(new_id) = remap[old_id.into_raw().into_u32() as usize] else {
                continue;
            };
            let result = if !self.allow_build {
                Err(ProcMacroLoadingError::Disabled)
            } else {
                path.clone()
                    .and_then(|(_, path)| match &self.proc_macro_server {
                        Some(server) => ra_ap_load_cargo::load_proc_macro(server, &path, &[]),
                        None => Err(ProcMacroLoadingError::ProcMacroSrvError(
                            "proc-macro server unavailable".into(),
                        )),
                    })
            };
            if let Err(error) = &result {
                let name = self.graph[*old_id]
                    .extra
                    .display_name
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_else(|| format!("{old_id:?}"));
                if matches!(error, ProcMacroLoadingError::NotYetBuilt) {
                    // Cargo metadata can retain dependencies without a compiled
                    // artifact. Keep the loading error in the database so an
                    // enabled invocation still produces an expansion diagnostic.
                    push_note(
                        &mut self.configuration,
                        format!(
                            "Procedural macro crate {name}: no compiled artifact available ({error}); enabled invocations are checked during extraction"
                        ),
                    );
                } else {
                    push_note(
                        &mut self.notes,
                        format!("Procedural macro crate {name}: {error}"),
                    );
                }
            }
            proc_macros.insert(new_id, result);
        }

        let mut change = ChangeWithProcMacros::default();
        change.set_crate_graph(graph);
        change.set_proc_macros(proc_macros);
        self.db.apply_change(change);
        let mut matches = Crate::all(&self.db).into_iter().filter(|krate| {
            krate.root_file(&self.db) == target.root_file
                && krate
                    .display_name(&self.db)
                    .is_some_and(|name| name.canonical_name().as_str() == target.name.as_str())
        });
        let selected = matches
            .next()
            .context("selected target is absent from its crate graph")?;
        if matches.next().is_some() {
            bail!("more than one crate matches target {}", target.id);
        }
        Ok(selected)
    }
}

pub fn load(input: &Path, options: &Options) -> Result<Workspace> {
    let input = input
        .canonicalize()
        .with_context(|| format!("opening {}", input.display()))?;
    let manifest = ProjectManifest::discover_single(&AbsPathBuf::assert_utf8(input))?;
    if !matches!(manifest, ProjectManifest::CargoToml(_)) {
        bail!("semantic analysis currently requires a Cargo workspace");
    }
    let input_root = manifest.manifest_path().parent();
    let rustc = rustc_version(input_root.as_ref())?;
    let host = rustc
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .context("rustc did not report its host target")?;
    let target = options.target.as_deref().unwrap_or(host).to_owned();
    let cfgs: Vec<_> = options
        .cfg
        .iter()
        .map(|value| parse_cfg(value))
        .collect::<Result<_>>()?;
    if cfgs
        .iter()
        .any(|atom| matches!(atom, CfgAtom::Flag(name) if name.as_str() == "test"))
    {
        bail!("cfg(test) is excluded from semantic reports; remove --cfg test");
    }

    let mut config = CargoConfig {
        all_targets: true,
        features: if options.all_features {
            CargoFeatures::All
        } else {
            CargoFeatures::Selected {
                features: options.features.clone(),
                no_default_features: false,
            }
        },
        target: Some(target.clone()),
        sysroot: Some(RustLibSource::Discover),
        no_deps: false,
        set_test: false,
        wrap_rustc_in_build_scripts: false,
        extra_args: vec!["--locked".into()],
        metadata_extra_args: vec!["--locked".into()],
        ..CargoConfig::default()
    };
    // Cargo check uses the development profile, whereas RA's cfg query adds -O.
    // Keep debug-only source in the same configuration as our build outputs.
    let mut enabled = cfgs;
    enabled.push(CfgAtom::Flag(Symbol::intern("debug_assertions")));
    config.cfg_overrides.global =
        CfgDiff::new(enabled, vec![CfgAtom::Flag(Symbol::intern("test"))]);
    let mut configuration = vec![
        "backend: rust-analyzer libraries 0.0.352".into(),
        format!("toolchain: {}", rustc.trim().replace('\n', "; ")),
        format!("host: {host}; analysis target: {target}"),
        "scope: workspace Cargo targets excluding integration tests and cfg(test); benchmarks included".into(),
        format!("features: {:?}", config.features),
        format!("explicit cfgs: {:?}; cfg(test): false; debug_assertions: true", options.cfg),
        format!("build scripts and procedural macros: {}", options.allow_build),
        format!("requested Cargo target roots: {:?}; an empty selection includes every non-test target available for the selected features", options.cargo_targets),
        "Cargo target root selection is applied after workspace metadata loading; workspace-wide feature unification and dependencies are retained".into(),
    ];
    let rustflags = effective_rustflags(&options.cfg)?;
    if let Some(flags) = rustflags {
        configuration.push(format!(
            "CARGO_ENCODED_RUSTFLAGS: {}",
            flags.replace('\x1f', " ")
        ));
        config
            .extra_env
            .insert("CARGO_ENCODED_RUSTFLAGS".into(), Some(flags));
        config.extra_env.insert("RUSTFLAGS".into(), None);
    }
    let mut hasher = DefaultHasher::new();
    manifest.manifest_path().as_str().hash(&mut hasher);
    // Root selection changes analysis scope, not workspace build outputs.
    options.allow_build.hash(&mut hasher);
    options.all_features.hash(&mut hasher);
    options.features.hash(&mut hasher);
    options.cfg.hash(&mut hasher);
    options.target.hash(&mut hasher);
    rustc.hash(&mut hasher);
    config
        .extra_env
        .get("CARGO_ENCODED_RUSTFLAGS")
        .hash(&mut hasher);
    let target_dir = std::env::temp_dir()
        .join("overarcher-semantic")
        .join(format!("{:016x}", hasher.finish()));
    config.target_dir_config = TargetDirectoryConfig::Directory(
        target_dir
            .to_str()
            .context("analysis cache path is not UTF-8")?
            .into(),
    );
    configuration.push(format!("build output: {}", target_dir.display()));

    let progress = |message: String| eprintln!("semantic: {message}");
    let mut project = ProjectWorkspace::load(manifest, &config, &progress)?;
    let source_root = PathBuf::from(project.workspace_root().as_str());
    let mut notes = Vec::new();
    if let ProjectWorkspaceKind::Cargo {
        error: Some(error), ..
    } = &project.kind
    {
        notes.push(format!(
            "Cargo dependency metadata is incomplete: {error:#}"
        ));
    }
    if let Some(error) = project.sysroot.error() {
        notes.push(format!("Rust sysroot is incomplete: {error}"));
    }
    if let Some(error) = project.sysroot.metadata_error() {
        notes.push(format!("Rust sysroot metadata is incomplete: {error}"));
    }
    if project.sysroot.is_rust_lib_src_empty() {
        notes.push("Rust standard-library source is unavailable".into());
    }
    if let Err(error) = &project.target {
        notes.push(format!("Target data layout is unavailable: {error}"));
    }
    if target != host {
        notes.push("rust-analyzer applies the analysis target's configuration to host build/proc-macro crates too; cross-compilation contexts are approximate".into());
    }
    if options.allow_build {
        match project.run_build_scripts(&config, &progress) {
            Ok(scripts) => {
                if let Some(error) = scripts.error() {
                    notes.push(format!(
                        "Build-script/proc-macro compilation is incomplete: {error}"
                    ));
                }
                project.set_build_scripts(scripts);
            }
            Err(error) => notes.push(format!("Build-script/proc-macro loading failed: {error:#}")),
        }
    }
    let load_config = LoadCargoConfig {
        load_out_dirs_from_check: options.allow_build,
        with_proc_macro_server: if options.allow_build {
            ProcMacroServerChoice::Sysroot
        } else {
            ProcMacroServerChoice::None
        },
        prefill_caches: false,
        num_worker_threads: 2,
        proc_macro_processes: 1,
    };
    let (db, vfs, proc_macro_server) =
        ra_ap_load_cargo::load_workspace(project.clone(), &config.extra_env, &load_config)?;
    let (graph, proc_macros) =
        project.to_crate_graph(&mut |path| file_id(&vfs, path), &config.extra_env);
    let ProjectWorkspaceKind::Cargo { cargo, .. } = &project.kind else {
        bail!("loaded project is not a Cargo workspace");
    };
    let mut eligible_targets = Vec::new();
    for package in cargo.packages().filter(|package| cargo[*package].is_member) {
        let package_data = &cargo[package];
        for target_index in &package_data.targets {
            let target = &cargo[*target_index];
            let kind = target_kind(target.kind);
            let id = format!("{}::{kind}::{}", package_data.name, target.name);
            if target.kind == TargetKind::Test {
                configuration.push(format!("excluded by scope: {id}"));
                continue;
            }
            let missing: Vec<_> = target
                .required_features
                .iter()
                .filter(|feature| !package_data.active_features.contains(feature))
                .collect();
            if !missing.is_empty() {
                configuration.push(format!(
                    "excluded by configuration: {id}; required features {missing:?}"
                ));
                continue;
            }
            eligible_targets.push((package, *target_index, id));
        }
    }
    let available_targets: Vec<_> = eligible_targets
        .iter()
        .map(|(_, target, id)| (id.clone(), cargo[*target].name.clone()))
        .collect();
    let selected_ids = requested_target_ids(&options.cargo_targets, &available_targets)?;
    let mut targets = Vec::new();
    for (package, target_index, id) in eligible_targets {
        let package_data = &cargo[package];
        let target = &cargo[target_index];
        let kind = target_kind(target.kind);
        if selected_ids
            .as_ref()
            .is_some_and(|selected| !selected.contains(&id))
        {
            configuration.push(format!("excluded by requested target selection: {id}"));
            continue;
        }
        let Some(root_file) = file_id(&vfs, &target.root) else {
            notes.push(format!(
                "Target {id} source is unavailable: {}",
                target.root
            ));
            continue;
        };
        let matching: Vec<_> = graph
            .iter()
            .filter(|graph_id| {
                graph[*graph_id].basic.root_file_id == root_file
                    && graph[*graph_id]
                        .extra
                        .display_name
                        .as_ref()
                        .is_some_and(|name| name.canonical_name().as_str() == target.name.as_str())
            })
            .collect();
        let [graph_id] = matching.as_slice() else {
            notes.push(format!(
                "Target {id} has {} matching semantic crate contexts",
                matching.len()
            ));
            continue;
        };
        let mut active_features = package_data.active_features.clone();
        active_features.sort();
        let mut effective_cfgs: Vec<_> = (&graph[*graph_id].cfg_options)
            .into_iter()
            .map(ToString::to_string)
            .collect();
        effective_cfgs.sort();
        // Build-script cfg output is applied after RA's cfg overrides.
        if effective_cfgs.iter().any(|cfg| cfg == "test") {
            notes.push(format!(
                    "Target {id} enables cfg(test) through build output; its required non-test context is unavailable"
                ));
            continue;
        }
        configuration.push(format!(
            "target {id}: {}; features {active_features:?}; cfg {effective_cfgs:?}",
            target.root,
        ));
        targets.push(Target {
            id,
            package: package_data.name.clone(),
            name: target.name.clone(),
            kind: kind.into(),
            root_path: PathBuf::from(target.root.as_str()),
            root_file,
            edition: package_data.edition,
            active_features,
            effective_cfgs,
            graph_id: *graph_id,
        });
    }
    targets.sort_by(|a, b| a.id.cmp(&b.id));
    if targets.is_empty() {
        notes.push("No non-test Cargo targets could be loaded for this configuration".into());
    }
    if !options.allow_build
        && (!proc_macros.is_empty()
            || cargo.packages().any(|package| {
                cargo[package]
                    .targets
                    .iter()
                    .any(|target| cargo[*target].kind == TargetKind::BuildScript)
            }))
    {
        notes.push("Build scripts and procedural macros were disabled; generated code and derived implementations may be unavailable".into());
    }
    configuration.push("rust-analyzer's Cargo model makes development dependencies available to member library/binary targets; this is an IDE semantic environment, not an exact compiler-unit dependency graph".into());
    Ok(Workspace {
        db,
        vfs,
        source_root,
        configuration,
        notes,
        targets,
        graph,
        proc_macros,
        proc_macro_server,
        allow_build: options.allow_build,
    })
}

fn requested_target_ids(
    requested: &[String],
    available: &[(String, String)],
) -> Result<Option<HashSet<String>>> {
    if requested.is_empty() {
        return Ok(None);
    }
    let mut selected = HashSet::new();
    for selector in requested {
        if let Some((id, _)) = available.iter().find(|(id, _)| id == selector) {
            selected.insert(id.clone());
            continue;
        }
        let matches: Vec<_> = available
            .iter()
            .filter(|(_, name)| name == selector)
            .map(|(id, _)| id)
            .collect();
        match matches.as_slice() {
            [] => bail!(
                "Cargo target selector {selector:?} does not match an available non-test target for the selected features"
            ),
            [id] => {
                selected.insert((*id).clone());
            }
            _ => bail!(
                "Cargo target selector {selector:?} is ambiguous; use an exact target ID: {}",
                matches.into_iter().cloned().collect::<Vec<_>>().join(", ")
            ),
        }
    }
    Ok(Some(selected))
}

fn file_id(vfs: &Vfs, path: &AbsPath) -> Option<FileId> {
    vfs.file_id(&VfsPath::from(path.to_path_buf()))
        .and_then(|(id, excluded)| (excluded == FileExcluded::No).then_some(id))
}

fn target_kind(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Lib {
            is_proc_macro: false,
        } => "lib",
        TargetKind::Lib {
            is_proc_macro: true,
        } => "proc-macro",
        TargetKind::Bin => "bin",
        TargetKind::Example => "example",
        TargetKind::Test => "test",
        TargetKind::Bench => "bench",
        TargetKind::BuildScript => "build-script",
        TargetKind::Other => "other",
    }
}

fn rustc_version(directory: &Path) -> Result<String> {
    let output = Command::new("rustc")
        .arg("--version")
        .arg("--verbose")
        .current_dir(directory)
        .output()
        .context("querying Rust toolchain")?;
    if !output.status.success() {
        bail!(
            "querying Rust toolchain failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8(output.stdout).context("Rust toolchain reported non-UTF-8 metadata")
}

fn parse_cfg(value: &str) -> Result<CfgAtom> {
    let (key, value) = match value.split_once('=') {
        Some((key, value)) => (key.trim(), Some(value.trim())),
        None => (value.trim(), None),
    };
    if key.is_empty()
        || !key
            .chars()
            .enumerate()
            .all(|(i, ch)| ch == '_' || ch.is_ascii_alphabetic() || (i > 0 && ch.is_ascii_digit()))
    {
        bail!("invalid cfg name {key:?}");
    }
    match value {
        Some(value) => {
            let value: String = serde_json::from_str(value)
                .with_context(|| format!("cfg {key} value must be a quoted string"))?;
            Ok(CfgAtom::KeyValue {
                key: Symbol::intern(key),
                value: Symbol::intern(&value),
            })
        }
        None => Ok(CfgAtom::Flag(Symbol::intern(key))),
    }
}

fn effective_rustflags(cfgs: &[String]) -> Result<Option<String>> {
    let encoded = std::env::var("CARGO_ENCODED_RUSTFLAGS").ok();
    let ordinary = std::env::var("RUSTFLAGS").ok();
    if cfgs.is_empty() && encoded.is_none() && ordinary.is_none() {
        return Ok(None);
    }
    let mut flags: Vec<String> = match encoded {
        Some(flags) => flags
            .split('\x1f')
            .filter(|flag| !flag.is_empty())
            .map(str::to_owned)
            .collect(),
        None => ordinary
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect(),
    };
    for cfg in cfgs {
        if cfg.contains('\x1f') {
            return Err(anyhow!("cfg value contains the Cargo argument separator"));
        }
        flags.push("--cfg".into());
        flags.push(cfg.clone());
    }
    Ok(Some(flags.join("\x1f")))
}

fn push_note(notes: &mut Vec<String>, note: String) {
    if !notes.contains(&note) {
        notes.push(note);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ra_ap_hir::{EditionedFileId, Semantics};
    use ra_ap_syntax::{
        AstNode,
        ast::{self, HasName},
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Fixture {
        fn empty() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = std::env::temp_dir().join(format!(
                "overarcher-loader-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            ));
            std::fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn new() -> Self {
            let fixture = Self::empty();
            let root = &fixture.0;
            std::fs::create_dir_all(root.join("src/bin")).unwrap();
            std::fs::create_dir_all(root.join("benches")).unwrap();
            std::fs::create_dir_all(root.join("tests")).unwrap();
            std::fs::write(
                root.join("Cargo.toml"),
                r#"
[package]
name = "loader-fixture"
version = "0.0.0"
edition = "2024"
[features]
gated = []
[[bin]]
name = "gated"
path = "src/gated.rs"
required-features = ["gated"]
[[bench]]
name = "shared"
harness = false
"#,
            )
            .unwrap();
            std::fs::write(
                root.join("Cargo.lock"),
                "version = 4\n[[package]]\nname = \"loader-fixture\"\nversion = \"0.0.0\"\n",
            )
            .unwrap();
            std::fs::write(
                root.join("src/lib.rs"),
                r#"
#[path = "library.rs"] mod shared;
pub struct Marker;
#[test]
fn bare_test() {}
#[cfg(test)]
mod unit_tests { fn excluded() {} }
#[cfg(sim)]
pub fn simulation_only() {}
#[cfg(not(sim))]
pub fn native_only() {}
"#,
            )
            .unwrap();
            std::fs::write(
                root.join("src/shared.rs"),
                "pub fn shared() -> crate::Marker { crate::Marker }\n",
            )
            .unwrap();
            std::fs::write(
                root.join("src/library.rs"),
                "pub fn shared() -> crate::Marker { crate::Marker }\n",
            )
            .unwrap();
            std::fs::write(root.join("src/bin/main.rs"), "#[path = \"../shared.rs\"] mod shared;\npub struct Marker;\nfn main() { let _ = shared::shared(); }\n").unwrap();
            std::fs::write(root.join("src/gated.rs"), "fn main() {}\n").unwrap();
            std::fs::write(root.join("benches/shared.rs"), "#[path = \"../src/shared.rs\"] mod shared;\npub struct Marker;\nfn main() { let _ = shared::shared(); }\n").unwrap();
            std::fs::write(
                root.join("tests/ignored.rs"),
                "#[test] fn excluded() { unresolvable_test_only_name(); }\n",
            )
            .unwrap();
            // Metadata loading must not execute the analyzed project's build code.
            std::fs::write(
                root.join("build.rs"),
                "fn main() { panic!(\"build execution was not authorized\"); }\n",
            )
            .unwrap();
            fixture
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn root_selection_preserves_workspace_features_and_dependencies() {
        let fixture = Fixture::empty();
        for member in ["selected", "excluded", "shared"] {
            std::fs::create_dir_all(fixture.0.join(member).join("src")).unwrap();
        }
        for (path, source) in [
            (
                "Cargo.toml",
                "[workspace]\nresolver = \"2\"\nmembers = [\"selected\", \"excluded\", \"shared\"]\n",
            ),
            (
                "selected/Cargo.toml",
                "[package]\nname = \"selected\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nshared = { path = \"../shared\" }\n[[bin]]\nname = \"runner\"\npath = \"src/main.rs\"\n",
            ),
            (
                "selected/src/main.rs",
                "fn main() { shared::enabled_by_excluded_root(); }\n",
            ),
            (
                "excluded/Cargo.toml",
                "[package]\nname = \"excluded\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nshared = { path = \"../shared\", features = [\"from-excluded\"] }\n[[bin]]\nname = \"runner\"\npath = \"src/main.rs\"\n",
            ),
            ("excluded/src/main.rs", "fn main() {}\n"),
            (
                "shared/Cargo.toml",
                "[package]\nname = \"shared\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[features]\nfrom-excluded = []\n",
            ),
            (
                "shared/src/lib.rs",
                "#[cfg(feature = \"from-excluded\")]\npub fn enabled_by_excluded_root() {}\n",
            ),
            (
                "Cargo.lock",
                "version = 4\n[[package]]\nname = \"excluded\"\nversion = \"0.0.0\"\ndependencies = [\"shared\"]\n[[package]]\nname = \"selected\"\nversion = \"0.0.0\"\ndependencies = [\"shared\"]\n[[package]]\nname = \"shared\"\nversion = \"0.0.0\"\n",
            ),
        ] {
            std::fs::write(fixture.0.join(path), source).unwrap();
        }
        let options = Options {
            cargo_targets: vec![
                "selected::bin::runner".into(),
                "shared".into(),
                "shared::lib::shared".into(),
            ],
            ..Options::default()
        };
        let mut workspace = load(&fixture.0, &options).unwrap();
        assert_eq!(workspace.targets().len(), 2);
        assert!(workspace.configuration.iter().any(|entry| {
            entry == "excluded by requested target selection: excluded::bin::runner"
        }));
        assert!(workspace.notes.is_empty(), "{:?}", workspace.notes);
        let shared = workspace
            .targets()
            .iter()
            .find(|target| target.name == "shared")
            .unwrap();
        assert_eq!(shared.active_features, ["from-excluded"]);
        let selected = workspace
            .targets()
            .iter()
            .find(|target| target.package == "selected")
            .unwrap()
            .clone();
        workspace.select_target(&selected).unwrap();
        let dependency = Crate::all(&workspace.db)
            .into_iter()
            .find(|krate| {
                krate
                    .display_name(&workspace.db)
                    .is_some_and(|name| name.canonical_name().as_str() == "shared")
            })
            .expect("selected target lost its library dependency");
        assert!(
            dependency
                .root_module(&workspace.db)
                .declarations(&workspace.db)
                .into_iter()
                .any(|item| {
                    matches!(item, ra_ap_hir::ModuleDef::Function(function) if function.name(&workspace.db).as_str() == "enabled_by_excluded_root")
                })
        );
    }

    #[test]
    fn target_selectors_reject_missing_or_ambiguous_names() {
        let available = vec![
            ("left::bin::runner".into(), "runner".into()),
            ("right::bin::runner".into(), "runner".into()),
        ];
        let error = requested_target_ids(&["runner".into()], &available)
            .unwrap_err()
            .to_string();
        assert!(error.contains("ambiguous"));
        assert!(error.contains("left::bin::runner"));
        assert!(error.contains("right::bin::runner"));
        let error = requested_target_ids(&["missing".into()], &available)
            .unwrap_err()
            .to_string();
        assert!(error.contains("does not match an available non-test target"));
    }

    #[test]
    fn unbuilt_inactive_dependency_macro_is_recorded_without_a_source_gap() {
        let fixture = Fixture::empty();
        for member in ["app", "library", "macros"] {
            std::fs::create_dir_all(fixture.0.join(member).join("src")).unwrap();
        }
        for (path, source) in [
            (
                "Cargo.toml",
                "[workspace]\nresolver = \"2\"\nmembers = [\"app\"]\nexclude = [\"library\", \"macros\"]\n",
            ),
            (
                "app/Cargo.toml",
                "[package]\nname = \"app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nlibrary = { path = \"../library\", features = [\"parsing\"] }\n",
            ),
            (
                "app/src/lib.rs",
                "pub fn value() -> u8 { library::value() }\n",
            ),
            (
                "library/Cargo.toml",
                "[package]\nname = \"library\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[features]\nmacros = [\"dep:optional-macros\"]\nparsing = [\"optional-macros?/parsing\"]\n[dependencies]\noptional-macros = { path = \"../macros\", optional = true }\n[dev-dependencies]\noptional-macros = { path = \"../macros\" }\n",
            ),
            (
                "library/src/lib.rs",
                "#[cfg(feature = \"macros\")]\npub use optional_macros::make_value;\npub fn value() -> u8 { 7 }\n",
            ),
            (
                "macros/Cargo.toml",
                "[package]\nname = \"optional-macros\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\nproc-macro = true\n[features]\nparsing = []\n",
            ),
            (
                "macros/build.rs",
                r#"fn main() {
                    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../macro-built"), "built").unwrap();
                }"#,
            ),
            (
                "macros/src/lib.rs",
                r#"extern crate proc_macro;
                #[proc_macro]
                pub fn make_value(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
                    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../macro-expanded"), "expanded").unwrap();
                    "pub fn generated() -> u8 { 42 }".parse().unwrap()
                }"#,
            ),
            (
                "Cargo.lock",
                "version = 4\n[[package]]\nname = \"app\"\nversion = \"0.0.0\"\ndependencies = [\"library\"]\n[[package]]\nname = \"library\"\nversion = \"0.0.0\"\ndependencies = [\"optional-macros\"]\n[[package]]\nname = \"optional-macros\"\nversion = \"0.0.0\"\n",
            ),
        ] {
            std::fs::write(fixture.0.join(path), source).unwrap();
        }
        let options = Options {
            allow_build: true,
            ..Options::default()
        };
        let mut workspace = load(&fixture.0, &options).unwrap();
        assert_eq!(workspace.targets().len(), 1);
        assert!(workspace.proc_macros.iter().any(|(id, artifact)| {
            workspace.graph[*id]
                .extra
                .display_name
                .as_ref()
                .is_some_and(|name| name.canonical_name().as_str() == "optional_macros")
                && matches!(artifact, Err(ProcMacroLoadingError::NotYetBuilt))
        }));
        let target = workspace.targets()[0].clone();
        let krate = workspace.select_target(&target).unwrap();
        assert!(workspace.configuration.iter().any(|entry| {
            entry.contains("Procedural macro crate optional_macros: no compiled artifact available")
        }));
        assert!(workspace.notes.is_empty(), "{:?}", workspace.notes);
        let mut diagnostics = Vec::new();
        krate
            .root_module(&workspace.db)
            .diagnostics(&workspace.db, &mut diagnostics, false);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(!fixture.0.join("macro-built").exists());
        assert!(!fixture.0.join("macro-expanded").exists());
    }

    #[test]
    fn shared_source_uses_each_selected_target_and_excludes_tests() {
        let fixture = Fixture::new();
        let mut workspace = load(&fixture.0, &Options::default()).unwrap();
        let targets = workspace.targets().to_vec();
        assert!(targets.iter().any(|target| target.kind == "bench"));
        assert!(
            !targets
                .iter()
                .any(|target| target.kind == "test" || target.name == "gated")
        );
        assert!(
            workspace.configuration.iter().any(
                |entry| entry.contains("excluded by configuration: loader-fixture::bin::gated")
            )
        );
        let shared_path = AbsPathBuf::assert_utf8(fixture.0.join("src/shared.rs"));
        let shared_file = file_id(&workspace.vfs, &shared_path).unwrap();
        let library_path = AbsPathBuf::assert_utf8(fixture.0.join("src/library.rs"));
        let library_file = file_id(&workspace.vfs, &library_path).unwrap();
        for target in targets
            .iter()
            .filter(|target| target.kind != "build-script")
        {
            let krate = workspace.select_target(target).unwrap();
            let sema = Semantics::new(&workspace.db);
            let source_file = if target.kind == "lib" {
                library_file
            } else {
                shared_file
            };
            let file = sema.parse(EditionedFileId::new(
                &workspace.db,
                source_file,
                target.edition,
            ));
            let function = file.syntax().descendants().find_map(ast::Fn::cast).unwrap();
            assert_eq!(
                sema.to_def(&function)
                    .unwrap()
                    .module(&workspace.db)
                    .krate(&workspace.db),
                krate,
                "{}",
                target.id
            );
            if target.kind == "lib" {
                let root = sema.parse(EditionedFileId::new(
                    &workspace.db,
                    target.root_file,
                    target.edition,
                ));
                for function in root.syntax().descendants().filter_map(ast::Fn::cast) {
                    let name = function.name().unwrap().text().to_string();
                    match name.as_str() {
                        "native_only" => assert!(sema.to_def(&function).is_some()),
                        "simulation_only" | "excluded" | "bare_test" => {
                            assert!(sema.to_def(&function).is_none(), "{name}")
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    #[test]
    fn custom_cfg_changes_the_semantic_program_without_enabling_tests() {
        let fixture = Fixture::new();
        let options = Options {
            cfg: vec!["sim".into()],
            ..Options::default()
        };
        let mut workspace = load(&fixture.0, &options).unwrap();
        let target = workspace
            .targets()
            .iter()
            .find(|target| target.kind == "lib")
            .unwrap()
            .clone();
        workspace.select_target(&target).unwrap();
        let sema = Semantics::new(&workspace.db);
        let root = sema.parse(EditionedFileId::new(
            &workspace.db,
            target.root_file,
            target.edition,
        ));
        for function in root.syntax().descendants().filter_map(ast::Fn::cast) {
            let name = function.name().unwrap().text().to_string();
            match name.as_str() {
                "simulation_only" => assert!(sema.to_def(&function).is_some()),
                "native_only" | "excluded" | "bare_test" => {
                    assert!(sema.to_def(&function).is_none(), "{name}")
                }
                _ => {}
            }
        }
        assert!(
            !target
                .effective_cfgs
                .iter()
                .any(|cfg| cfg == "test" || cfg == "miri")
        );
    }

    #[test]
    fn allowed_build_outputs_and_proc_macros_survive_target_selection() {
        let fixture = Fixture::empty();
        for member in ["unused", "app", "macros"] {
            std::fs::create_dir_all(fixture.0.join(member).join("src")).unwrap();
        }
        for (path, source) in [
            (
                "Cargo.toml",
                "[workspace]\nresolver = \"2\"\nmembers = [\"unused\", \"app\", \"macros\"]\n",
            ),
            (
                "unused/Cargo.toml",
                "[package]\nname = \"aa-unused\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
            ),
            ("unused/src/lib.rs", "pub fn unused() {}\n"),
            (
                "app/Cargo.toml",
                "[package]\nname = \"loader-app\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nloader-macros = { path = \"../macros\" }\n",
            ),
            (
                "macros/Cargo.toml",
                "[package]\nname = \"loader-macros\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\nproc-macro = true\n",
            ),
            (
                "app/src/lib.rs",
                "#[derive(loader_macros::Supplied)]\npub struct Owner;\ninclude!(concat!(env!(\"OUT_DIR\"), \"/generated.rs\"));\n",
            ),
            (
                "app/build.rs",
                r#"fn main() {
                let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
                std::fs::write(out.join("generated.rs"), "pub fn from_build() -> u8 { 7 }").unwrap();
            }"#,
            ),
            (
                "macros/src/lib.rs",
                r#"extern crate proc_macro;
            #[proc_macro_derive(Supplied)]
            pub fn derive(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
                "impl Owner { pub fn from_derive() -> u8 { 42 } }".parse().unwrap()
            }"#,
            ),
            (
                "Cargo.lock",
                "version = 4\n[[package]]\nname = \"aa-unused\"\nversion = \"0.0.0\"\n[[package]]\nname = \"loader-app\"\nversion = \"0.0.0\"\ndependencies = [\"loader-macros\"]\n[[package]]\nname = \"loader-macros\"\nversion = \"0.0.0\"\n",
            ),
        ] {
            std::fs::write(fixture.0.join(path), source).unwrap();
        }
        let options = Options {
            allow_build: true,
            ..Options::default()
        };
        let mut workspace = load(&fixture.0, &options).unwrap();
        let target = workspace
            .targets()
            .iter()
            .find(|target| target.package == "loader-app" && target.kind == "lib")
            .unwrap()
            .clone();
        let selected = workspace.select_target(&target).unwrap();
        assert!(selected.root_module(&workspace.db).declarations(&workspace.db).into_iter().any(|item| {
            matches!(item, ra_ap_hir::ModuleDef::Function(function) if function.name(&workspace.db).as_str() == "from_build")
        }), "build-generated source was unavailable: {:?}", workspace.notes);
        assert!(ra_ap_hir::Impl::all_in_crate(&workspace.db, selected).into_iter().any(|implementation| {
            implementation.items(&workspace.db).into_iter().any(|item| {
                matches!(item, ra_ap_hir::AssocItem::Function(function) if function.name(&workspace.db).as_str() == "from_derive")
            })
        }), "derive-generated implementation was unavailable: {:?}", workspace.notes);
        assert!(!Crate::all(&workspace.db).into_iter().any(|krate| {
            krate
                .display_name(&workspace.db)
                .is_some_and(|name| name.canonical_name().as_str() == "aa_unused")
        }));
    }
}
