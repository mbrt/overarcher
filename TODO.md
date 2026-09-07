# TODO

Implementation work and open questions from the ongoing design discussion. See [docs/design.md](docs/design.md) for goals, rationale, and decisions.

## To implement

- [ ] **HTML-001 — active (integration):** Interactive HTML prototype accepted by the user on 2026-09-07. Independent review and checks passed; completing merge and cleanup. Prerequisites: none. See the [task brief](docs/tasks/HTML-001-interactive-exploration.md) and [design](docs/design.md#interactive-html-exploration).
- [ ] Filter displayed elements by kind, e.g. include only structs and exclude functions.
- [ ] Focus on one component plus only its direct observed dependencies (one hop), hiding unrelated components.
- [ ] Keep browser and CLI projection semantics aligned as filtering and selection evolve; evaluate shared projection code or conformance fixtures before stabilizing the HTML output.
- [ ] Improve readability and interaction performance for large expanded diagrams; evaluate layout stability and snapshot size while retaining source evidence.
- [x] Filter selected elements with `--exclude`, including `*` and `?` patterns such as `glassdb-bench-*`. Descendants and connected uses are excluded across text, JSON, and Mermaid, and the arrow-width legend is recalculated. Checked on GlassDB and targeted filtering cases; see [view filtering](docs/design.md#what-a-level-should-show).
- [x] Resolve public module glob re-exports to their definitions before matching actual uses. Checked on GlassDB and CLI regression fixtures covering unused imports, chained/cyclic globs, ambiguity, shadowing, and visibility; see [the missing proto dependencies](docs/design.md#missing-dependencies-on-glassdb-proto).
- [ ] Include only selected packages and their observed dependencies up to a configurable depth: 1 includes direct dependencies, 2 also includes dependencies of those dependencies, and so on. Support multiple starting packages; dependency depth is separate from hierarchy expansion.
- [ ] Evaluate semantic Rust extraction on GlassDB, including method receivers, field accesses, trait implementations, and generic references that the current syntax-based prototype cannot resolve reliably.
- [ ] Extend import resolution beyond known public module globs: private/restricted globs, enum globs, and named exports or glob source modules that depend on other glob imports. Evaluate this with the semantic extraction work.
- [ ] Select and record the analysis configuration: Cargo targets, features, conditional compilation, and inclusion of tests and benchmarks.
- [ ] Improve coverage of macros, generated code, `#[path]` modules, and incomplete projects, retaining source evidence and explicit reasons for unresolved or skipped analysis.
- [ ] Define and document a versioned JSON contract for snapshots and selected views, including source revision, configuration, coverage, and element identity.
- [ ] Compare snapshots to report added and removed actual uses, interface changes, and encapsulation findings with source evidence. Depends on the identity and purity decisions below.
- [ ] Explain element roles and interfaces at each level, keeping source facts distinct from authored or inferred explanations. Depends on the interface model below.
- [ ] Identify refactoring targets and explain encapsulation findings from observed uses. Depends on agreeing how purity can be assessed.
- [ ] Regenerate documentation from recorded snapshots while preserving authored explanations and flagging disagreements with the source.

## Open questions

- [ ] Does expanding components in place remain readable on GlassDB, or should focusing on a component become the primary navigation as diagrams get larger?
- [ ] Should interactive documentation remain a generated snapshot, or should a local watch mode refresh analysis as source files change?
- [x] Why does the GlassDB diagram show no incoming dependencies on `glassdb-proto`? Its `pub use generated::*` was ignored during name resolution, leaving consumer references unresolved. Fixed and verified: `glassdb` and `glassdb-storage` now have incoming arrows to it. See [diagnosis and resolution](docs/design.md#missing-dependencies-on-glassdb-proto).
- [ ] What evidence shows that an actual use requires knowledge of an implementation detail rather than an appropriate interface?
- [ ] How should interfaces and their explanations be established: inferred from observed uses and conventions, explicitly described by users, or a combination? What role, if any, should language models have?
- [ ] Which semantic extraction approach should replace or complement `syn`? Evaluate rust-analyzer integration against coverage and maintenance costs.
- [ ] How should build scripts and procedural macros be handled, and what useful analysis should remain available when a project cannot build?
- [ ] How should element identities survive moves, renames, and configuration changes so snapshot comparisons remain meaningful?
- [ ] Should architectural groupings be possible across the Rust containment hierarchy?
- [ ] Which workflow should lead the next substantial iteration: browsing documentation, finding refactoring targets, or evaluating a change?
