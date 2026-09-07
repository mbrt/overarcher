# Semantic Rust extraction on GlassDB

Research date: 2026-09-07. **Recommendation for human decision:** prototype a version-pinned rust-analyzer HIR adapter for batch extraction, keeping the existing syntax mode available with its current uncertainty labels. The measured LSP experiment establishes that rust-analyzer can resolve useful GlassDB relationships without running its build scripts or procedural macros. It does not establish complete coverage or select the production architecture.

## Evidence and scope

The inspected GlassDB revision was `8a3ff3695c0b094d5421329d07a8e94fe467c2f6`. Its tracked source was clean; untracked `.agents/` and `.claude/` directories were left untouched. The Overarcher baseline was `822d40d88d42c7832cdf75d8c0971e1a0cbe63e8`. The measured executable was `rust-analyzer 1.98.1 (48a229c 2026-09-01)`, alongside `rustc 1.98.1`. Web/API observations below were read on the research date; they are not proof that a particular `ra_ap_*` library version was built or exercised.

The checked-in [evidence JSON](semantic-evidence.json) records the baseline counts and normalized LSP responses. [The probe](semantic-probe.py) uses `textDocument/definition` on twelve deliberately selected source locations. No semantic Overarcher backend, new production dependency, build-script execution, or procedural-macro execution was introduced. The ordinary Overarcher build used its existing dependencies; the restriction on execution concerns the analyzed project.

## What the syntax baseline misses

Running the existing CLI on GlassDB produced 6,071 elements and 47,215 observations across 11 workspace packages and 39 discovered targets. The snapshot has 10,306 syntactic candidates and 36,909 unresolved observations. These counts combine configuration alternatives and repeated source reached through different targets; they are not counts of unique compiler-resolved uses.

| Observation | Syntactic candidates | Unresolved |
| --- | ---: | ---: |
| Receiver method calls | 0 | 15,694 |
| Field accesses | 0 | 5,336 |
| Explicit path calls | 5,017 | 6,693 |
| Signature references | 3,320 | 2,875 |
| Trait bounds | 364 | 398 |
| Macro invocations | 0 | 3,668 |

These are measured baseline counts, supported by [the current visitor](../../src/extract.rs). It deliberately records method/field syntax without resolving receivers, excludes trait impls from inventory and body traversal, and treats generic paths as name matches. There are 93 **deduplicated limitation messages** about skipped trait impls, not 93 proven total impl blocks. Skipped code contributes no observations, so dividing the candidate count by all observations would overstate coverage. The scanner also omits uses such as bare value paths; an absent observation differs from an unresolved one.

## Targeted rust-analyzer results

Configuration: Cargo workspace loading with cached dependencies and sysroot discovery; host target; default Cargo features; all-target discovery; local `cfg(test)` enabled. Build scripts, procedural macros, check-on-save, diagnostic publication and cache priming were disabled; Cargo used `--offline --locked`; server threads were set to two. The installed server's inherited Cargo cfg overrides were `debug_assertions` and `miri`; **this experiment is not the final project analysis configuration**. The server reported no configuration errors. These settings and the possibility of build/proc-macro execution in defaults are documented by [rust-analyzer configuration](https://rust-analyzer.github.io/book/configuration.html).

Each row below is an actual definition response, manually checked against the source. Line numbers are one-based here; JSON stores LSP's zero-based positions. Paths in this table are relative to GlassDB's `crates/` directory.

