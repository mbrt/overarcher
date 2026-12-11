# Overarcher design

This document explains what Overarcher is for, what the current tool does, and
how the goals of the first prototype carry over to it. Open work is in
[TODO.md](../TODO.md). The words are defined in [CONTEXT.md](../CONTEXT.md).

## Goals

Overarcher shows the structure of a Rust workspace at successive levels of
detail, and shows how that structure changes. It serves two readers with the
same facts: a person who reads a report or a diagram, and an agent or a CI job
that reads JSON.

The structure has two parts:

- **Containment** answers where an item belongs: workspace, package, crate,
  module, type, member.
- **Relationships** answer what an item depends on. An interface says which
  knowledge other code is expected to rely on.

A level is **pure** when you can explain it through the interfaces of its
elements, without reading their implementations. Overarcher uses these facts
for four jobs:

1. **Review a change.** Show how the interfaces changed, and which new uses
   reach past an interface, for example a new use of an internal type of
   another crate.
2. **Browse the architecture.** Open an element to see the elements inside it
   and the uses between them.
3. **Find refactoring targets.** Point at uses that need knowledge of an
   implementation.
4. **Keep documentation current.** Regenerate views from a recorded revision,
   and flag where the code disagrees with the authored explanations.

Rust is the only language. Other languages are not a goal.

## What the current tool does

The current tool does part of job 1: the declared interfaces and their diff.

- It builds rustdoc JSON with a pinned nightly and `--document-private-items`.
  rustdoc resolves visibility, re-exports, and the item tree, so the tool does
  not need its own name resolution.
- It sorts each item into one tier of its crate: the user interface, a crate
  interface, or an internal interface. Private items are in no tier.
- It identifies an item by its path, and diffs two revisions by path.
- It renders the declarations as Rust code, one section per module, as
  Markdown with `diff` blocks. JSON holds the same entries, and `--from`
  renders a saved JSON file.

On GlassDB, a run that also builds the base revision takes about 26 s. GlassDB
CI runs it on every pull request and posts a comment when the user or crate
tiers change.

The tool reads only declarations. It cannot see what a body uses, so it cannot
report actual uses, and it has no diagrams or levels. Everything else in the
goals above is still to do.

## What the prototype built

The prototype is at the tag `prototype-v0`. It worked toward jobs 2 and 3, and
it found most of the hard problems. Read its documents with
`git show prototype-v0:<path>`, for example
`git show prototype-v0:docs/design.md`.

| Area | What `prototype-v0` had | State |
| --- | --- | --- |
| Model | Elements with containment, and actual uses with source evidence, aggregated to the displayed level | Accepted as the model |
| Extraction | A `syn` mode, and a `--semantic` mode on the `ra_ap_*` crates `0.0.352` with a patch to `ra_ap_hir_def` | Accepted for GlassDB (B20) |
| Coverage | Analysis configuration and coverage gaps in each report; an incomplete report is labelled partial | Accepted |
| Views | Text, JSON, and Mermaid of one level; `--level`, `--expand`, `--exclude`, `--kinds` | Accepted |
| HTML explorer | Focus, incoming and outgoing context, `×` removal with Undo, kind selection, search, saved view URLs, arrow evidence, view export | Accepted |
| Source navigation | `--serve` opens a use in Zed or VS Code, with the project | Accepted (B18) |
| Comparison | Snapshot comparison, findings, intended interfaces, documentation | Design only |

The accepted features have demos and guides in that tag:
`docs/direct-manipulation.md`, `docs/direct-dependencies.md`,
`docs/semantic-analysis.md`, and `artifacts/demos/`.

## Why the rewrite started from rustdoc JSON

The prototype could not serve as a CI check, for three reasons:

- **Cost.** The semantic run on GlassDB took about 338 s for each profile, and
  a diff needs two runs. The `ra_ap_*` crates also take a long time to build.
- **Publishing.** `cargo install` and crates.io ignore `[patch]`, so the
  derive-body patch blocks a plain install.
- **Upkeep.** The `ra_ap_*` interfaces are unstable, and each upgrade needs
  work.

An interface diff needs visibility, re-exports, and declarations, and rustdoc
JSON gives all three. So the rewrite kept only that path, at about 2,200 lines.
The actual-use graph needs bodies, which rustdoc JSON does not have. It comes
back as a second source of facts, with its own backend (D01).

## How each goal maps onto the new architecture

The rustdoc listing is the base. It already has the containment tree: each
entry records its module and its parent. Each goal adds to it as follows.

### Actual uses

An actual use is a dependency that a body or a signature shows: a call, a field
access, a construction, a type in a field or a parameter. A use needs its
source item, its target item, its kind, and a source location. Both ends must
be items of the listing, so that a use can tell which tiers it crosses.

