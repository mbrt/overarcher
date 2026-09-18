# Semantic analysis

Add `--semantic` to analyze a Cargo workspace with rust-analyzer's name resolution,
type inference, and macro expansion. The default remains the partial syntax
extractor, which also accepts individual Rust source files. Both modes use the
same text, JSON, Mermaid, HTML, and local serve views.

## Toolchain and dependencies

Overarcher's manifest requires Rust 1.98. Semantic analysis needs the matching
`rust-src` component for the toolchain used to load the analyzed project:

```sh
rustup component add rust-src
cargo build --locked
```

Project toolchain overrides still apply. If a project selects a different
toolchain, its standard-library sources must also be installed. The report
records the toolchain actually used; missing standard-library source is a
coverage gap.

The `ra_ap_*` library dependencies are pinned to `0.0.352`. Their interfaces are
unstable; keep Overarcher's checked-in `Cargo.lock` with this compatible
dependency set when reproducing a report, including its transitive versions.

The pinned backend includes the `local-derived-bodies` patch. Built-in derives
such as `Clone` use rust-analyzer's full macro expansion for local crates so that
their generated bodies and field calls can be analyzed. This includes workspace
members and path dependencies outside the workspace. Registry and Git dependencies,
and the sysroot, retain rust-analyzer's optimized synthetic implementations.
The [patch maintenance notes](rust-analyzer-patch.md) document the change and its
verification. The upstream version remains `0.0.352`; report metadata records
`patches: ["local-derived-bodies"]` alongside it.

Loading the analyzed workspace also uses Cargo's `--locked` mode. Prepare its
`Cargo.lock` before analysis; Overarcher does not regenerate it. Dependency or
metadata failures can prevent loading or leave a partial report.

## Running an analysis

```sh
# Load a workspace without running its build scripts or procedural macros.
cargo run -- /path/to/project --semantic --all --format json

# Allow execution for this invocation and serve the resulting report.
cargo run -- /path/to/project --semantic --allow-build --serve
```

`--allow-build` permits local and dependency build scripts and procedural macros
to run. Permission is explicit on each invocation. Without it, the loader leaves
execution disabled and reports gaps when generated code or macro expansion is
unavailable. A project that does not need those facilities can still have complete
coverage without the flag. Build and macro failures remain visible in partial
results; the flag does not guarantee successful extraction.

### GlassDB profiles

The native GlassDB profile includes all non-test targets with all Cargo features:

```sh
cargo run --quiet -- ~/priv/glassdb-rs --semantic --allow-build --all-features --serve
```

Check the resulting **Analysis coverage** panel before treating it as complete.
Native and simulation profiles describe different configurations and must be run
and inspected separately.

The simulation profile selects the ten workspace libraries and the storage cache
benchmark. It enables the simulation features and cfgs explicitly:

```sh
cargo run --quiet -- ~/priv/glassdb-rs --semantic --allow-build \
  --cfg sim --cfg tokio_unstable --features glassdb-storage/sim,glassdb/sim \
  --cargo-target glassdb_data,glassdb_proto,glassdb_concurr \
  --cargo-target glassdb_backend,glassdb_backend_s3,glassdb_backend_gcs \
  --cargo-target glassdb_storage,glassdb_trans,glassdb,glassdb_bench_scale \
  --cargo-target glassdb-storage::bench::cache --serve
```

Other executable and benchmark roots rely on native APIs or runtime behavior and
remain in the native profile. The [GlassDB configuration evidence](research/glassdb-semantic-configurations.md)
records the per-target checks and exclusions. Selecting this simulation profile
does not claim simulation support for every native workspace target or guarantee
that the resulting semantic report has no coverage gaps.

## Configuration and scope

All configuration flags below require `--semantic`.

| Option | Effect |
| --- | --- |
| `--all-features` | Enable all Cargo features. |
| `--features A,B` | Enable named features while retaining Cargo's default features. The option can be repeated. |
| `--cfg FLAG` | Add a conditional-compilation flag. Repeat for multiple flags; quote key/value forms such as `--cfg 'mode="native"'`. |
| `--target TRIPLE` | Analyze the specified target triple; the default is the toolchain's host target. |
| `--cargo-target ID_OR_NAME` | Select analysis roots by exact Cargo target ID or name. Repeat the option or separate selectors with commas. |
| `--allow-build` | Enable build scripts and procedural macros for this invocation. |

By default, a run selects the workspace's non-test Cargo targets, including libraries,
binaries, examples, and benchmarks. Integration-test targets and `cfg(test)` code
are excluded; `--cfg test` is rejected. Targets whose required features are not
enabled are recorded as excluded by configuration. Separate nested workspaces,
such as GlassDB's fuzz workspace, are not combined with the selected workspace.

`--cargo-target` narrows the analysis roots within that configured workspace.
Dependencies remain available for resolving their uses. Target IDs have the form
`package::kind::target_name`; use the full ID to distinguish targets with the same
name. This changes the recorded analysis scope, whereas view options such as
`--level` and `--exclude` operate on already collected observations.

