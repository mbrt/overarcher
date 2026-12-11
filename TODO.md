# TODO

Implementation work and open questions. The goals, and how they map onto the
current architecture, are in [docs/design.md](docs/design.md). Status and
ownership follow [develop-backlog](.agents/skills/develop-backlog/SKILL.md).

The tag `prototype-v0` holds the earlier prototype. Its accepted behavior is
the reference for the items that port it. Read its files with
`git show prototype-v0:<path>`.

## Implementation

- [ ] **C01 — Publish to crates.io** — `waiting-human (decision: license, name)`. CI installs from Git until the command line is stable. Related: C10.
- [ ] **C02 — Actual-use extraction** — `blocked (D01)`. Extract the actual uses between the items of the listing: source item, target item, kind (call, field access, construction, type in a signature), and source location. Report coverage gaps, and label a report with gaps as partial. Accept when the fixture shows the prototype's case: `Query` uses `Store`, and an imported, unused `Page` gives no `Query → Page` use. [Rules](docs/design.md#actual-uses).
- [ ] **C03 — Large reports** — `ready`. A GitHub comment holds at most 65536 characters. A diff shows only the changed items, but a large refactor can still go past the limit. Decide whether the tool should fit a report to a size limit itself.
- [ ] **C04 — Seam changes in the report** — `blocked (C02, D02)`. Add the actual uses that a change adds or removes across a seam to the Markdown and JSON reports, with their source locations. The GlassDB comment rule must be able to read them. [Cases](docs/design.md#seams-in-a-change-review).
- [ ] **C05 — Analysis configuration** — `waiting-human (decision: D06)`. Select features, `cfg` flags, and targets, and record the configuration in each report. [Prototype policy](docs/design.md#analysis-configuration).
- [ ] **C06 — Levels** — `blocked (C02)`. Show one element and its children, with the uses between them aggregated to the displayed elements, as text and JSON. Port `--level`, `--expand`, `--exclude`, and `--kinds` from `prototype-v0`. [Levels](docs/design.md#levels-and-diagrams).
- [ ] **C07 — Diagrams** — `blocked (C06, D05)`. Render a level as a diagram. The scope, from Mermaid only to a port of the HTML explorer, comes from D05.
- [ ] **C08 — Encapsulation findings** — `blocked (C04, D02, D03)`. Report a use that reaches past an intended interface, with the use, the interface, and the reason. Keep other uses unclassified.
- [ ] **C09 — Documentation that stays current** — `blocked (C06, D03)`. Regenerate views from a recorded revision and configuration. Flag authored text that the code contradicts, and never rewrite it. [Design](docs/design.md#documentation-that-stays-current).
- [ ] **C10 — Versioned JSON contract** — `blocked (D04)`. Version the JSON output, with the revision, the configuration, the coverage, and the item identity. GlassDB CI already reads the `status` field, so changes to the JSON break it today.
- [ ] **C11 — Compare actual-use backends** — `ready`. Research for D01. Measure each candidate on GlassDB: run time for one revision, coverage, and how CI installs it. Candidates: the `ra_ap_*` backend of `prototype-v0`, the `rust-analyzer scip` output matched to rustdoc spans, and a nightly `rustc` driver. Write the result as a decision brief.

## Open questions

- [ ] **D01 — Backend for actual uses** — `blocked (C11)`. Which backend extracts the actual uses? The `prototype-v0` backend has full coverage on GlassDB, but takes about 338 s per profile, needs a patched `ra_ap_hir_def` that blocks `cargo install`, and needs upkeep at each upgrade. This replaces prototype Q05. [Why it is open again](docs/design.md#why-the-rewrite-started-from-rustdoc-json).
- [ ] **D02 — Evidence for a finding** — `waiting-human (decision)`. What evidence turns an actual use into a finding? The prototype recommended a recorded interface and a source-backed mismatch, with other uses left unclassified. Declared visibility is a new candidate for that evidence. This carries over prototype Q03, whose brief is `docs/tasks/q03.md` at the tag.
- [ ] **D03 — Source of intended interfaces** — `waiting-human (decision)`. Where does the intended interface come from: the declared tiers, authored intent, inferred suggestions that a person confirms, or a combination? The prototype recommended authored intent plus reviewable suggestions, with no required language model. This carries over prototype Q04, whose brief is `docs/tasks/q04.md` at the tag. [Options](docs/design.md#intended-interfaces-and-findings).
- [ ] **D04 — Identity across revisions** — `waiting-human (decision)`. Is the path enough to identify an item when the tool diffs actual uses, or should a person be able to confirm a move or a rename? The interface diff already uses the path. The prototype recommended path matching plus confirmed correspondences. This carries over prototype Q07, whose brief is `docs/tasks/q07.md` at the tag. [Trade-off](docs/design.md#identity-across-revisions).
- [ ] **D05 — Next workflow after the CI check** — `waiting-human (decision)`. Which job leads after the interface diff: seam changes in the CI report (C04), browsing levels and diagrams (C06, C07), or refactoring targets (C08)? For browsing, also choose between a port of the accepted HTML explorer and a smaller rebuild. Prototype questions Q01 (large diagrams), Q02 (watch mode), and Q08 (groupings) wait on this answer.
- [ ] **D06 — Configuration policy** — `waiting-human (decision)`. Should the tool port the prototype's GlassDB policy: non-test targets including benchmarks, native and simulation configurations kept apart, and build scripts and procedural macros only with a flag? The tool documents only the library crates of published packages (`cargo doc --lib`), so benchmarks and binaries are out of scope today. This carries over prototype Q12.