The rules from the prototype stay:

- Accessibility is not use. A `pub` item that nobody calls is not a
  dependency. A re-export, an import, or a Cargo dependency creates no use.
- The definition path is not the access path. A type that is defined deep in a
  module and re-exported at the root is not a problem by itself.
- A generic binding or a trait method is a valid target. The tool does not
  invent a concrete callee.
- An unresolved use, or source that the tool could not read, is a coverage gap.
  A report with gaps says it is partial. A missing use is never proof of
  purity.

The backend is open (D01). The prototype's backend works, but it has the costs
listed above.

### Seams in a change review

A seam is a boundary between crates, or between modules of one crate. The
compiler already stops a use of a private item, so a seam report is about uses
that Rust allows. The cases from the prototype design:

- A crate starts to use another crate, or a module starts to use another
  module, where no use existed before.
- A new use of an implementation type that its crate exports as `pub`, for
  example a caller that decodes `storage::btree::Page` where it used to call
  `storage::Store::get`. No signature changes, so the interface diff shows
  nothing.
- A new use of a `pub(crate)` item from another module, which is a new
  internal seam.
- A signature that starts to mention an implementation type.

The first two cases can be reported mechanically from the use graph. To call
a use a problem, the tool needs to know the intended interface (D02, D03).

### Levels and diagrams

A level is an element and its direct children, with the uses between them.
Each use maps to the nearest displayed ancestor of each end, and the
aggregated arrow keeps its kinds and evidence. The listing gives the
containment, and the use graph gives the arrows. Text, JSON, and diagrams use
the same selected view.

Whether to port the HTML explorer, and how, is open (D05). The explorer is the
largest part of the prototype, and its accepted behavior is the reference for
any port.

### Intended interfaces and findings

The prototype kept three things apart, and the new tool keeps them apart too:

1. **Facts:** the item that a use reaches, its path, its location, and its
   visibility.
2. **Intent:** which items callers are meant to know at a boundary, and who
   said so.
3. **Assessment:** whether a use stays inside that intent, reaches past it, or
   cannot be classified yet.

The tiers give the tool a source of intent that the prototype did not have:
the visibility that the author declared. A `pub(crate)` item says "not for
other crates". It does not say whether `Page` belongs to the interface of
`storage` or to its implementation. D03 decides whether declared visibility
is enough intent for a first finding, or whether intent must be authored.

### Documentation that stays current

A view regenerated from a recorded revision is current by construction. The
hard part is authored text: if the code changes what an explanation says,
the tool flags the disagreement and does not rewrite the text. This needs the
intent model of D03.

### Identity across revisions

The interface diff matches items by path. A moved or renamed item shows as
removed at one path and added at the other. That rule is fine for interfaces,
because a move changes what callers must write. For a diff of uses, a rename
of a busy type makes every one of its uses look new. D04 decides whether
path identity is enough there.

### Analysis configuration

Rust code depends on features, `cfg` flags, and targets. Every report must say
which configuration it covers. The prototype's accepted policy for GlassDB:

- Cover all non-test targets, including benchmarks. Leave out integration
  tests and `cfg(test)` code.
- Keep native and simulation configurations apart. Never merge two runtimes
  that exclude each other into one report.
- Run build scripts and procedural macros only with an explicit flag on each
  run.

The current tool has only `--all-features`. It documents only the library
crates of published packages, with `cargo doc --lib`. D06 decides how much
of the policy to port.

## Prototype questions that still apply

These questions were open when the prototype stopped. Each one now maps to a
question in [TODO.md](../TODO.md), or waits on one.

| `prototype-v0` | Now | Note |
| --- | --- | --- |
| Q03 Purity evidence | D02 | The tiers add declared visibility as evidence. |
| Q04 Interface and explanation model | D03 | The tiers are a new option for intent. |
| Q05 Semantic extraction approach | D01 | Decided for the prototype. The decision is open again, because of cost and publishing. |
| Q07 Element identity | D04 | The interface diff decided paths for interfaces. |
| Q09 Leading workflow | Answered | The rewrite chose job 1, a CI check. D05 asks what comes next. |
| Q01 Large-diagram navigation | Waits on D05 | Only matters if the explorer is ported. |
| Q02 Snapshot or watch mode | Waits on D05 | |
| Q08 Groupings across Rust containment | Waits on D05 | |
| Q12 Configuration policy | D06 | Decided for the prototype. The new tool does not follow it yet. |
| Q20 Remaining semantic scope | Waits on D01 | |

The reviewed briefs for Q03, Q04, Q07, and Q09 are in `docs/tasks/` at the
tag. They compare the options with examples from the prototype's fixture.