| Case and source | Returned definition | Interpretation |
| --- | --- | --- |
| `structlog.rs:51`: `self.collection.physical_prefix()` | `glassdb-data/src/paths.rs:283`, `CollectionAddress::physical_prefix` | Resolves a cross-package receiver method. |
| `structlog.rs:73`: `raw.participant_id` | `glassdb-proto/src/generated.rs:323` | Checked-in generated struct fields work without regeneration. |
| `structlog.rs:39`: `self.to_proto()` | `glassdb-storage/src/structlog.rs:49` | Resolves an inherent method on `self`. |
| `structlog.rs:44`: `pb::StructuralLog::decode` | No definition | The prost-derived implementation is unavailable with proc macros disabled. |
| `glassdb-backend/src/middleware/logger.rs:45`: `self.inner.read(path)` | `glassdb-backend/src/lib.rs:184`, `Backend::read` | Resolves the trait declaration through `Arc<dyn Backend>`, not a proven runtime implementation. |
| Same file, line 43: `impl Backend for BackendLogger` | `glassdb-backend/src/lib.rs:182`, `Backend` | Resolves the implemented trait's identity; this is not yet an emitted implementation edge. |
| `glassdb-data/src/paths.rs:58`: `self.as_str()` inside `impl AsRef<str>` | `glassdb-data/src/paths.rs:25`, `DbRoot::as_str` | A use inside a trait impl that Overarcher currently skips. |
| `glassdb-concurr/src/shard.rs:47`: return type `&T` | `glassdb-concurr/src/shard.rs:35`, impl parameter `T` | A generic binding is identified as a parameter, not a concrete external type. |
| Same file, line 48: `self.shards` | Same file, line 32 | Resolves a field of a generic owner. |
| `structlog.rs:131`: `StructuralLog` after test `use super::*` | `glassdb-storage/src/structlog.rs:21` | Private test glob resolution. |
| `structlog.rs:49`: return type `pb::StructuralLog` | `glassdb-proto/src/generated.rs:308` | Original definition survives the public glob and crate alias. |
| `glassdb-concurr/src/shard.rs:19`: `rt::available_parallelism()` | `glassdb-concurr/src/rt/native.rs:147` | The selected configuration chooses the native re-export. |

Source: [GlassDB structural log](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-storage/src/structlog.rs), [backend logger](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-backend/src/middleware/logger.rs), [paths](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-data/src/paths.rs), [shards](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-concurr/src/shard.rs), and the recorded LSP responses.

**Eleven of twelve selected queries returned the expected definition.** This is a feasibility sample, not a random sample, recall estimate, full graph comparison, or proof of method-dispatch completeness. No generic monomorphization, associated-type substitution, trait implementation inventory, macro expansion, incomplete-project recovery, or all-source semantic extraction was measured.

A second invocation with warm filesystem/dependency caches took 7.06 seconds wall time for startup and all twelve queries; `/usr/bin/time -v` reported peak resident memory of 1,371,116 KiB (about 1.31 GiB). This is the probe process tree's recorded resource measurement, not a full extraction benchmark or an embedded-adapter build cost. It makes memory and startup cost material follow-up questions.

## Expanded glob-resolution cases

The dependency-free [fixture](semantic-globs.rs) compiles with `rustc --edition 2024 --crate-type lib --emit metadata`. Seven LSP probes all navigated to the intended declaration, including private imports, restricted imports, enum variants, a name re-exported after a glob, that name propagated through another glob, a glob source module introduced by an earlier glob, and explicit declaration shadowing. The [case list](semantic-glob-cases.json) and evidence JSON make the locations reproducible.

The syntax baseline provides a useful distinction: direct `named_after_glob::Renamed` already resolves after alias following, but `through_named_glob::Renamed` does not propagate; the module reached through a preceding **public** glob also remains unresolved. Private/restricted cases remain unresolved. The bare enum variant is not observed at all, although the function's explicit enum return type resolves. Explicit declaration shadowing resolves correctly. An import-only fixture cannot test actual-use coverage; these probes include uses, and navigation results are not themselves new Overarcher edges.

