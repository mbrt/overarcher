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
the scenario and field. A successful run reports `13 focused-context conformance scenarios passed` and
ends with `25 conformance scenarios passed; no projection drift detected`.
It also reports `36 removal/disclosure conformance scenarios and context restoration checks passed`.
Additional checks cover kind changes, capture restoration, shared neighbors, independent directional collapse, focus navigation and deep expansion.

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

The thirteen focused-context scenarios additionally compare the real browser focus operation with CLI `--focus`/`--context` and HTML initial state. They cover separate incoming/outgoing disclosure, package/type boundaries, a source already expanded, nested target roots (`Record` and its `read` method), deterministic direct `--level` context, hidden members, exclusions, and scopes without resolved neighbors. Text and Mermaid render all retained blocks; Mermaid renders each real root once. JSON records the focused scope, preserved boundary nodes, incoming/outgoing component IDs and open sides. Projected roots are separate from original element parents.

A second [source fixture](../tests/fixtures/dependencies/lib.rs) contains a shared reciprocal neighbor, an incoming-only consumer, an unrelated unused import and a transitive-only dependency. The check compares all four disclosure states with the CLI, closes one side while keeping the shared component expanded through the other, and compares the complete crossing-evidence multiset. It checks reversible exclusions, hidden function/member evidence, hidden captured type boxes, and the explicit refocus needed to reveal the next neighborhood. Further checks cover preserved visible ancestor expansion when requested member boxes are hidden. The Rust [focused-context regression](../tests/direct_dependencies.rs) separately checks source extraction, duplicate calls, unresolved observations, both directions, module/type boundaries, expansion without another hop, text/Mermaid output and rejected options.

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

## Direct diagram actions

The removal scenarios compare `--remove BLOCK...` against both generated HTML
initial state and direct browser interaction state. `view_removed` records
normalized real component IDs; `context.open` records the independently expanded
incoming/outgoing directions. Context boxes expand or contract; the remove action
applies to real component boxes. These are view choices: exclusions alone delete
source observations from CLI snapshots.

The 36 cases cross whole shared-neighbor removal, focused contents and members,
expanded neighbor contents, overlapping roots, every focused child removed,
kind selection and CLI exclusions with all four incoming/outgoing disclosure
combinations. They compare the complete visible evidence, including repeated calls, source locations,
unresolved observations, context metadata and exclusion counts. Additional checks
verify that reopening a partial context restores the right removed neighbors,
kind-hidden boundaries remain restorable, new focus starts with available collapsed
contexts, and clearing removal state recovers the original projection. Removing a
whole neighbor regroups its focus-crossing observations; its internal detail
becomes unavailable until that neighbor is disclosed again, as for closed context.

The Rust [direct-manipulation regression](../tests/direct_manipulation.rs) separately
checks regrouped source evidence, focused-own aggregation,
shared-neighbor retention, option validation and full-snapshot HTML embedding.
The CLI rejects removing its focused scope or an ancestor; the diagram exposes
× on displayed contents and neighbors, with focus/navigation as separate actions.
`--remove` resolves ordinary element selectors, without wildcard matching; `--exclude` retains its existing wildcard and evidence-removal semantics.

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
accuracy, GlassDB-scale performance, or arbitrary containment/context graphs. Extend the
fixture and scenario list as those behaviors become agreed requirements.
