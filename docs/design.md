# Overarcher: initial design discussion

Status: working proposal. The goals below come from the opening discussion; the model and implementation direction are hypotheses to refine.

## GlassDB semantic coverage decision (2026-09-18)

The user requested a complete GlassDB report after the existing command showed
46,432 unresolved observations. They selected **"Pinned rust-analyzer library
backend (Recommended)"** for implementation and validation. Use a pinned,
compatible rust-analyzer crate set behind the extraction boundary; the decision
accepts the library integration and build cost rather than selecting external
LSP as the report backend.

For the proposed main-workspace scope with native and simulation contexts kept
distinct, the user answered **"all workspace targets, but we should exclude
tests"**. Cover the non-test workspace targets, including benchmarks; omit
integration-test targets and code enabled only by `cfg(test)`. Keep native and
simulation contexts distinct, record effective features/target/cfg inputs, and
leave the separately excluded fuzz workspace outside this scope. Configuration
selection must not silently combine mutually exclusive runtimes.

The user selected **"Allow for GlassDB; label incomplete output partial
(Recommended)"** for local project/dependency build scripts and procedural
macros. This permits execution needed for GlassDB's semantic analysis. It does
not establish automatic trust of other repositories. Preserve explicit opt-in
and show remaining loading, expansion, traversal or resolution gaps as partial
coverage. The source-regeneration binary and project tests need not be run just
to analyze their source.

Completeness requires accounting for source previously skipped as well as
resolving the existing observations. A known generic binding or trait dispatch
contract is a valid semantic target; it does not require inventing a concrete
runtime type or callee. An unknown target or relevant omitted source remains a
gap. The rationale is the user's complete-report goal and chosen test exclusion;
human acceptance of the resulting feature still follows implementation and
independent review.

### Builtin-derived bodies (2026-09-18)

After a reviewed fixture experiment exposed an upstream optimization that omits
builtin-derived method bodies, the user selected **"Patch the current pinned
backend (Recommended)"**. Keep rust-analyzer `0.0.352` and maintain the small
`ra_ap_hir_def` patch that requests upstream full derive expansion for local
crates. Local includes workspace members and outside-workspace path dependencies;
registry/git dependencies and the sysroot retain the optimization. Preserve
upstream source, licenses, exact patch provenance, and a regression that checks
an actual generated call against its resolved method identity. Validate full
native/simulation reports and performance after integration. This dependency
maintenance choice does not replace final feature review and human acceptance.

## Accepted GlassDB semantic reports

The user answered **"Accept B20"** for reviewed candidate `face620`, accepting
the pinned backend and approved local-derived-body patch as demonstrated in the
complete native and separate simulation reports, excluding tests. The recorded
GlassDB revision has 94,463 native and 96,304 simulation observations, with zero
unresolved observations and zero coverage gaps in both configurations.
Incomplete analyses remain visibly partial; unsupported lexical macro ordering
is recorded as a gap. The default syntax extractor remains available, while
semantic analysis requires `--semantic` and build/proc-macro execution requires
per-invocation `--allow-build`. See the [semantic guide](semantic-analysis.md),
[measured results](research/glassdb-semantic-results.md), and
[accepted reports](../artifacts/demos/b20/index.html).

## Goals

Given a Rust project, discover its crates, modules, types, and their relationships. Present this structure hierarchically, so opening an element reveals its internal structure. A level is pure when it can be explained through its elements' interfaces without inspecting their implementations.

Serve both humans, through diagrams, and agents or automation, through a structured representation. Use the same information for self-updating documentation, identifying refactoring targets, and evaluating changes that weaken encapsulation. Rust is the initial language; later language support is a possibility, not a requirement for the first implementation.

Clarification from the discussion: assess what types actually use, including uses Rust permits. Accessibility alone must not create an encapsulation finding. A broadly accessible item with no observed consumers is not an observed dependency.

## Central hypothesis

We need a containment hierarchy **and** a graph of relationships. Containment answers “where does this belong?” Relationships answer “what does this depend on?” An interface explains which knowledge another element is expected to rely on.

A diagram is a projection of this model at a chosen level. The machine-readable model is a first-class output: agents should be able to request the same level, follow the same relationships, and inspect the same supporting evidence as humans.

```mermaid
flowchart LR
    Rust["Rust project + analysis configuration"] --> Extract["Extract structure and relationships"]
    Extract --> Facts["Source facts + coverage"]
    Intent["Intended interfaces and explanations"] --> Model["Architecture model"]
    Facts --> Model
    Model --> Level["Project a level"]
    Level --> Human["Interactive diagram / static documentation"]
    Level --> Agent["JSON / text for agents"]
    Model --> Compare["Compare snapshots and explain findings"]
```