Rust permits module and enum globs, while item/named-import precedence is namespace-specific. Extending the current flat alias map needs visibility, block scope and separate type/value/macro namespaces, not only another propagation pass. [Rust use declarations](https://doc.rust-lang.org/reference/items/use-declarations.html#glob-imports).

GlassDB also exposes a configuration problem that a glob-only fix cannot settle: `rt.rs` conditionally re-exports `native::*` or `sim::*`. The syntax run reports seven ambiguous public names because it scans both alternatives; the LSP query selects the native declaration. The future configuration decision must distinguish Rust's `--cfg sim` from Cargo's feature named `sim`. [GlassDB runtime facade](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-concurr/src/rt.rs), [workspace configuration](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/Cargo.toml).

## Integration alternatives: source-supported capabilities and inferred costs

| Approach | Relevant capability | Tradeoff and unmeasured work |
| --- | --- | --- |
| Embed pinned `ra_ap_*` HIR/semantics | Direct syntax-to-definition, receiver, field and type queries; source mapping. | Best fit for typed batch edges, **inference**. Unstable library APIs require coordinated version pinning, an adapter boundary and upgrade checks. Compile time, distribution size and full-graph memory remain unmeasured. |
| External rust-analyzer over LSP | Definition/implementation/type-definition navigation through a stable protocol; no RA Rust dependency in the CLI. | Measured here for selected definitions. A graph still needs source traversal, ownership/kind classification, declaration mapping and configuration provenance; per-location queries may be expensive. A definition location is not a typed relationship contract. |
| rust-analyzer static index / SCIP | Batch symbols, definition ranges and occurrences designed for code browsing. | Useful comparison candidate; semantic edge kinds and configuration-aware owners still need reconstruction. The inspected SCIP CLI hardwires loading build outputs and a proc-macro server, so its config file alone is not established as a no-execution control. Not run here. |
| `rustc_driver` / compiler callbacks | Compiler pipeline state at chosen compilation phases. | Compiler integration is unstable and tied to compiler internals. Requires a deliberate build/configuration pipeline; useful recovery when dependencies fail is unmeasured. Not exercised here. |
| Continue syntax-only resolution | Existing low-dependency inventory and evidence behavior. | Preserves the current exploration loop; extending globs does not provide receiver inference or trait dispatch. Keeping it as a distinct fallback is a recommendation, not an agreed semantic compatibility contract. |

The architecture document explicitly distinguishes the unstable IDE library API from stable LSP. It separates project/crate configuration and loading from the semantic engine, so choosing HIR does not itself require allowing analyzed-project build execution. [rust-analyzer architecture](https://rust-analyzer.github.io/book/contributing/architecture.html).

`Semantics` exposes `resolve_method_call`, `resolve_field`, `resolve_path_with_subst`, `type_of_expr` and `to_def`. Its path result distinguishes type parameters from definitions; expression types can expose receiver adjustments. `original_range_opt` can fail to map an expansion precisely, while `original_range` can fall back to the macro-call range. Preserve that precision distinction in evidence. These are **read-source capabilities**, not library calls executed by this experiment. [HIR semantics source](https://github.com/rust-lang/rust-analyzer/blob/master/crates/hir/src/semantics.rs), [published API inspected as 0.0.341](https://docs.rs/ra_ap_hir/latest/ra_ap_hir/struct.Semantics.html).

The loading API inspected separately was 0.0.350 and exposes build-output loading and proc-macro-server controls. Do not mix these versions into a dependency proposal: a future spike must pin one compatible release set. [LoadCargoConfig](https://docs.rs/ra_ap_load-cargo/latest/ra_ap_load_cargo/struct.LoadCargoConfig.html).

The other comparisons follow the [LSP definition contract](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_definition), [rust-analyzer navigation behavior](https://rust-analyzer.github.io/book/features.html#go-to-definition), [StaticIndex source](https://github.com/rust-lang/rust-analyzer/blob/master/crates/ide/src/static_index.rs), [SCIP command loading](https://github.com/rust-lang/rust-analyzer/blob/master/crates/rust-analyzer/src/cli/scip.rs), and [compiler driver guidance](https://rustc-dev-guide.rust-lang.org/rustc-driver/intro.html). Source-level method lookup considers dereference/borrow candidates and traits; a naive spelling match cannot implement that contract. [Rust method-call rules](https://doc.rust-lang.org/reference/expressions/method-call-expr.html).

## Configuration, generated code and unresolved evidence

The offline metadata inventory contained 58 custom-build targets and 23 proc-macro targets across all returned packages, including platform/optional dependencies. These are inventories, not executed or necessarily active targets. Enabling macros is consequential even though GlassDB itself has no checked-in `build.rs`: its dependencies can supply build code. `glassdb-proto` checks in its generated types and makes regeneration an optional `regen-proto` binary gated by `regen`; this explains the resolved field and unresolved derived method. [Proto manifest](https://github.com/mbrt/glassdb-rs/blob/8a3ff3695c0b094d5421329d07a8e94fe467c2f6/crates/glassdb-proto/Cargo.toml).

A follow-up must explicitly record package/target selection, host or target triple, default and additional features, cfg flags including tests, sysroot/toolchain, resolved dependency versions, analyzer version, source revision/dirty state, and build/proc-macro policy. Production-native, simulation and test views should be compared as separately named experimental configurations before choosing defaults. Changing cfgs changes the program being described; merging their results without provenance would reintroduce the current `rt` ambiguity.

Recommend preserving reasons separately for unavailable dependencies, disabled expansion, missing generated output, inactive cfg, unsupported syntax and unresolved inference. The LSP's empty `decode` response alone cannot distinguish all those causes: the disabled derive and source inspection support the explanation in this case. Similarly, multiple navigation targets need investigation; a deterministic first result is not enough evidence. A trait-object call should retain the trait declaration unless a stronger analysis proves an implementation. [Rust conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html), [trait-object dispatch](https://doc.rust-lang.org/reference/types/trait-object.html).

## Decision brief for the next semantic implementation

**Which boundary should the next runnable semantic prototype use: a pinned HIR adapter, an external LSP process, or continued syntax-only improvements?**

```mermaid
flowchart LR
    S["Source + explicit analysis configuration"] --> A["Pinned HIR adapter\nTyped batch queries; library upgrade work"]
    S --> B["External LSP server\nStable protocol; graph reconstruction"]
    S --> C["Existing syntax extractor\nCurrent coverage limits"]
    A --> E["Observed uses + source evidence + unresolved reasons"]
    B --> E
    C --> E
```

Recommend **the HIR adapter spike** because Overarcher needs typed whole-project relationships, including impl ownership and generic identity, that navigation results do not directly supply. Keep its implementation isolated and pin the entire compatible RA crate set. The LSP option reduces Rust API churn and is viable if process integration and location-to-graph reconstruction are preferred. Syntax-only improvements have lower immediate integration cost but leave the largest measured unresolved categories untouched. Neither this recommendation nor the successful probes constitutes human approval.

The spike's acceptance evidence should compare all seven glob cases and the twelve GlassDB probes, inventory trait impls and their bodies, distinguish trait declarations from selected impls and generic parameters from concrete types, retain member/source identity, and measure full extraction time/memory plus cold adapter build cost. Add missing-dependency and incomplete-source fixtures with explicit coverage results. Hold build scripts and proc macros disabled until their separate human decision; selecting this adapter does not settle build execution, target/features, persistent identities, or the JSON contract.

## Reproduction

From the Overarcher checkout, with the inspected GlassDB source, installed rust-analyzer, Rust sources and dependencies already cached:

```sh
cargo run --offline --target-dir /tmp/overarcher-build-b06 -- \
  /home/mbrt/priv/glassdb-rs --all --format json > /tmp/overarcher-b06-baseline.json
python3 docs/research/semantic-probe.py /home/mbrt/priv/glassdb-rs /tmp/overarcher-b06-lsp
```

The probe records the exact requested configuration, server version, analyzer status, positions/responses and logs, and shuts the server down on completion. It requires each source snippet to occur exactly once; a changed GlassDB checkout can need updated cases. Inspect `results.json` and `server.stderr.log`; no navigation target is automatically interpreted as an actual-use edge. The helper uses a rust-analyzer-specific readiness notification in addition to standard navigation, and is experimental research equipment.

For the isolated glob cases:

```sh
python3 - <<'PY'
from pathlib import Path
import shutil
root = Path('/tmp/overarcher-b06-glob-fixture')
(root / 'src').mkdir(parents=True, exist_ok=True)
(root / 'Cargo.toml').write_text('[package]\nname = "semantic-glob-probe"\nversion = "0.0.0"\nedition = "2024"\n')
shutil.copyfile('docs/research/semantic-globs.rs', root / 'src/lib.rs')
PY
cargo generate-lockfile --offline --manifest-path /tmp/overarcher-b06-glob-fixture/Cargo.toml
rustc --edition 2024 --crate-type lib --emit metadata \
  -o /tmp/overarcher-b06-glob-fixture/probe.rmeta docs/research/semantic-globs.rs
python3 docs/research/semantic-probe.py /tmp/overarcher-b06-glob-fixture \
  /tmp/overarcher-b06-lsp-globs --cases docs/research/semantic-glob-cases.json
```

The fixture contains no dependencies, build scripts or procedural macros. No production Rust files need changing to reproduce this evidence.
