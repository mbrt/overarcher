# GlassDB semantic verification

The patched semantic backend reports complete coverage for both agreed GlassDB
profiles at revision `774925b434000f84a1d91512ff4b8fbc2dd35a0d` on 2026-09-18.
These are measured results from the actual project, not fixture projections.

| Report | Targets | Elements | Observations | Unresolved | Coverage gaps |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original syntax baseline | 36 | 7,032 | 58,529 | 46,432 | 217 notes |
| Semantic native, all features | 16 | 10,620 | 94,463 | 0 | 0 |
| Semantic simulation | 11 | 10,479 | 96,304 | 0 | 0 |

The old and new counts have different scopes. The syntax baseline mixed
conditional alternatives and test targets and omitted some implementation and
generated bodies. The semantic reports exclude tests, keep native/simulation
source distinct, and include generated bodies. Counts describe observations,
including repeated source under different Cargo roots, rather than unique
runtime calls. The two semantic reports must not be combined as one program.

## Scope and evidence

Native covers all 16 non-test workspace roots, including feature-gated
`regen-proto` and all three benchmarks. Simulation covers the ten workspace
libraries and the storage cache benchmark. Native-only roots and the reason
for each simulation exclusion are documented in
[configuration evidence](glassdb-semantic-configurations.md). The separate fuzz
workspace is outside both reports. Tests, benchmarks, and GlassDB binaries were
not executed; authorized build scripts and procedural macros were executed.

The collector traverses module source, semantic declarations, implementation
items, and macro expansions. Both runs have zero unresolved observations and
zero reported traversal, source, build, or macro-expansion gaps. Every use
endpoint exists in its snapshot. Target observation totals equal the complete
snapshot totals; selected target IDs exactly match the agreed profiles.
No observation comes from a test or fuzz directory, and no selected target has
the `test` cfg. Native runtime source contributes 367 observations to native and
zero to simulation; simulation runtime source contributes 559 to simulation and
zero to native.

The [source-case audit](glassdb-semantic-cases.json) checks the earlier receiver,
field, implementation, generic, glob, and generated-code examples against actual
source and resolved endpoints. The private-glob baseline example was inside a
unit test and is correctly absent. Independent fixture coverage still exercises
private globs outside tests.

The [backend patch](/tmp/overarcher-b20/docs/rust-analyzer-patch.md) exposes built-in derived method
bodies for local crate origins. The permanent regression requires an otherwise
uncalled derived `Clone` body to call its field's handwritten `Clone::clone`,
with the generated use mapped to the derive input and the target mapped to the
handwritten implementation. This rules out satisfying the check with a synthetic
method identity alone. GlassDB's protobuf target now contains 6,370 observations,
compared with 4,430 before the patch and final traversal corrections.

Known local names, generic parameters, callable values, and tuple fields retain
their distinct resolution classifications. A trait endpoint identifies the
available declaration or implementation; it does not assert a concrete runtime
receiver for dynamic dispatch. Dependency bodies and inactive configurations are
outside the selected workspace scope. Element IDs and the JSON contract remain
provisional. See [semantic report semantics](/tmp/overarcher-b20/docs/semantic-analysis.md).

The first independent review found six collector defects despite zero reported
gaps. The corrected reports preserve distinct generated method identities,
classify types within qualified calls correctly, and include implicit iteration,
future conversion, residual conversion, overloaded dereference, tuple-pattern
fields, formatting dispatch, and captured formatting names. These corrections
add 6,171 observations to native and 6,542 to simulation. The counts are backed
by source-case checks and compiler-valid regressions, not just the completeness
flag.

A second review found same-line anonymous constants sharing one element and
an upstream lexical macro-shadowing defect. Source/expansion origins now keep
those constants distinct. A public-API guard retains unsupported lexical macro
calls as unresolved, omits their unreliable expansions, and makes affected
reports partial; the vendored derive-body patch is unchanged. The compiler-valid
shadowing regression proves the lexical bindings and verifies retained gaps
and supported unshadowed/qualified controls. Third review extended this guard
to generated definitions and calls with overlapping source spans, such as
separate derives on one input. The semantic guide records the remaining
inference limitation in affected partial reports.

## Reproduction and preserved data

The [machine-readable results](glassdb-semantic-results.json) preserve source
hashes, the implementation revision, report hashes, exact target configuration,
resolution counts, timings, and memory measurements. The prepared full JSON
reports and runnable preview are in the
[review demo](../../artifacts/demos/b20/README.md). Its `verify.py` checks the
recorded coverage and scope without loading the compiler database again.

Both analyses used the pinned `0.0.352` backend with
`patches: ["local-derived-bodies"]`, Rust 1.98.1 and matching standard-library
source. The GlassDB main workspace had no source or lockfile changes before or
after analysis. Unrelated existing fuzz corpus changes were left untouched.

From the B20 implementation worktree, native extraction was:

```sh
CARGO_BUILD_JOBS=2 target/debug/overarcher /home/mbrt/priv/glassdb-rs \
  --semantic --allow-build --all-features --all --format json > native.json
```

Simulation extraction was:

```sh
CARGO_BUILD_JOBS=2 target/debug/overarcher /home/mbrt/priv/glassdb-rs \
  --semantic --allow-build --cfg sim --cfg tokio_unstable \
  --features glassdb-storage/sim,glassdb/sim \
  --cargo-target glassdb_data,glassdb_proto,glassdb_concurr \
  --cargo-target glassdb_backend,glassdb_backend_s3,glassdb_backend_gcs \
  --cargo-target glassdb_storage,glassdb_trans,glassdb,glassdb_bench_scale \
  --cargo-target glassdb-storage::bench::cache --all --format json > sim.json
```

The debug-build analyses ran concurrently with warm dependency caches. Exact
elapsed times and peak resident memory are recorded in the machine-readable
results and preserved extraction logs. These measurements describe this machine
and configuration, not a performance guarantee.

## Regression checks

All 33 Rust checks passed: six loader unit tests, one macro-order unit test,
six semantic integration tests, and the 20 existing report, view, module-path,
and source-navigation tests. The six semantic tests passed together in 320.01
seconds; after the last guard correction, the extended shadowing regression
passed again in 29.52 seconds, along with 12 lexical-order boundary cases in
the new unit test. The other checks cover unchanged product code.

Fixture coverage includes distinct contexts for shared target source, Cargo
features/cfgs and test exclusions, generated build/proc-macro output, per-invocation
execution permission, unresolved uses retained in partial reports, and inactive
optional macro artifacts. The source-navigation server checks use substitute
editors. No interactive editor was launched by those checks.

The combined review regression requires distinct same-named methods from two
derives, separate nested function bodies, qualified and turbofish type references,
concrete and generic iteration, future and residual conversion, mutable and
shared dereference, and tuple-variant rest patterns. Formatting checks cover all
nine traits, implicit captures, explicit named argument precedence, raw names,
width and precision reads, concatenated templates, and multiline source evidence.
The reviewer's independent fixture also produces all six expected relationships
with zero unresolved observations and zero coverage gaps.

Technical review and human acceptance are recorded in the
[B20 task record](../tasks/b20.md); measured completeness alone does not record
feature acceptance.