These are responsibilities, not proposed crates or services. There is no need to decide a plugin architecture or deployment model yet.

## Source structure and presented structure

The starting navigation is workspace → package → crate → Rust module → nested modules and types → members. A package may contain several compilation targets; package and crate must not be treated as synonyms. Cargo supplies package and target metadata. [Cargo targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html), [cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

This navigation is not a literal syntax tree. Functions are also elements; methods can be presented under their types while retaining their actual declarations in impl blocks. Trait implementation and type membership are explicit relationships. Avoid forcing all semantic relationships into a single ownership tree. [Rust implementations](https://doc.rust-lang.org/reference/items/implementations.html).

Initially, use the actual Rust module hierarchy. Whether users should be able to add architectural groupings across that hierarchy remains open.

An element needs an identity, kind, containing element, and source evidence. A relationship needs its source, target (possibly unresolved), kind, and evidence. Relevant kinds include calls, type use, field access, trait implementation, and re-export. Imports alone do not describe all these relationships.

Distinguish actual-use relationships from availability relationships such as re-exports. Aggregate actual uses by their owning types and then by their containing modules. Retain the specific member or expression as evidence. Field types, parameter and return types, trait constraints, construction, and uses in method bodies can all contribute; free functions need their own ownership rather than a fabricated owning type. An unused import or an accessible item alone must not count as actual use.

Keep definition identity separate from access path: an item defined deep inside a module can be exposed through a re-export. A long definition path does not establish an encapsulation problem. [Rust visibility and re-exports](https://doc.rust-lang.org/reference/visibility-and-privacy.html).

## What purity could mean operationally

At the crate level, suppose `search::Query` retrieves records through `storage::Store::get`. A useful explanation is “search asks storage for records.” The fact that a target might be implemented in a nested module does not undermine that explanation.

Now suppose `search::Query` decodes `storage::btree::Page` directly. If pages belong to storage's implementation, understanding search now requires knowing that representation. This is a candidate encapsulation problem even if Rust permits the access. Merely making `Page` accessible, while `Query` continues to use only `Store`, creates no actual-use finding.

Three things must remain distinguishable:

1. **Observed facts:** the item referenced, its access path, the source location, and applicable Rust visibility.
2. **Intended interface:** which operations, types, and contracts callers are meant to know at this level. The source of this intent must be recorded; an inferred interface is not a user declaration.
3. **Assessment:** whether the observed relationship uses that interface, reaches past it, or cannot yet be classified.

Proposed structural check: for each relationship crossing between elements displayed at a level, determine whether its use of the destination is covered by that element's intended interface. Keep violations and unresolved cases visible when collapsing descendants. Also account for incoming and outgoing relationships at the enclosing element's own interface.

This check is a proxy for the user's definition, not proof of purity. A public method can require callers to understand undocumented ordering or storage layout. Conversely, a publicly exposed low-level type can be an intentional, appropriate interface. Syntax and dependency counts cannot settle those cases.

Start with explained findings and coverage, rather than a single purity score. “No observed reach-through” must not become “proven pure.” Without intended interfaces, report observations and uncertainty instead of inventing architectural intent. Re-exporting an implementation type changes its accessibility, but does not by itself establish a better abstraction.

## What a level should show

Show the enclosing element's role and interface, its immediate children with their roles and interfaces, and relationships among them. Summarize relationships to the surrounding context separately. Opening a child reveals its implementation, recursively.

The default output shows only the workspace's first level, with its packages collapsed. Users can expand one or more elements in place while leaving siblings collapsed, or focus on a chosen element. Package and crate levels remain explicit; selectors can jump directly to a library or module by opening its ancestors. Text, JSON, and diagrams must use the same selected view. Source evidence and the complete snapshot require explicit requests so routine navigation stays compact.

`--exclude` filters the extracted model before projection: a matching element, its descendants, and uses with any known endpoint or member in that subtree are removed from the output selection. The option supports case-sensitive `*` and `?` patterns against names, full IDs, and module-path suffixes. Multiple patterns form a union. This applies to all output formats, including `--all`, and the diagram legend is recalculated from remaining relationships. Filtering retains the workspace root and records removal counts; it does not change source files or reduce extraction work. Unmatched patterns are allowed, while attempting to focus on or expand an excluded element reports an error. Coverage notes remain about the original extraction, and unknown targets cannot be filtered by identity.

In view diagrams, arrow width represents the number of observed uses between each displayed pair. The legend shows sample arrows for the minimum, median, and maximum counts. The prototype uses a logarithmic width scale calculated from the current view; widths across different views are therefore not directly comparable. Exact counts remain available in text and JSON. This visual weight expresses observation volume, not architectural quality.

When projecting a relationship, map each endpoint to its nearest displayed ancestor. Aggregate matching relationships for readability, but retain their kinds, evidence, and findings. Relationships wholly inside one collapsed element belong to its lower-level view; indicate descendant findings separately without mislabeling them as failures of the current level. Collapsing everything into one box cannot certify its contents.

Explanations should cite source facts and distinguish authored or inferred intent. An optional language model could help draft summaries or propose findings; it should not be required to extract the graph or silently turn a guess into an architectural rule.

## Outputs and change evaluation

Proposed outputs are a versioned JSON snapshot, a query for a chosen level, a human diagram generated from that query, and a comparison between snapshots. The prototype's JSON is illustrative, not a committed format.

A comparison should separate source changes, intended-interface changes, and resulting findings. Useful examples are a new dependency on an implementation type, an implementation type newly used in a method signature, or a caller that no longer needs to understand storage pages. Availability changes can be recorded as facts but cannot create actual-use findings on their own. Preserve source evidence in the report so refactoring targets are actionable.

Self-updating documentation means regenerating views from a recorded snapshot, including its source revision and analysis configuration. Preserve authored intent separately. If code invalidates that intent, flag the disagreement instead of silently rewriting the intent to match the new code.

Stable comparison requires identities beyond line numbers. Start by matching package/target/module/item identities within comparable configurations; handle moves and renames as uncertain matches until a strategy is validated. Deterministic ordering keeps mechanical changes from creating diagram and JSON churn.

## Rust extraction: initial experiment

The current prototype uses Cargo metadata for workspace/package/target discovery and `syn` for parsing source and visiting type/expression syntax. This lets us try the graph on real source while keeping name matches explicitly provisional. [syn parsing](https://docs.rs/syn/2.0.117/syn/fn.parse_file.html), [syn traversal](https://docs.rs/syn/2.0.117/syn/visit/trait.Visit.html).

Evaluate semantic extraction through rust-analyzer before committing to the production approach: its architecture includes module structure, name resolution, type inference, and macro expansion, and explicitly describes unstable library interfaces. The parser-only prototype labels unmatched relationships as unresolved; it cannot replace semantic analysis. [rust-analyzer architecture](https://rust-analyzer.github.io/book/contributing/architecture.html).

Every snapshot needs an analysis configuration and coverage report. Rust supports conditional compilation, so the graph depends on configuration; “any Rust project” should mean useful results with stated limitations, not a silent claim to represent all configurations. [Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html).

The extraction experiment should cover nested modules, re-exports, separate impl blocks, trait calls, macros, and incomplete code. Record what was resolved and what remains unknown. Decide feature/target selection and how build scripts and procedural macros are handled before claiming broad project support.

## First prototype

The prototype is the project itself: a Rust CLI operating on real Rust source. Run it on the [editable example project](../fixtures/catalog/src/search.rs), then change that source and rerun.

Question: **can we navigate a hierarchy and its actual type uses through the same model for both audiences?**

```sh
cargo run -- fixtures/catalog
cargo run -- fixtures/catalog --level catalog:lib:catalog
cargo run -- fixtures/catalog --level catalog:lib:catalog::storage --format json
cargo run -- fixtures/catalog --level catalog:lib:catalog --format mermaid
```

The fixture starts with `Query → Store → Page`; the re-exported and unused imported `Page` does not create a `Query → Page` use. Add a `Page` field to `Query` or change its method to call `Page::decode` and inspect the new observations. Both text and JSON retain source evidence; level projections aggregate uses and preserve unknowns. See the [README](../README.md) for the exact edits and commands.

The initial implementation separates extraction (`src/extract.rs`), the model and level projection (`src/model.rs`), and CLI output (`src/main.rs`). These are provisional module choices. No purity rules, intended-interface configuration, generated explanations, or semantic snapshot comparison are implemented yet. Keep refining this runnable project as the design develops.

Initial experiment: the example produced `Query → Store` and `Store → Page`, with no use created by the unused `Page` import. In a temporary copy, adding a `Page` field and replacing the call with `Page::decode` produced `Query → Page` observations pointing to its definition in `storage::btree`. Opening `Query` and `Query::run` retained the outgoing call evidence. The CLI also analyzed its own source. These observations validate a useful first exploration loop, not semantic accuracy on arbitrary Rust.

One design implication is already visible: both the original and changed example collapse to `search → storage` at the module level. Assessing purity therefore requires retaining the underlying type and member uses behind each projected relationship; the collapsed arrows alone are insufficient.

The next experiment uses `~/priv/glassdb-rs`: 11 workspace packages and 39 compilation targets. After resolving the public glob re-exports described below, the default view presents the 11 packages and 27 matched relationships between package pairs, with evidence hidden until requested. `--expand` opens several chosen elements in place; `--level` focuses on one element. The same selection drives text, JSON, and Mermaid. A [generated first-level diagram](examples/glassdb.md) records this example.

This experiment required simple syntactic matching across workspace path dependencies and re-exports. Dependency declarations populate the name lookup but create no use edges themselves. Renamed dependencies and custom library names were checked in a small temporary workspace; an unused dependency stayed absent from the graph until a type used it. External dependencies, type inference, trait implementations, and configuration selection still limit coverage.

## Missing dependencies on glassdb-proto

The missing arrows were a name-resolution gap. In GlassDB at HEAD `8a3ff3695c0b094d5421329d07a8e94fe467c2f6`, `crates/glassdb-proto/src/lib.rs` exposes its generated types through:

```rust
mod generated;
pub use generated::*;
```

The extractor already parsed the checked-in `generated.rs` and inventoried its types. It ignored the glob re-export, so consumers using `use glassdb_proto as pb` could not match paths such as `pb::StructuralLog` to `glassdb_proto::generated::StructuralLog`. The full snapshot contained unresolved consumer uses; the diagram projection had no resolved relationships to aggregate. This did not require running a build script or regenerating protobuf code.

Source evidence includes `crates/glassdb-storage/src/structlog.rs:49–50`, where `StructuralLog::to_proto` returns and constructs `pb::StructuralLog`, and `crates/glassdb/src/version.rs:65`, where `set_db_metadata` constructs `pb::DatabaseMetadata`. A minimal two-package reproduction failed with `pub use generated::*` and passed when only that line was replaced with a named re-export. Removing the consumer's `pb` alias while retaining the glob still failed, isolating the missing glob binding.

The fix expands public module glob re-exports before collecting actual uses. Known public bindings propagate to a fixed point, including through chained and cyclic globs. Each inferred binding retains a set of candidate definitions: collisions remain unresolved, while explicit names and declarations take precedence. Private and restricted declarations are not promoted. These rules follow the relevant [Rust glob import and shadowing semantics](https://doc.rust-lang.org/reference/items/use-declarations.html#glob-imports) within the prototype's partial inventory.

Re-running GlassDB restores **51 observed uses** of proto definitions: 50 from `glassdb-storage` (32 signature references, 17 constructions, and one body type reference) and one construction from `glassdb`. The same fix resolves 17 other observations through globs, including a previously missing `glassdb-bench-scale → glassdb-concurr` arrow. The overview now has **27 package pairs**, including both incoming arrows to `glassdb-proto`; excluding `glassdb-bench-*` leaves 9 packages and 19 pairs. The underlying inventory and total observations are unchanged: existing unresolved uses gained targets. The [example diagram](examples/glassdb.md) has been regenerated, including its width legend.

CLI regression tests in [tests/glob_reexports.rs](../tests/glob_reexports.rs) verify the missing edge, original definition/source identity, cycles, ambiguity, explicit binding precedence, and visibility. Removing the consumer's actual use while retaining its import removes the edge. Re-exports and dependency declarations still create no use observations themselves.

This is partial syntactic resolution, not full Rust name resolution. Private/restricted glob imports and enum globs remain unsupported. Named exports and source module paths are resolved before glob propagation, so ones that themselves depend on glob bindings can remain unresolved. Macro-derived methods, including protobuf decoding calls, still need semantic extraction. Missing arrows elsewhere must therefore be interpreted alongside coverage, not as proof that no dependency exists.

## Interactive HTML exploration

The user accepted the first version on 2026-09-07: “The first version looks good.” Subsequent accepted work added element-kind selection, independent incoming/outgoing context, and component removal with Undo. The [navigation guide](direct-manipulation.md) describes the current behavior; the paragraphs below record the original prototype.

The initial prototype explored whether clicking components and filtering immediately made the existing hierarchy easier to explore on GlassDB. The runnable CLI now accepts `--format html`, emitting one file with the source snapshot, styling, and browser code embedded. It opens locally without a server, network access, or a separate frontend build. This follows the latest direction in the discussion to explore interactive HTML as a project output.

The interaction state consists of a focus scope, expanded components, and wildcard exclusion patterns. The first view shows the workspace's immediate children. Clicking a component opens or closes its children in place. The component panel offers a focus action, and breadcrumbs return to enclosing scopes. Search locates components inside collapsed parts of the hierarchy. Pan, zoom, and fit help with larger views; arrow clicks show underlying observations and source locations. Exporting the view produces JSON with evidence for automation.

Filtering remains a selection operation before relationship aggregation. In HTML the full snapshot stays embedded, including initially excluded elements, so removing a filter restores them without re-running extraction. A hidden focus scope moves to its nearest visible ancestor; excluding everything leaves the workspace and filter controls available. The `--level`, `--expand`, and `--exclude` flags set initial browser state, and reset restores that state. The page shows the current scope, expansion, filter removal counts, relationship weights, and unresolved coverage as these change.

The Rust emitter in `src/html.rs` embeds the snapshot safely as JSON. `src/html_model.js` contains the DOM-independent projection, mirroring the Rust model's endpoint ownership, subtree filtering, grouping, and unresolved/internal accounting. `src/html_explorer.js` renders nested SVG components and ranks siblings by dependency direction, grouping cycles in the same band and wrapping large groups into rows. No extra dependency or layout service is required. This duplicates projection rules for the prototype; keeping browser and CLI semantics aligned needs an explicit approach before the format stabilizes.

Browser checks on GlassDB compared the initial view, wildcard exclusions, package/library expansion, focused storage, excluded module subtrees, and search navigation with CLI JSON. Displayed elements, expanded groups, relationship counts by kind, and internal/unresolved coverage matched. Arrow evidence, JSON download, empty views, filter clearing, and a narrower browser layout were also exercised. The first layout made labels too small; arranging dependency ranks vertically and wrapping large cycles made better use of the viewport. Dense relationships and large expansions still require zooming or focus, so readability remains an open design question.

This is an interactive snapshot, not live source analysis. Browser state is temporary, and regeneration remains a CLI operation. The full GlassDB file is about 17 MB because it retains all source evidence. Large diagrams and payloads need further exploration. We have not yet decided whether focusing should lead navigation on larger modules, or whether a local watch mode should refresh the snapshot. Those questions remain in TODO.

## Development workflow

Use [develop-backlog](../.agents/skills/develop-backlog/SKILL.md) for the reusable coordination loop, [AGENTS.md](../AGENTS.md) for project rules, and [TODO.md](../TODO.md) as the canonical queue. Keep implementation work and design questions separate; link substantial requirements, experiments, review evidence, and demos from each item. A short user prompt starts or resumes work within the requested scope.

Each implementation item has a separate branch and worktree so parallel agents can work independently. The coordinator owns queue updates and serializes integration. Separate worktrees still need distinct mutable runtime resources where jobs could interfere.

Commit work autonomously on the item's branch, including review fixes and recoverable checkpoints. Successful review authorizes an automatic local merge into the designated integration branch; new features need both adversarial review and human acceptance first. Check the combined result and review material conflict resolutions before merging. Record the resulting integration revision: copying changes into a working directory does not constitute a completed merge.

Important decisions require human feedback across all ticket types, including internal refactors, architectural changes, fixes, and documentation. When an agent identifies a consequential tradeoff not already settled by a human decision, pause the ticket and present a pointed question with options, consequences, a recommendation, and focused show-me evidence. Continue independent work while waiting. Record the answer here and link the resolved question before resuming; an unresolved decision prevents merging even if technical review passes. Choosing an implementation direction does not replace final human acceptance of a new feature.

Closing an item includes removing its worktree after preserving its work, review evidence, and useful artifacts. Sweep for leftover worktrees at run boundaries and between work batches. Active work and pending reviews retain their worktrees; old or orphaned worktrees require inspection before removal. The skill defines the cleanup and recovery procedure.

Tickets and their dedicated briefs are temporary development aids. Delete completed tickets once no other ticket references them; retain referenced completed tickets until those references disappear. Preserve enduring decisions, rationale, and reusable artifacts in project documentation, while Git history keeps the development record. Cleanup removes obsolete TODO entries and task files and repairs permanent-document links, rather than maintaining a permanent ticket archive.

After implementation and checks, a separate sub-agent conducts adversarial review. Implement or reject each finding with evidence and return the result to the reviewer until material findings are resolved. New features then require human acceptance, supported by a focused show-me artifact and an exercised project demo. Human feedback blocks only dependent work. Record actual acceptance before marking the feature done; routine implementation decisions remain autonomous.

The user approved this workflow on 2026-09-07. The skill defines the operational statuses, completion conditions, and cleanup procedures.

## Next discussion

Track implementation work and unresolved design questions in [TODO.md](../TODO.md). Keep this document as the record of design reasoning and answers as those questions are resolved.

## Selection filter decisions (2026-09-07)

The user chose “keep their uses when functions are hidden” for element-kind filtering. This is a display selection: hidden function and member boxes retain their source observations, aggregated through the nearest displayed ancestor. Containing hierarchy remains available for navigation. This differs from wildcard subtree exclusions, which deliberately remove elements and their connected observations.

For one-hop focus, the user confirmed “yes, selected + outgoing”: initially show the selected component and its outgoing observed dependency components collapsed, with expansion available. Hide incoming-only consumers, unrelated components, and transitive-only dependencies. Imports and declarations alone do not establish an observed dependency. Dependency selection is separate from hierarchy expansion.

The user accepted kind filtering on 2026-09-07 (reviewed `7e7b666`, integrated `8a7bc4b`). The outgoing-only proposal was subsequently replaced by the accepted [selective focused context](#selective-focused-context-2026-09-07) interaction; it is retained here as decision history, not a pending feature request.

## Direct-dependency component boundaries (2026-09-07)

The user chose “keep current component boundaries” for Q13. A direct-dependency selection uses the boundaries already displayed in the starting view: selected `search` keeps the collapsed `storage` dependency, while a view exposing `Query` and `Store` keeps those type boundaries. It does not automatically drill into referenced owners or choose a new same-depth/same-kind grouping. This preserves the user's current browsing abstraction; the resulting grouping intentionally depends on the starting view.

Capture the starting projection before collapsing the selected component and its outgoing dependency components. Use the existing nearest-displayed-ancestor mapping for observations from the selected component's subtree, retaining only the selected component and the boundaries reached by those outgoing observations. Hidden function/member boxes retain their observations; exclusions continue to remove excluded uses. Later expansion reveals contents within the captured components without selecting another dependency hop. Incoming-only consumers, unrelated components and transitive-only dependencies remain outside the selection. Source identities and evidence remain unchanged.

This settles the grouping choice alongside the earlier outgoing-only and initially-collapsed decisions. The subsequent selective-context implementation received independent review and human acceptance as recorded below.

## Selective focused context (2026-09-07)

The user accepted **Focus here** plus expandable surrounding context instead of a separate **Direct dependencies** mode (“sounds good”), then refined the interaction to two separate nodes, **Incoming context** and **Outgoing context**, allowing selective expansion. This supersedes the earlier outgoing-only, selected-component-collapsed mode for B02. Both directions remain available; users choose which to expose.

Focus continues to show the selected component's contents. Initially, incoming boundary uses are grouped into Incoming context and outgoing boundary uses into Outgoing context. Opening either reveals one level of directly connected external component boxes in that direction, initially collapsed. The two contexts expand and collapse independently. Preserve the component boundaries visible before focusing, following the earlier current-boundary choice. In the module-level example, focusing `search` shows `Query`; opening outgoing context reveals `storage`, while incoming context still groups `consumer`. Opening incoming context reveals `consumer` too.

Arrows retain their actual direction and source evidence. Hidden function/member kinds retain their observations; exclusions remove excluded subtrees and connected observations. Opening context introduces no unused-import, unrelated, or transitive-only neighbors. Expanding a revealed component exposes its Rust contents without adding a dependency hop; focusing that component and opening its context explores its own neighborhood. Breadcrumbs keep their ordinary scope-navigation role, with no separate **Exit dependencies** action.

A component connected in both directions retains its real identity and must not render twice or duplicate evidence when both contexts expose it. Collapsing one direction regroups that direction's relationships; the component stays visible if the other open direction still exposes it. The accepted implementation preserves this overlap behavior and its reversible controls.

At that stage the answer authorized a revised implementation. The refreshed demo subsequently passed checks, independent review and the human acceptance recorded below.

The user subsequently said the revised interaction “looks good” and requested that context boxes look different from regular components. The presentation refinement distinguishes synthetic context boxes with pale blue fills, dashed outlines and rounder corners while code components remain solid green. This visual choice changes no identity, evidence or navigation semantics; the refreshed demo makes the requested distinction reviewable.

The user approved the refreshed demo on 2026-09-07 (“approved”), accepting the implemented independent incoming/outgoing contexts and their distinct appearance in reviewed candidate `7c2a87d`. This completes feature acceptance of the revised focus interaction. Earlier pending-acceptance statements above describe the preceding design and review stages.

## Direct diagram manipulation direction (2026-09-07)

During the package-depth discussion, the user proposed removing the filter in favor of removing boxes and expanding context. They suggested that focusing one element expose context boxes that can be expanded or removed, and said the filter feels redundant. This supersedes the proposed package-overview-filter recommendation; neither option in that earlier comparison was accepted.

The direction explored was direct manipulation of the visible diagram using focus, context disclosure and removal. Exact removal semantics, recovery controls and the scope of “filter” were initially unresolved. At that point the user had not said whether to remove the existing element-kind controls or whether a removed box's connections should regroup into context. The previously accepted preservation of hidden-kind observations remained in force. The subsequent decisions below settled removal/filter scope, accepted the implementation, and retired the older numeric-depth/multiple-root request.

## Direct diagram manipulation decision (2026-09-09)

The user answered “ok, do that” to the proposed focus/context/removal flow. Implement the recommendation: Focus here establishes a view; opening Incoming context or Outgoing context reveals one level of neighbors; Remove from view folds a real box's connections into its surviving visible ancestor or appropriate context, retaining source observations. Context boxes keep their approved dashed blue appearance, and actual components remain solid green. Expose removal among the selected box's actions and provide Undo.

Replace the browser's Hide components pattern field with these diagram actions, keep Show element kinds, and do not add the proposed package/depth filter. Existing CLI exclusions remain available, including a way to restore initially excluded components in HTML. Dismissing a directional context hides that direction from the current view; as with directional collapse, shared neighbors remain when exposed by the other direction. Restoration and Undo make dismissal reversible. These are view operations, not source or analysis deletion.

This authorized a bounded implementation of direct diagram manipulation on the accepted one-component focus model. It does not authorize a combined multi-package focused scope or repeated dependency expansion while preserving the initial focus. The resulting demo was later accepted; the older package-depth/multiple-roots request was subsequently retired, as recorded below.

## Component removal and context ownership refinement (2026-09-09)

Reviewing the B16 demo, the user requested × directly on component boxes instead of the Remove from view action, and suggested context boxes should only expand and contract. Implement these revisions: real boxes can be removed reversibly; incoming/outgoing context remains available as disclosure controls. The earlier unaccepted directional-dismissal feature and its CLI state are withdrawn.

The user also asked what expanded context refers to when several components are visible. The existing model has one pair owned by the focused scope; revealing or expanding other components does not give them independent context. Owner labels and highlighting clarify that existing relationship. The ownership choice was resolved by acceptance of the demonstrated single-focus model below; separate context per visible component was not selected.

The user accepted the revised runnable demo on 2026-09-09 (“looks great, approved”), covering reviewed candidate `3faf5b1`: × on real component boxes, context expansion/contraction without dismissal, owner labels and neighbor/arrow highlights, and one incoming/outgoing pair per focused scope. This resolves the ownership question in favor of the demonstrated single-focus model. Expanding several components keeps that pair; focusing another component replaces it. Shared neighbors retain one identity and remain visible while either direction exposes them. Acceptance did not add numeric-depth/multiple-root selection; that earlier request was subsequently retired as recorded below.

## Package-depth request retired (2026-09-09)

The user answered “yes, use the approved navigation” to the choice between retiring the earlier numeric-depth/multiple-root request and keeping those capabilities as separate work. B05 is retired in favor of the accepted focus/context/removal interaction implemented by B16. This is a scope replacement, not a claim that numeric depth or multiple starting-package selection was implemented. Keep the approved navigation and its one incoming/outgoing context pair per focused scope. No additional B05 prototype, implementation or human acceptance is needed; the user's answer resolves Q17.

## Component arrow highlighting (2026-09-15)

The user requested highlighting incoming and outgoing arrows when hovering over a component. After receiving the implemented GlassDB view and screenshot, they instructed the agent to commit the work and update its status; this accepts the demonstrated behavior. Hover or keyboard focus emphasizes the arrows attached to that displayed box and their arrowheads, including self-loops and `This component`. Moving over the box's × control retains the highlight. Expanded children have their own attached arrows. Existing context highlighting remains available; hover temporarily takes precedence over prior focus or selected context. Arrow widths, evidence and the diagram state stay unchanged. See the [navigation guide](direct-manipulation.md) and [maintained example](examples/explorer/index.html).

## Source navigation destination (2026-09-15)

The user chose “In my editor” for opening a concrete use from a dependency arrow's evidence list, then named “Zed or VS Code”. Source navigation should open the current local file at the use's recorded line in either supported editor. The user subsequently requested implementation of the selector-and-links proposal through develop-backlog; feature acceptance follows the runnable demo and technical review.

Proposed implementation: offer a Zed / VS Code selector in the report and make each evidence entry's source location a link. Both editors accept an absolute path with a `:line:column` suffix: `zed://file/absolute/path.rs:42:1` or `vscode://file/absolute/path.rs:42:1`. [Zed's URL parser](https://github.com/zed-industries/zed/blob/69af529edc8f34277ed432953120ef71c555d949/crates/zed/src/zed/open_listener.rs) handles and percent-decodes `zed://file` paths before parsing positions; [VS Code documents its URL format](https://code.visualstudio.com/docs/configure/command-line#_opening-vs-code-with-urls). An initial `xdg-mime` check named both desktop entries, but the subsequent acceptance test exposed a missing Zed application cache; that check did not establish working desktop handoff.

Keep the existing file/line evidence and include the actual analysis root in the HTML payload so workspace-relative paths can be resolved correctly. Preserve already absolute paths, including source outside the workspace. Percent-encode paths before appending the position. A report generated for a workspace member must use Cargo's workspace root; the displayed input argument may name a member, manifest or single Rust file and is not a reliable base. Normal browser links can invoke the registered editor without adding a server. Verify emitted links and keyboard activation for both editors, relative and absolute source paths, special characters, and workspace-member/single-file inputs during implementation.

### Project context requested during source-link review (2026-09-15)

The user did not accept the initial source-link behavior: Zed reported “No apps available”, and VS Code opened the source file without the surrounding project. They want seamless navigation between graph and code. The next graph-to-code revision must open the analyzed project along with the recorded source location; the user subsequently selected optional local serve mode. Automatic code-to-graph navigation is not yet specified.

The Zed desktop entry and executable were valid, but the per-user `mimeinfo.cache` was absent: `gio mime x-scheme-handler/zed` found no application although `xdg-mime` returned a desktop-entry name. An isolated directory reproduced the failure and demonstrated that `update-desktop-database` fixed discovery. Rebuilding `/home/mbrt/.local/share/applications` on this machine made GIO recognize Zed; VS Code's default remained unchanged. A subsequent `gio open` of the fixture URL returned success without an error. This established handler discovery; the subsequently accepted local-serve implementation invokes the native editor commands directly.

Both editors accept a project directory and source position through their CLI. Stock file URLs contain one path and cannot express both in one launch. See the [project-navigation comparison](tasks/q13.md) for version-pinned source evidence and the comparison of a local serving process, a custom protocol helper, and opening the project first.

The user selected “Local serve mode (recommended): running command, no installation”. Add optional `--serve`: analyze the project, serve the interactive snapshot on loopback, and keep that process running to handle source clicks by invoking Zed or VS Code with project root plus file and one-based line. Preserve standalone HTML export. Use the editor's project-matching behavior instead of forcing the last active unrelated project. The graph's view and inspected relationship remain in place after launch. The first click must supply the project even if it was closed; repeat clicks should reuse project context. Report launch failures in the page. This is a one-time analysis, not watch mode; automatic editor-to-graph navigation remains unspecified. The user later answered “Accept B18” to the revised demo on 2026-09-15, accepting reviewed candidate `393155484717972e433b463c0318eb4d94000a6d`: project context, source line, reuse on repeated clicks and preservation of the graph in both editors. See the [source-navigation guide](direct-manipulation.md#open-the-source-of-a-use) and [runnable example](examples/explorer/README.md).

## Repeatable view URLs (2026-09-15)

The user chose “Retain latest view; use Undo (recommended)”. Update the current browser history entry as the graph changes; do not add an entry for each diagram action. Browser Back/Forward retains page-navigation behavior, while the existing Undo button handles diagram steps.

Save the normalized filters, removed components, expansion, captured incoming/outgoing context, focused scope, inspected component or relationship, and pan/zoom in the URL fragment. Refreshing or reopening that URL against the same snapshot restores the view. A URL without saved state starts at the generated initial view. The Undo stack, editor selection, and editor-launch credentials are not saved. Static reports work without a server; a live report's URL continues to require its originating server session. The user subsequently answered “Accept B15”, accepting reviewed candidate `e481acda29999ab3deed2073d4fca18387342894` on 2026-09-15 after the runnable demo, automated checks and independent review. This accepts saved filters, context, expansion, removals, focus, inspected evidence and camera across refresh/copied URLs, with existing Undo handling diagram steps. See the [saved-view guide](direct-manipulation.md#return-to-a-saved-view) and [maintained explorer example](examples/explorer/README.md).
