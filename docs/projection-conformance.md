# Browser and CLI projection conformance

Run the same selections through the Rust CLI and the pure JavaScript projection
embedded in its generated HTML:

```sh
cargo build --locked
node tests/projection_conformance.mjs target/debug/overarcher
```

The check needs Cargo, Rust, and Node.js (18 or newer). It uses only Node's built-in
modules; no package install or browser is needed. Run from the repository root,
and build the binary from the same checkout before checking it. With a separate
build directory, pass that binary explicitly:

```sh
CARGO_TARGET_DIR=/tmp/overarcher-build-b03 cargo build --locked --offline
node tests/projection_conformance.mjs /tmp/overarcher-build-b03/debug/overarcher
```

`cargo test` runs the Rust regression suite separately; it does **not** run this
Node check. The conformance process exits nonzero on the first mismatch and names
the scenario and field. A successful run reports `12 dependency conformance scenarios passed` and
ends with `25 conformance scenarios passed; no projection drift detected`.
Additional checks cover kind changes, capture restoration, and deep expansion.

The [fixture](../tests/fixtures/projection/Cargo.toml) has three workspace packages,
cross-package uses, nested modules, fields, methods, repeated identical call
evidence, Unicode names, an unused import and Cargo dependency, and unresolved uses both inside and outside focused
scopes. Its deliberately incomplete source is parsed by the prototype, not
compiled. The script copies it to a unique temporary directory, removes that copy
on exit, and leaves Cargo metadata artifacts out of the checkout. Cargo metadata
runs offline, and no server or shared port is used.

## What is compared

The [check](../tests/projection_conformance.mjs) requests a complete CLI snapshot,
detailed and compact CLI views, and generated HTML. It evaluates the real pure
model script from that HTML using Node's `vm`, then compares both the emitted
initial state and equivalent direct interaction state with the CLI. It does not
maintain a second implementation of projection rules.

The 25 common scenarios cover collapsed packages, one or multiple expansions,
automatic ancestor expansion, module/type/method focus, surrounding context,
source and target members, exclusions by names/IDs/module suffixes, wildcard
semantics, duplicate and overlapping patterns, and empty views. Comparisons cover:

- Scope and visible elements, including identity, kind, parent, and source.
- Expanded ancestor IDs and relationships grouped by endpoints and use kind.
- Every selected evidence record, including source location, spelling,
  resolution, owners, and members; repeated records retain their multiplicity.
- Internal and unresolved observation counts, exclusion roots and removal
  counts, and unchanged extraction limitation text and coverage-note count.
- Compact CLI observation counts and browser diagram pairs aggregated by kind,
  including the complete evidence records used by the arrow inspector.

The twelve dependency scenarios additionally compare capture through the real browser action with CLI `--dependencies` and HTML initial state. They cover package/type boundaries, an already-expanded selected source, nested target boundaries (`Record` and its `read` method), focused `@self`/`@outside` context, hidden members, exclusions, and sources with no resolved dependencies. Text and Mermaid must render all retained blocks, and Mermaid must render each captured root once. JSON metadata records the selected component, captured component IDs, starting scope/expansion, and projected roots separately from original element parents.

After capture, additional checks hide and restore a target, hide the captured type kinds, and verify unchanged captured membership and evidence. A regression also checks that requesting deep expansion still opens visible ancestors when the requested type's member boxes are hidden. The Rust [direct dependency regression](../tests/direct_dependencies.rs) separately exercises a consumer → selected → dependency → transitive chain, unused imports, reciprocal uses, duplicate calls, unresolved evidence, initially collapsed selection, module/type expansion, source exclusions and rejected selectors/options.

Normalization sorts object keys and unordered collections using deterministic
string comparison. It resolves evidence indexes to complete observation records
before comparing them. CLI exclusions remove observations and renumber evidence;
HTML keeps the complete snapshot and original indexes. Comparing numeric indexes
would therefore report false mismatches. Evidence is compared as a sorted list,
not a set, so lost duplicate observations still fail the check. Source paths and
line numbers are not stripped or rewritten.

## Intentional differences

The script checks these differences explicitly against the existing behavior:

| Situation | CLI JSON | Browser projection |
| --- | --- | --- |
| Focus is excluded | Rejects the selection. | Falls back to its nearest surviving ancestor. |
| Expanded element is excluded | Rejects the selection. | Removes that expansion. Ancestors already present in the initialized state remain expanded when they still have children. |
| Dynamic state names a missing scope or a missing/leaf expansion | Initial selectors are rejected in JSON **and HTML generation**. | A stale scope recovers to the workspace; unusable expansions are ignored. |
| Exclusions are cleared | Requires a new CLI selection. | Restores observations from the unchanged embedded snapshot. |
| Evidence and exclusion metadata | Evidence requires `--details`; exclusion metadata is absent without patterns. | The model retains evidence indexes and represents empty filters explicitly. |

These are input-handling and representation differences. For the surviving
selection, the check compares the same projection and evidence. The existing
design describes [reversible browser filters and focus recovery](design.md#interactive-html-exploration).

## Evaluation and limits

On 2026-09-07, all 25 common scenarios and the explicit recovery/restore checks
passed with Rust 1.98.1 and Node.js 24.8.0. No semantic drift was found within this
fixture. A temporary mutation that doubled only the browser's excluded-observation
counter made the package-exclusion comparison fail, confirming that the check
detects disagreement rather than merely running both implementations.
An independent review also substituted evidence index zero for every browser
diagram-pair observation while retaining pair counts. The revised comparison
rejected this mutation at the initial collapsed view by comparing full pair
evidence with duplicate multiplicity preserved.

This is a regression check for the existing duplicated projection logic. It does
not select a shared-code architecture or stabilize the JSON contract. Both
implementations can still share the same bug. The fixture guards against empty
evidence, but this finite set is not a proof for arbitrary snapshots or malformed
containment graphs.

The check exercises the pure model embedded in actual HTML, not DOM rendering,
click handlers, layout, arrow widths, or the JSON download handler. It compares
selected unresolved evidence and the internal count; CLI views do not expose the
identities of hidden internal observations. It does not validate extraction
accuracy, GlassDB-scale performance, or arbitrary dependency graphs. Extend the
fixture and scenario list as those behaviors become agreed requirements.