Targets keep separate semantic contexts even when they share a source file.
The report records the loaded target IDs, effective features and cfgs, toolchain,
host and target triple, execution setting, and configuration exclusions.
`debug_assertions` is enabled for this development-profile analysis. Inspect the
recorded configuration when Cargo environment settings differ between runs.

The current rust-analyzer Cargo model exposes development dependencies to member
library and binary targets. Cross-compilation also applies the analysis target's
configuration to host build/proc-macro crates; the loader records this
approximation as a coverage note. The report describes this semantic environment,
which is not an exact compiler-unit dependency graph.

## Reading the evidence

The collector visits workspace declarations and bodies, including trait impls,
constants, statics, enum variants, and expanded macro source. A resolved use
refers to the definition selected by rust-analyzer, including paths reached
through imports or re-exports. An unused import or Cargo dependency declaration
does not create an actual-use relationship.

Generated built-in derive bodies contribute observations even when the derived
method has no explicit caller. For example, a derived `Clone` implementation's
call to a field's handwritten `clone` method resolves to that concrete method.
Its generated expression uses macro-callsite source evidence.

Method and field relationships aggregate under the owning type while preserving
the specific source `member` and `target_member`. Trait calls can resolve to a
trait's declaration or an implementation item according to the available
semantic information. A resolved trait method does not prove which implementation
will run through dynamic dispatch or a generic instantiation.

Implicit trait calls appear as `operator` observations. These include iteration
conversion and advancement in `for`, future conversion and polling in `await`,
branching and residual conversion in `?`, and overloaded dereferencing inserted
by type inference. Tuple-struct and tuple-variant patterns retain field accesses,
including explicit `_` positions on either side of a rest pattern.

Formatting records the selected formatting trait's `fmt` method and names
captured from the surrounding scope. Explicit named arguments take precedence
over same-named locals. Width and precision arguments are reads, not formatting
calls. Missing dispatch types, trait methods, or format arguments remain visible
as unresolved observations or coverage notes.

The pinned backend has a lexical `macro_rules!` shadowing limitation. It can
substitute a later definition for an earlier invocation, including an invocation
that should still use an imported macro. Detected ambiguous or forward legacy
macro bindings remain unresolved, as do generated bindings whose lexical order
cannot be established from their source ranges. Their unreliable expansion is omitted,
making the report partial. Ordinary unshadowed macros and path-qualified calls
continue through semantic expansion. This guard does not change the vendored
derive-body patch or repair the backend's type inference elsewhere in an
affected body. In such a partial report, dependent inferred relationships also
need source verification.

Referenced dependency and standard-library definitions appear under **External
dependencies**. This supplies concrete endpoints for workspace uses; it does not
turn every dependency's implementation bodies into part of the analyzed workspace.

Common resolution states in detailed observations include:

| Resolution | Meaning |
| --- | --- |
| `semantic` | The analyzer identified a referenced definition or member. |
| `local_binding` | A local name is retained as an observation associated with its containing source owner. |
| `generic_parameter` | A type or const parameter is retained with its containing source owner; no concrete type is inferred from this classification. |
| `unresolved` | No target was identified. The observation remains visible, with a reason where available. |

Source evidence links to a physical file and line. `source_precision: "exact"`
means the analyzer mapped the observation to its source span.
`source_precision: "macro_callsite"` means generated code is linked to the macro
invocation or its input, such as a field in a derived type; that location is not
a precise span for the generated expression.
The HTML inspector and detailed text output display the precision and any reason.

## Coverage and report identity

Full JSON reports have `analysis: "semantic"` and store backend, version, patches,
configuration, targets, unresolved count, and completeness in `snapshot.analysis`.
Selected JSON views and HTML exports include those details as `analysis_metadata`.
Syntax reports retain `analysis: "syntax-only"` and partial coverage.

`complete: true` means the collector recorded no unresolved observations or
coverage gaps for this configured workspace scope. It does not cover inactive
code, every possible feature combination, or every dependency body. Missing
source, unsupported expansion, failed build output, and unresolved uses keep the
report partial. Zero unresolved observations alone is insufficient when coverage
notes describe omitted source.

Coverage status belongs to the original analysis. Focusing, collapsing, filtering,
or removing components cannot turn a partial snapshot into a complete one.
`--all` requests all collected elements and observations; `--details` adds evidence
and limitations to selected text/JSON views. Neither changes extraction coverage.
Observation counts are not unique runtime calls or a purity verdict.

The JSON contract, element IDs, and source identity remain provisional. Some IDs
depend on source positions or dependency paths; they are not stable identities
across revisions, machines, or configurations. The HTML snapshot fingerprint
supports [saved view URLs](direct-manipulation.md#return-to-a-saved-view), not
source-revision tracking or semantic snapshot comparison. Reports are generated
once; rerun analysis after changing source, and remember that old source links
can then point at changed code.
