# GlassDB semantic configurations

This records Cargo configuration and compile-only evidence gathered on
2026-09-18 for GlassDB revision
`774925b434000f84a1d91512ff4b8fbc2dd35a0d`. The source checkout was
`/home/mbrt/priv/glassdb-rs`; the toolchain was Rust 1.98.1
(`48a229cea`, host `x86_64-unknown-linux-gnu`). No GlassDB tests, benchmark
workloads, or project binaries were executed. Cargo checks compiled dependency
build scripts and procedural macros, as authorized. GlassDB source was not
changed.

The [agreed scope](../design.md#glassdb-semantic-coverage-decision-2026-09-18)
includes workspace benchmarks and excludes tests and the separate fuzz
workspace. Native and simulation configurations remain separate.

## Native configuration

`cargo metadata --locked --offline --format-version 1 --all-features` reports
16 non-test roots: ten libraries, `backendbench`, `perfbench`, `regen-proto`,
and the `cache`, `transactions`, and `diagnostics` benchmarks. The native
analysis selects all of them. `regen-proto` requires the `regen` feature
(`crates/glassdb-proto/Cargo.toml:24-27`), which `--all-features` enables.

This inventory comes from Cargo metadata. Whole-project semantic verification
is tracked separately.

## Simulation configuration and actual features

The simulation configuration supplies both `--cfg sim` and
`--cfg tokio_unstable`, plus Cargo features
`glassdb-storage/sim,glassdb/sim`. The two cfg flags match `Makefile:3-6`.
The simulation lint pass selects six packages with those features
(`Makefile:29-34`); the report uses workspace metadata and keeps its resulting
feature union.

Cargo metadata with that feature list yields:

| Workspace package | Active features |
| --- | --- |
| `glassdb` | `default`, `gcs`, `s3`, `s3-fake-server`, `sim` |
| `glassdb-storage` | `default`, `sim` |
| `glassdb-backend-s3` | `fake-server` |
| Other seven workspace packages | None |

`crates/glassdb-bench-scale/Cargo.toml:20` enables GlassDB's cloud and fake-server
features. They remain enabled when an analysis selects fewer target roots:
selection occurs after loading the complete workspace metadata and does not
recompute package features. This differs from selecting only the six packages
in the simulation lint command. The broader library configuration passed the
compile-only check below.

The supported simulation analysis selection is ten library roots and the
storage `cache` benchmark:

```text
glassdb-backend-gcs::lib::glassdb_backend_gcs
glassdb-backend-s3::lib::glassdb_backend_s3
glassdb-backend::lib::glassdb_backend
glassdb-bench-scale::lib::glassdb_bench_scale
glassdb-concurr::lib::glassdb_concurr
glassdb-data::lib::glassdb_data
glassdb-proto::lib::glassdb_proto
glassdb-storage::bench::cache
glassdb-storage::lib::glassdb_storage
glassdb-trans::lib::glassdb_trans
glassdb::lib::glassdb
```

The loader accepts exact IDs or unambiguous target names. An empty selection
includes every non-test root enabled by the feature configuration. Repeated
selectors form a union; a missing or ambiguous name is an error. An explicit
selection records each excluded root in configuration metadata. Dependencies
remain available when each selected root is isolated for semantic queries.

## Other simulation roots

| Target | Evidence under simulation cfg |
| --- | --- |
| `glassdb::bench::transactions` | Compilation fails with E0425 at `crates/glassdb/benches/transactions.rs:35`: absent `rt::set_model_time_speedup`. |
| `glassdb::bench::diagnostics` | Same compiler failure at `crates/glassdb/benches/diagnostics.rs:406`. |
| `glassdb-bench-scale::bin::perfbench` | Same compiler failure at `crates/glassdb-bench-scale/src/bin/perfbench/main.rs:73`. |
| `glassdb-bench-scale::bin::backendbench` | Compiles, but its entry point uses a native Tokio runtime and does not enter the deterministic executor. Kept in the native selection. |
| `glassdb-proto::bin::regen-proto` | Excluded by the selected features: `regen` is absent. Included by the native all-features configuration. |

`set_model_time_speedup` exists in `crates/glassdb-concurr/src/rt/native.rs:30`.
The `cfg(sim)` seam in `crates/glassdb-concurr/src/rt.rs:12-21` selects a
different runtime module that has no such function. Changing Cargo features
cannot make those three roots valid while retaining `cfg(sim)`.

The `backendbench` runtime limitation follows from source inspection, without
running the binary: `#[tokio::main]` at
`crates/glassdb-bench-scale/src/bin/backendbench.rs:42` eventually calls
`Bench::start` at line 102. That reads `rt::Instant::now` in
`crates/glassdb-bench-scale/src/bench.rs:60`. The simulation implementation at
`crates/glassdb-concurr/src/rt/sim.rs:24-25` delegates to
`executor::now_nanos`; `crates/glassdb-concurr/src/exec/executor.rs:229-231`
requires the current deterministic executor and otherwise panics. The crate
manifest explicitly documents that real Tokio drives its binaries
(`crates/glassdb-bench-scale/Cargo.toml:24-25`).

Library compilation establishes that the workspace feature union is a valid
source configuration. It does not demonstrate deterministic execution for
every library API: cloud clients and the S3 fake server still use native
networking/runtime facilities. GlassDB's simulation injects backend faults at
the `Backend` trait boundary (`docs/guides/testing-dst.md:22-27`), and
`docs/adr/069-deterministic-only-simulation-builds.md:19-37` describes the strict
executor requirement. The cache benchmark compiles and operates on synchronous
cache/shard APIs; its simulation shard count comes from the constant-returning
`available_parallelism` in `crates/glassdb-concurr/src/rt/sim.rs:62-65`.

One simulation feature profile suffices for the ten libraries and cache root.
The native configuration supplies the other workspace roots. A single cfg
configuration cannot represent both runtime alternatives selected by
`cfg(sim)` and `cfg(not(sim))`.

## Compile-only checks

All commands below were run from `/home/mbrt/priv/glassdb-rs`. Unsetting
`CARGO_ENCODED_RUSTFLAGS` ensures it cannot override the explicit `RUSTFLAGS`.
The cache stays outside the source checkout.

The six library roots selected by the project's simulation lint command
passed (21.39 seconds):

```sh
env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS='--cfg sim --cfg tokio_unstable' \
  cargo check --locked --offline --lib \
  -p glassdb-data -p glassdb-concurr -p glassdb-backend \
  -p glassdb-storage -p glassdb-trans -p glassdb \
  --features glassdb-storage/sim,glassdb/sim \
  --target-dir /tmp/overarcher-b20-glassdb-sim-check -j 2
```

All ten workspace library roots passed with the broader workspace feature
union (61 seconds):

```sh
env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS='--cfg sim --cfg tokio_unstable' \
  cargo check --locked --offline --workspace --lib \
  --features glassdb-storage/sim,glassdb/sim \
  --target-dir /tmp/overarcher-b20-glassdb-sim-check -j 2
```

`backendbench` and `cache` passed together with the same feature union
(16.86 seconds):

```sh
env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS='--cfg sim --cfg tokio_unstable' \
  cargo check --locked --offline --workspace --bin backendbench --bench cache \
  --features glassdb-storage/sim,glassdb/sim \
  --target-dir /tmp/overarcher-b20-glassdb-sim-check -j 2
```

Both following commands exited 101 with the E0425 failures described above.
`--keep-going` allowed independent targets to be checked after a failure:

```sh
env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS='--cfg sim --cfg tokio_unstable' \
  cargo check --locked --offline -p glassdb \
  --bench transactions --bench diagnostics --features glassdb/sim --keep-going \
  --target-dir /tmp/overarcher-b20-glassdb-sim-check -j 2

env -u CARGO_ENCODED_RUSTFLAGS RUSTFLAGS='--cfg sim --cfg tokio_unstable' \
  cargo check --locked --offline --workspace \
  --bin backendbench --bin perfbench \
  --features glassdb-storage/sim,glassdb/sim --keep-going \
  --target-dir /tmp/overarcher-b20-glassdb-sim-check -j 2
```

Disposable compiler logs were saved as
`/tmp/overarcher-b20-glassdb-benches-sim-check.log`,
`/tmp/overarcher-b20-bench-scale-sim-check.log`, and
`/tmp/overarcher-b20-backendbench-cache-sim-check.log`.

## Unbuilt procedural macro artifacts

The native metadata graph contains `time-macros` 0.2.27 through `time` 0.3.47,
although the enabled `time` features are only `alloc`, `default`, `parsing`,
and `std`. In that crate's published manifest, line 72 defines
`macros = ["dep:time-macros"]`; line 73 defines the weak optional feature
reference `parsing = ["time-macros?/parsing"]`. The normal dependency is
optional (lines 163-165); a separate development dependency exists at line
202. The resolved metadata retains the edge without Cargo compiling the
optional macro crate.

Both dependency-tree checks report `nothing to print`:

```sh
cargo tree --locked --offline --workspace --all-features \
  --target x86_64-unknown-linux-gnu -e features -i time-macros
cargo tree --locked --offline --workspace --all-features \
  --target all -e features -i time-macros
```

The macro re-exports in `time/src/macros.rs` belong to a module guarded by
`cfg(feature = "macros")` (`time/src/lib.rs:109-110`). The additional re-export
at `time/src/serde/mod.rs:214` has the same feature requirement. Neither is
enabled in this configuration. Rust-analyzer's `PackageDependency` retains
only the resolved package, name, and dependency kind, so its graph also
retains this otherwise unused macro crate.

The loader records `NotYetBuilt` as compiled-artifact availability in
configuration metadata. That status alone does not establish whether an
enabled source expansion is missing. The unchanged error is installed in
rust-analyzer's macro table, allowing actual invocations to produce expansion
diagnostics. Disabled execution, failed builds, and every other macro-loading
error remain limitations. This rule does not assume that every unbuilt macro
crate is an inactive optional dependency.

The loader regression
`unbuilt_inactive_dependency_macro_is_recorded_without_a_source_gap` recreates
the weak optional feature plus development-dependency pattern in excluded path
dependencies. It passed: the optional macro build script and expansion did not
execute, availability was recorded, and there were no loader limitations or
root diagnostics.

A temporary probe using the actual extractor checked both sides of the
boundary. Its unused-artifact fixture produced two observations, no unresolved
observations, and no limitations. Then the fixture was deliberately changed
to re-export and invoke that procedural macro without activating its optional
dependency. This produced three observations, still zero unresolved
observations, and two limitations: `MacroError` with `proc-macro not yet built`
and `MissingProcMacroExpander`. The fixture's `complete` field was false.
Availability metadata therefore did not hide the missing enabled expansion.
The probe output is at
`/tmp/overarcher-b20-unbuilt-macro-probe/enabled-invocation.json`; its source
and harness are disposable verification aids. The existing execution-policy
regression in `tests/semantic.rs` also checks partial output when execution is
disabled and preserves handwritten uses of unavailable generated members.
