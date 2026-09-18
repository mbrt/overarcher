# GlassDB coverage: current baseline and semantic evidence

On 2026-09-18, Overarcher reproduced the user's **46,432 unresolved observations**
for GlassDB. They are missing analysis results, not 46,432 source errors.
The current extractor also omits code entirely, so reducing this counter alone
cannot establish a complete report.

## Reproduced baseline

Overarcher revision: `35c1e9f04da095956e248c488bffe17e976940d0`.
GlassDB revision: `774925b434000f84a1d91512ff4b8fbc2dd35a0d`, clean tracked files.
The full JSON uses the same extraction as `--serve`; no display exclusion was
applied. The [baseline record](glassdb-coverage-baseline.json) contains the exact
counts, output SHA-256, coverage notes and selected source observations.

| Unresolved observation kind | Count |
| --- | ---: |
| Receiver method calls | 19,981 |
| Explicit path calls | 8,477 |
| Field accesses | 6,615 |
| Macro invocations | 4,641 |
| Signature type references | 3,349 |
| Field type references | 1,660 |
| Body type references | 689 |
| Constructions | 469 |
| Trait bounds | 397 |
| Other type references | 154 |
| **Total** | **46,432** |

The snapshot contains 58,529 observations, 12,097 syntactic candidates, 7,032
elements, 36 discovered targets across ten workspace packages, and 217
deduplicated coverage notes. A syntactic candidate is not a compiler-confirmed
relationship. Targets and conditional alternatives can repeat source, while
unsupported code contributes nothing; these counts are not unique source uses
or a completeness denominator.

## Why the current extractor cannot finish the report

The [extractor](../../src/extract.rs) always gives method calls, field accesses
and macro invocations an unknown target. Its workspace-only lookup has no
external dependency or standard-library declarations, so names such as `Arc`,
`Vec`, `Result` and `tokio` also contribute unresolved uses. It does not model
generic bindings, associated-item resolution, full import scope or shadowing.

It also skips trait implementation bodies during both inventory and use
collection. The baseline contains 104 deduplicated notes about skipped trait
impls; that is not a count of all skipped blocks. Constants/statics, bare value
paths, enum variant identities and code inside unexpanded macro bodies provide
further gaps. Attribute macros and derives can add declarations or transform
source that the parser does not see. A complete replacement needs an inventory
and traversal check as well as better resolution of existing observations.

Concrete examples in the pinned GlassDB revision:

| Source | Required result |
| --- | --- |
| `crates/glassdb-storage/src/structural_intent.rs:55`, `self.collection.physical_prefix()` | Identify the method on `CollectionAddress` in glassdb-data. |
| Same file, line 77, `raw.participant_id` | Identify the field on the generated protobuf type. |
| Same file, line 48, `pb::StructuralIntent::decode(buf)` | Resolve the method provided through the `prost::Message` implementation. |
| `crates/glassdb-backend/src/middleware/logger.rs:45`, `self.inner.read(path)` | Traverse the currently skipped trait impl; identify `Backend::read` without claiming one runtime backend. |
| `crates/glassdb-concurr/src/shard.rs:47–48`, `T` and `self.shards` | Resolve the generic parameter and the field of its owner. |
| `crates/glassdb-storage/src/disk_cache/worker.rs:389`, `tokio::select!` | Account for source uses inside the macro, rather than one opaque invocation alone. |

## Fresh semantic feasibility sample

The [current cases](glassdb-coverage-cases.json) adapt the earlier twelve probes
to the current `structural_intent.rs` source. **Eleven of twelve probes returned
the expected definition.** The [recorded responses](glassdb-coverage-probe.json)
include the requested configuration, analyzer status and source positions.
Returned ranges were checked against the source. The unresolved case is
`pb::StructuralIntent::decode`: its checked-in struct derives `prost::Message`,
while procedural macros were disabled in this sample. An empty response alone
does not classify every possible reason for failed resolution.

