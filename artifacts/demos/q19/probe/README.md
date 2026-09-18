# Built-in derive body decision probe

This is preserved decision evidence. It does not modify the Overarcher checkout,
its dependency manifest/lockfile, or Cargo's registry source. It does not choose
an implementation policy for the product.

## Question

Published rust-analyzer 0.0.352 replaces standard built-in derives with synthetic
implementation/method identities. These identities have no AST bodies. Overarcher
correctly reports those omitted bodies as coverage gaps even when every emitted
observation resolves.

## Published-release boundary

Downloaded published source archives show ordinary expansion in 0.0.311 and the
synthetic optimization in 0.0.312. Upstream commit
`5fbff1d7fba677a06733ab7745c20eb5d64507bb` introduced the optimization (committed
2025-12-25). Version 0.0.311's source revision is
`9d58a93602913a1a2ecff29422eb4da67d304d9d`; version 0.0.312's is
`be6975f8f90d33a3b205265a0a858ee29fabae13`.

The archive evidence is under `/tmp/overarcher-ra-derive-audit/`.

0.0.311 API examples that would require adapting current code:

- `Semantics::expand_derive_macro(&ast::Attr)` returns
  `Option<Vec<ExpandResult<SyntaxNode>>>`; 0.0.352 takes `&ast::Meta` and preserves
  per-derive missing expansions with an additional inner `Option`.
- `HasSource` and `Semantics` in 0.0.311 have no `source_with_range` method. Ordinary
  derived functions use `source()` and expose a function AST.
- `CargoConfig` in 0.0.311 has no `metadata_extra_args` field.
- The published dependency set uses Salsa 0.25.2 and declares Rust 1.91;
  0.0.352 uses Salsa 0.28.2 and declares Rust 1.98.

The core `load_workspace`, `to_crate_graph`, and `remove_crates_except` interfaces
are broadly similar. A downgrade is feasible, but changing all related pins and
validating today's Rust 1.98/sysroot, macro server, dependencies, and GlassDB source
would be required. No 0.0.311 compilation or compatibility claim was made here.

## Current-release experiment

`local-derive-bodies.patch` adds a comment and one predicate to the existing
0.0.352 name-resolution collector. It bypasses the synthetic optimization for
`CrateOrigin::Local` and uses the unmodified upstream ordinary expansion path.
Registry and sysroot crate origins retain the optimization. Cargo's project model
can also mark local path dependencies as `Local`; this is broader than only the
explicitly selected workspace root.

The copied vendor source contains 71 files / 1,498,174 bytes (~1.43 MiB actual,
1.7 MiB filesystem usage). Exactly `src/nameres/collector.rs` differs. A maintained
vendor copy or upstream patch would need attribution and regression coverage;
this scratch artifact is not itself a product integration.

`main.rs` loads `fixture/` through a copied current loader with build scripts and
proc macros disabled. The fixture has a handwritten `Leaf::clone` and
`#[derive(Clone)] Holder { leaf: Leaf }`. The probe requires a real derived
function AST, finds its generated field `.clone()` call, and requires HIR to
resolve that call to the handwritten `Leaf::clone`. It also requires synthetic
methods to remain present on `core::cmp::Ordering`, proving the external/sysroot
fast path stays active. No derived body or call target is invented by the probe.

The unpatched copied Overarcher binary emits 11 observations and one missing
`Holder::clone` body coverage note; see `baseline.json`. The isolated patched
build log is in `build.stderr`. Probe output and diagnostics are in `probe.json`
and `probe.stderr`. The HIR probe passed: the generated `leaf.clone()` call resolves
to the handwritten `Leaf::clone`, and six synthetic `core::cmp::Ordering` methods
remain on the sysroot fast path.

The separately compiled frozen B20 collector (`collector_probe.rs`, copied
`semantic/` and `model.rs`) also passed: 22 observations, zero unresolved, zero
coverage notes, `complete: true`, and an explicit `Holder → Leaf::clone` method
use with `macro_callsite` source precision. See `collector.json` and the compact
`result-summary.json`. The product source candidate is `b1d833a`.

Reproduce without touching the product checkout:

```sh
CARGO_TARGET_DIR=/tmp/overarcher-builtin-derive-target cargo build --offline \
  --manifest-path /tmp/overarcher-builtin-derive-probe/Cargo.toml \
  --bin derive-body-probe -j 1
/tmp/overarcher-builtin-derive-target/debug/derive-body-probe
CARGO_TARGET_DIR=/tmp/overarcher-builtin-derive-target cargo build --offline \
  --manifest-path /tmp/overarcher-builtin-derive-probe/Cargo.toml \
  --bin collector-body-probe -j 1
/tmp/overarcher-builtin-derive-target/debug/collector-body-probe
```

A successful small fixture only establishes feasibility. Full native/simulation
GlassDB completeness, derive semantics, memory use, and runtime still need
validation after the human chooses a dependency policy.

## Recreate the scratch dependency after temporary files expire

This directory preserves the probe sources and lockfile, but not the third-party
vendor copy. Copy this directory to a fresh temporary directory, recreate
`vendor/ra_ap_hir_def` from the official `ra_ap_hir_def` 0.0.352 published crate,
and apply `local-derive-bodies.patch` from the `vendor` directory with `patch -p0`.
The published archive is
`https://static.crates.io/crates/ra_ap_hir_def/ra_ap_hir_def-0.0.352.crate`.
Its license/provenance files must remain in the temporary vendor copy.

Then use `cargo build --locked --manifest-path <scratch>/Cargo.toml --bins -j 1`
and run both probe binaries. A normal online Cargo build can populate missing
registry dependencies; the original experiment used already cached dependencies.
The fixture and source-mapping IDs include physical paths, so regenerated hashes
and IDs can differ; the assertions compare semantic identity and relationships.
Do not add the vendor patch to the product until the maintenance decision is made.
