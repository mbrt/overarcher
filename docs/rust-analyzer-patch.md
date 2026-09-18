# Pinned rust-analyzer derive-body patch

Overarcher uses rust-analyzer `0.0.352` with one local patch to
`ra_ap_hir_def`. It preserves syntax bodies for built-in derives on local
crates, allowing the report to observe uses inside generated methods. The user
approved maintaining this patch on 2026-09-18.

Upstream normally represents some built-in derives as synthetic implementation
and method identities without syntax bodies. Those identities are sufficient
for many semantic queries, but cannot supply the method-body observations that
Overarcher reports. The patch selects rust-analyzer's existing ordinary
expansion path for local crate origins. It adds no generated code, alternative
derive implementation, or invented call target.

## Exact change and scope

The complete maintained change is
[overarcher-local-derive.patch](../vendor/ra_ap_hir_def/overarcher-local-derive.patch).
It adds a comment and this condition to the existing fast-path predicate in
[the name-resolution collector](../vendor/ra_ap_hir_def/src/nameres/collector.rs):

```rust
&& !self.def_map.krate.data(self.db).origin.is_local()
```

The rest of the published crate is unchanged. Cargo applies it through
`[patch.crates-io]` in the repository's [Cargo.toml](../Cargo.toml). All
rust-analyzer package versions remain pinned to `0.0.352`; the root lockfile
retains its existing transitive versions, including Salsa, `salsa-macros`, and
`salsa-macro-rules` `0.28.2`. The project and vendored crate require Rust `1.98`.

The condition follows rust-analyzer's crate origin, not Overarcher's selected
root list:

| Cargo source | Built-in derive representation |
| --- | --- |
| Workspace members | Ordinary expansion with method-body syntax |
| Local path dependencies, including paths outside the workspace | Ordinary expansion with method-body syntax |
| Registry and Git dependencies | Upstream synthetic optimization remains enabled |
| Sysroot crates such as `core` and `std` | Upstream synthetic optimization remains enabled |

Cargo's project model classifies packages without a registry/Git source as
local; sysroot crates receive a separate language origin. The patch can
therefore add work for external path dependencies as well as analyzed workspace
roots. Their actual expansion cost depends on the project. Root selection does
not narrow this predicate. All existing feature/cfg selection, macro execution
permission, expansion errors, and incomplete-source handling still apply.

## Source and license provenance

The authoritative baseline is the exact
[published crate archive](https://static.crates.io/crates/ra_ap_hir_def/ra_ap_hir_def-0.0.352.crate),
containing 70 files and 1,497,974 uncompressed bytes:

```text
package: ra_ap_hir_def
version: 0.0.352
archive SHA-256:
75b677c3aa89a9b9200d14ea84ecf9cd196c1480ba48e76c5b155eabfd1a0da5
```

The preserved
[.cargo_vcs_info.json](../vendor/ra_ap_hir_def/.cargo_vcs_info.json) records
upstream revision
[`682a84e95b5a52cf06e9822fcaa4f628738554bf`](https://github.com/rust-lang/rust-analyzer/commit/682a84e95b5a52cf06e9822fcaa4f628738554bf),
path `crates/hir-def`, and `dirty: true`. That last field belongs to the
published package metadata: it is why the archive checksum, rather than an
assumption of equality with the Git tree, defines this baseline. The normalized
published manifest and its original form are both retained.

The upstream authors are the rust-analyzer team; the published license is
`MIT OR Apache-2.0`. The archive omits the license texts, so these files were
retrieved from that exact upstream revision and copied without modification:

| Included file | Official source | SHA-256 |
| --- | --- | --- |
| [LICENSE-MIT](../vendor/ra_ap_hir_def/LICENSE-MIT) | [Pinned upstream MIT license](https://raw.githubusercontent.com/rust-lang/rust-analyzer/682a84e95b5a52cf06e9822fcaa4f628738554bf/LICENSE-MIT) | `23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3` |
| [LICENSE-APACHE](../vendor/ra_ap_hir_def/LICENSE-APACHE) | [Pinned upstream Apache license](https://raw.githubusercontent.com/rust-lang/rust-analyzer/682a84e95b5a52cf06e9822fcaa4f628738554bf/LICENSE-APACHE) | `62c7a1e35f56406896d7aa7ca52d0cc0d272ac022b5d2796e7d6905db8a3636a` |

The vendor directory contains those two additional license files and the patch
file, alongside the published archive contents. It contains no Cargo registry
extraction markers, build output, or temporary probe files. Its preserved
upstream `Cargo.lock` is package provenance; Overarcher's root `Cargo.lock`
controls the product build.

## Verification and maintenance

The durable product regression is
`semantic_observes_members_impl_bodies_globs_values_and_macro_expansions` in
[tests/semantic.rs](../tests/semantic.rs), using
[the derived-body fixture](../tests/fixtures/semantic/core/provider/src/derived.rs).
It requires an observed method call from the otherwise uncalled derived
`CloneHolder::clone` body to the handwritten `CloneLeaf::clone`, with semantic
resolution and source evidence at the derive callsite. A stock synthetic
method identity alone cannot satisfy this assertion.

Run the focused product check with:

```sh
cargo check --offline --locked
cargo test --offline --locked --test semantic \
  semantic_observes_members_impl_bodies_globs_values_and_macro_expansions -- --exact
```

The integration check passed with the patched local crate and unchanged root
lockfile. Whole-GlassDB native/simulation verification and feature acceptance
are recorded separately.

For an analyzer upgrade, verify the new published archive and VCS metadata,
refresh both licenses if needed, and review the ordinary expansion path and
crate-origin mapping before carrying this condition forward. Compare the
vendored source against the archive so that only the intended collector
change remains. Run the derived-body regression and the supported GlassDB
profiles; check that local bodies have source while registry/Git/sysroot
origins retain the upstream optimization. If an upstream API can expose those
bodies without this patch, remove the Cargo override and vendor copy after
equivalent coverage has been verified.