Measured tool: `rust-analyzer 1.98.1 (48a229c 2026-09-01)`. The probe used cached
dependencies, default features, all-target discovery, `cfg(test)` enabled for
local crates, and the host target. Build scripts, procedural macros,
check-on-save and diagnostics were disabled; Cargo ran offline and locked.
The workspace-load log reported two inherited cfg overrides, which this probe
does not pin explicitly. This is a feasibility configuration, not the proposed
production configuration or evidence for simulation coverage. The twelve
queries and startup took 8.072 seconds; this is not full extraction performance.

The sample establishes useful semantic resolution on the current checkout. It
does not establish whole-project coverage, macro expansion, an embedded backend,
the cost of compiling that backend, or a zero-unresolved result.

## Choices needed for implementation

The comparison below was presented with this audit. The user subsequently
selected the pinned library backend, all workspace targets **excluding tests**,
and execution allowed for GlassDB with partial results labelled. The
[recorded decision](../design.md#glassdb-semantic-coverage-decision-2026-09-18)
governs implementation; the original recommendations below are retained to show
the choices that were presented.

```mermaid
flowchart LR
    Source["GlassDB source + dependency sources"] --> Config["Named native or simulation configuration"]
    Config --> Semantic["Semantic inventory, expansion and resolution"]
    Semantic --> Report["Observed uses with target and source evidence"]
    Semantic --> Gaps["Explicit gaps; report remains partial"]
```

| Decision | Recommendation | Alternative and consequence |
| --- | --- | --- |
| Extraction approach | Implement and validate a pinned rust-analyzer HIR library backend. | An external LSP process avoids Rust library integration but needs location-to-graph reconstruction. Syntax-only work cannot supply the demonstrated type-inference gaps. |
| GlassDB scope | Cover the main workspace's native targets, including tests/benches, and its supported simulation targets in separate contexts. | Native libraries/binaries first is narrower. The excluded fuzz workspace needs its own toolchain and configuration if requested. |
| Execution and incomplete output | Explicitly allow GlassDB/dependency build scripts and proc macros for semantic analysis; label incomplete output partial. | Disabling them leaves derived code unavailable. Failing incomplete runs instead of producing a partial report is another policy choice. |

The selected HIR approach follows rust-analyzer's documented semantic boundary;
library integration and version pinning carry upgrade costs. See the official
[architecture](https://rust-analyzer.github.io/book/contributing/architecture.html)
and [execution configuration](https://rust-analyzer.github.io/book/configuration.html).
This audit uses the existing LSP research tool only; it does not implement the
selected library backend or select LSP as Overarcher's backend.

GlassDB's `Makefile` distinguishes native all-target/all-feature linting, native
tests, benchmarks, and simulation. Simulation sets both `--cfg sim` and
`--cfg tokio_unstable` and enables selected `sim` Cargo features. `cfg(sim)` and
the feature named `sim` are different inputs. `crates/glassdb-concurr/src/rt.rs`
selects mutually exclusive runtimes. One undifferentiated graph of every cfg
branch does not represent either program faithfully. Exact feature/target
profiles still need to be recorded before claiming completeness.

The acceptance target is complete source relationships within the agreed
non-test configuration contexts: methods, fields, trait impls, external targets,
generic bindings, and expanded source must all be accounted for. Runtime
dispatch can resolve to its trait contract without inventing a concrete
implementation. Any unknown target, unsupported construct, loading failure or
unexpanded source relevant to that scope keeps the report partial. Merely
giving an omission a reason does not satisfy the user's request for completeness.

## Reproduction

From the Overarcher checkout, with GlassDB at the revision above:

```sh
cargo run --quiet --offline -- ~/priv/glassdb-rs --all --format json > /tmp/glassdb-coverage.json
python3 docs/research/semantic-probe.py ~/priv/glassdb-rs /tmp/glassdb-coverage-probe \
  --cases docs/research/glassdb-coverage-cases.json
```

The probe needs rust-analyzer, Rust sources and cached dependencies. It starts
and stops its own server. It does not run GlassDB's tests, build scripts,
procedural macros or source-regeneration helper. Source positions in the JSON
responses are zero-based. Recheck snippets and expectations if GlassDB changes.
