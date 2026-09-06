# TODO

Implementation work and open questions from the ongoing design discussion. See [docs/design.md](docs/design.md) for goals, rationale, and decisions.

## To implement

- [ ] Allow filtering out selected elements from a view, for example `glassdb-bench-scale` in the GlassDB example. Exclude their descendants and connected relationships consistently across text, JSON, and Mermaid, and recalculate the arrow-width legend for the remaining relationships.
- [ ] Evaluate semantic Rust extraction on GlassDB, including method receivers, field accesses, trait implementations, and generic references that the current syntax-based prototype cannot resolve reliably.
- [ ] Select and record the analysis configuration: Cargo targets, features, conditional compilation, and inclusion of tests and benchmarks.
- [ ] Improve coverage of macros, generated code, `#[path]` modules, and incomplete projects, retaining source evidence and explicit reasons for unresolved or skipped analysis.
- [ ] Define and document a versioned JSON contract for snapshots and selected views, including source revision, configuration, coverage, and element identity.
- [ ] Compare snapshots to report added and removed actual uses, interface changes, and encapsulation findings with source evidence. Depends on the identity and purity decisions below.
- [ ] Explain element roles and interfaces at each level, keeping source facts distinct from authored or inferred explanations. Depends on the interface model below.
- [ ] Identify refactoring targets and explain encapsulation findings from observed uses. Depends on agreeing how purity can be assessed.
- [ ] Regenerate documentation from recorded snapshots while preserving authored explanations and flagging disagreements with the source.

## Open questions

- [ ] What evidence shows that an actual use requires knowledge of an implementation detail rather than an appropriate interface?
- [ ] How should interfaces and their explanations be established: inferred from observed uses and conventions, explicitly described by users, or a combination? What role, if any, should language models have?
- [ ] Which semantic extraction approach should replace or complement `syn`? Evaluate rust-analyzer integration against coverage and maintenance costs.
- [ ] How should build scripts and procedural macros be handled, and what useful analysis should remain available when a project cannot build?
- [ ] How should element identities survive moves, renames, and configuration changes so snapshot comparisons remain meaningful?
- [ ] Should architectural groupings be possible across the Rust containment hierarchy?
- [ ] Which workflow should lead the next substantial iteration: browsing documentation, finding refactoring targets, or evaluating a change?
