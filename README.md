# Overarcher

Explore Rust project structure at successive levels of detail, for people and automation.

This is an early design exploration with a runnable Rust CLI prototype.

- [Working high-level design](docs/design.md)
- [Semantic analysis and configuration](docs/semantic-analysis.md)
- [TODO](TODO.md)
- [Domain vocabulary](CONTEXT.md)
- [Editable example Rust project](fixtures/catalog/src/search.rs)

The default mode collects partial syntax-based observations. Add `--semantic` to resolve uses with the pinned rust-analyzer backend; add `--allow-build` for each invocation that may execute project and dependency build scripts or procedural macros. Semantic reports record their configuration and remain partial when unresolved observations or coverage gaps remain.

Building Overarcher requires Rust 1.98; semantic analysis also needs the matching `rust-src` component. See the [semantic analysis guide](docs/semantic-analysis.md) for setup and coverage details.

The pinned backend includes a [small documented patch](docs/rust-analyzer-patch.md) that preserves built-in derive bodies for workspace crates and path dependencies, allowing their generated calls to appear in the report.

## Play with the project

```sh
# Show only the workspace's first level.
cargo run -- fixtures/catalog

# Focus on the modules directly inside the example crate.
cargo run -- fixtures/catalog --level catalog:lib:catalog

# Expand storage while keeping search collapsed.
cargo run -- fixtures/catalog --level catalog:lib:catalog --expand storage

# Generate a diagram from the same level.
cargo run -- fixtures/catalog --level catalog:lib:catalog --format mermaid

# Get the same view as JSON, with source evidence on request.
cargo run -- fixtures/catalog --level catalog:lib:catalog --format json
cargo run -- fixtures/catalog --level catalog:lib:catalog --format json --details

# Request the complete snapshot explicitly.
cargo run -- fixtures/catalog --all --format json

# Inspect another Cargo project, one Rust source file, or Overarcher itself.
cargo run -- /path/to/project
cargo run -- /path/to/lib.rs
cargo run -- .
```

In the example, `Query` uses `Store`; `Store` uses `Page`. `Page` is publicly accessible, re-exported, and imported into `search`, but that availability does not create a `Query → Page` use.

To introduce a real use, add `pub page: Page,` to `Query` in `fixtures/catalog/src/search.rs` and rerun. The graph now records `Query → Page`, backed by the field declaration. Change `run` to `Page::decode(&self.page)` to explore a direct call as well. Remove those changes to return to the original structure.

Text, JSON, Mermaid, and HTML start at the same first-level view. `--expand` opens one or more elements in place; siblings remain collapsed. Selecting a deeper element also opens its ancestors. `--level` focuses on one element's immediate children, retaining uses to the surrounding context. Selectors accept exact IDs, package names, or unambiguous names and module paths; ambiguous names produce an error with candidate IDs.

Use `--exclude PATTERN [PATTERN ...]` to filter out elements, their descendants, and connected uses before grouping relationships. Patterns match whole names, full IDs, or module-path suffixes. `*` matches zero or more characters (including path separators); `?` matches one character. Matching is case-sensitive, and other characters are literal. Quote patterns so the shell passes them through. The option can be repeated, and any matching pattern excludes an element.

Exclusions apply to focused and expanded views and to `--all`. The workspace root remains available even when all its contents are excluded. Unmatched patterns leave the output selection unchanged; focusing on or expanding an excluded element reports an error in text, JSON, and Mermaid. JSON records the filters, matched roots, and removal counts. HTML embeds the full snapshot and offers Restore excluded components for reversible initial exclusions; hiding its focused component moves the view to the nearest visible parent. Coverage notes still describe the complete extraction; unresolved targets cannot be excluded by target identity until they are resolved.

Use `--kinds struct` to display structs with their containing hierarchy, or choose several kinds, such as `--kinds struct enum trait`. Available kinds are `struct`, `enum`, `trait`, `type_alias`, `function`, `method`, and `field`; `all` restores every kind and `none` leaves the hierarchy. Packages, crates, modules, and ancestors needed to reach selected kinds stay available. Hidden functions and members still contribute their observations to the nearest displayed ancestor. Wildcard exclusions continue to remove both subtrees and their uses. `--kinds` selects a view and cannot filter a complete `--all` snapshot.

Use **×** on a component box to fold its connections into surrounding boxes or context. **Undo** recovers the preceding diagram, and **Restore removed** restores removed components. Context boxes only expand and collapse. These actions replace the browser's Hide components pattern field; Show element kinds remains available. `--remove BLOCK...` reproduces component removals in CLI output. See [direct diagram manipulation](docs/direct-manipulation.md).

```sh
cargo run -- fixtures/catalog --level catalog:lib:catalog --expand search storage --kinds struct
cargo run -- ~/priv/glassdb-rs --format html --level glassdb_storage --kinds struct > /tmp/glassdb-structs.html
```

Focused views have one **Incoming context** and **Outgoing context** pair for the focused scope. Each context names its owner; hover or keyboard focus highlights its revealed neighbors and crossing arrows. Click either to reveal that direction's directly connected external components, using the component boundaries visible before focus. Each side opens and closes independently. A shared neighbor is displayed once; closing one side groups its arrows again while the other side can keep that neighbor visible. The context nodes remain available as collapse controls after opening.

```sh
# Focus here from a module view, then disclose outgoing neighbors.
cargo run -- fixtures/catalog --level catalog:lib:catalog --focus search --context outgoing
# Open the disclosed storage module without adding another dependency hop.
cargo run -- fixtures/catalog --level catalog:lib:catalog --focus search --context outgoing --context-expand storage --format html > /tmp/search-context.html
```

`--level` and `--expand` establish the starting view; `--focus` performs the same action as **Focus here**. `--context incoming`, `outgoing`, or `both` discloses external neighbors, and `--context-expand` opens their contents. Direct `--level` views without a prior navigation step use the nearest sibling branches along the scope's real containment path. Imports and Cargo declarations create no neighbors by themselves. Further containment expansion keeps the same neighborhood; focus a neighbor and open its context to explore another hop. See [focused context](docs/direct-dependencies.md) for examples and metadata.

Relationships are aggregated without source details by default. `--details` adds evidence and coverage notes; `--all` explicitly requests the complete hierarchy and uses. Full snapshots and detailed evidence preserve the underlying owning types and members.

Mermaid view diagrams encode use counts as arrow widths. A legend shows the minimum, median, and maximum counts among the displayed relationships, with matching sample arrows. Widths use a logarithmic scale from 1.5 to 6 pixels, recalculated for each view. Equal counts have equal widths; when all counts match, every arrow is 3 pixels wide. Text and JSON retain exact counts.

The arrow-width scale and legend are recalculated after exclusions, using only the remaining relationships.

## Interactive HTML prototype

To navigate from the graph into the surrounding project in Zed or VS Code, run:

```sh
cargo run -- /path/to/project --serve
```

Open the local URL printed by the command and leave it running. Choose **Open source in → Zed / VS Code**, then click a use's `file:line` to open the project and source location together. The selected editor's command (`zed` or `code`) must be on your PATH. Launch errors appear above the inspector. Stop the server with Ctrl+C. Analysis happens once at startup; restart the command to reflect source changes.

Open the [prepared explorer example](docs/examples/explorer/index.html), or generate one file and open it in your browser. It works offline, with no server, browser extension, or JavaScript build step:

```sh
cargo run --quiet -- ~/priv/glassdb-rs --format html > /tmp/glassdb.html

# Start with benchmark packages hidden and the storage library expanded.
cargo run --quiet -- ~/priv/glassdb-rs --format html --exclude 'glassdb-bench-*' --expand glassdb_storage > /tmp/glassdb.html
```

- Click a component to expand or collapse it. Its siblings stay visible.
- Hover or keyboard-focus a component to highlight its incoming and outgoing arrows.
- Open **Incoming context** or **Outgoing context** independently to disclose direct neighbors; click the same context node again to group that direction.
- Use **Focus here** in the component panel to explore its contents, then the breadcrumbs to return to a parent.
- Use **×** on a component box to regroup its connections into context. Reveal it again through context, or use **Undo** / **Restore removed**. Context boxes remain available and only expand/collapse. Files generated with CLI exclusions offer **Restore excluded components**.
- Choose **Show element kinds** or **Structs only** to hide boxes while retaining their uses; **All kinds** restores them. Containers stay available, and hidden focused elements move to a visible ancestor.
- Use **Find a component** to locate a module or type directly, including inside collapsed components.
- Click an arrow to inspect counts, use kinds, and source locations. Widths and the min/median/max legend update with the current view.
- Choose **Open source in → Zed / VS Code**, then click a use's `file:line` to open that location in your editor. The editor choice stays with the open page; refreshing starts with Zed. A standalone HTML report uses the editor's installed URL handler and opens the file; use `--serve` to also open the project.
- Drag the diagram to pan; scroll or use the buttons to zoom. **Fit** frames the whole view.
- **Export view JSON** downloads the current selection and its evidence for agents or automation.

`--level`, `--expand`, `--exclude`, `--kinds`, `--focus`, `--context`, `--context-expand`, and `--remove` set the initial view; **Reset view** restores it. HTML always includes the complete snapshot and evidence, so `--details` is unnecessary and `--all` is rejected. Filters hide data in the view; they do not remove it from the file. The file does not watch source changes or save browser state. Re-run the command to refresh the snapshot.

This iteration explores whether direct expansion and filtering make real projects easier to navigate. Large expansions can still become crowded; focusing and zooming provide ways to explore them. See the [design and open questions](docs/design.md#interactive-html-exploration).

## Explore GlassDB

See the [generated first-level diagram](docs/examples/glassdb.md).

For the native semantic profile, including all Cargo features and allowing build scripts and procedural macros, run:

```sh
cargo run --quiet -- ~/priv/glassdb-rs --semantic --allow-build --all-features --serve
```

Inspect **Analysis coverage** for the result's completeness, configuration, and remaining limitations. Native and simulation profiles are separate; the [simulation profile](docs/semantic-analysis.md#glassdb-profiles) selects the workspace libraries and storage cache benchmark explicitly. The examples below retain the default syntax mode.

```sh
# Show workspace packages at the first level.
cargo run -- ~/priv/glassdb-rs

# Hide matching benchmark packages with one pattern.
cargo run -- ~/priv/glassdb-rs --exclude 'glassdb-bench-*'

# Combine an exact name and a wildcard pattern in a diagram.
cargo run -- ~/priv/glassdb-rs --exclude 'glassdb-bench-*' glassdb-proto --format mermaid

# Expand two packages to show their compilation targets.
cargo run -- ~/priv/glassdb-rs --expand glassdb-storage glassdb-trans

# Expand their library targets directly, including the containing packages.
cargo run -- ~/priv/glassdb-rs --expand glassdb_storage glassdb_trans

# Focus on the storage library's modules.
cargo run -- ~/priv/glassdb-rs --level glassdb_storage

# Open two of those modules while retaining their siblings.
cargo run -- ~/priv/glassdb-rs --level glassdb_storage --expand node_store tree_router

# Render that selection as a diagram or inspect the same view as JSON.
cargo run -- ~/priv/glassdb-rs --level glassdb_storage --expand node_store tree_router --format mermaid
cargo run -- ~/priv/glassdb-rs --level glassdb_storage --expand node_store tree_router --format json
```

The default syntax mode includes all Cargo targets and does not evaluate conditional compilation, so its observations can include tests, benchmarks, and alternative configurations. Semantic mode evaluates the selected configuration and includes non-test workspace targets, including benchmarks, while excluding integration tests and `cfg(test)` code. Counts in either mode describe collected observations, not unique runtime calls or a purity score.

## Prototype scope

In syntax mode, Cargo metadata discovers workspace packages, compilation targets, and the import names of workspace path dependencies. The extractor parses real Rust with `syn`, follows ordinary module files and supported [literal module paths](docs/module-paths.md), inventories modules/types/functions/fields/inherent methods, and collects type paths and selected expression uses. Simple imports and re-exports support syntactic name matching within and between workspace packages. Imports and Cargo dependency declarations are not counted as uses themselves.

Syntax mode handles public module glob re-exports such as `pub use generated::*` by exposing known public bindings for matching, including chains and cycles of these re-exports. Uses still point to the original definitions. Ambiguous names stay unresolved, explicit bindings take precedence, and private or restricted declarations are not promoted. Other glob imports and exports that need further name resolution remain incomplete in this mode; see the [GlassDB diagnosis](docs/design.md#missing-dependencies-on-glassdb-proto).

Syntax matches are marked `syntactic_candidate` in detailed evidence; unresolved observations remain in coverage counts and detailed output. This mode does not infer method receivers or field accesses; macros, conditional compilation, trait impls, local shadowing, and dependencies outside the workspace remain incomplete or unsupported.

Semantic mode uses rust-analyzer `0.0.352` for declaration and body traversal, name resolution, receiver inference, and macro expansion. It retains trait implementations, member evidence, referenced external definitions, and classified local or generic bindings. Coverage depends on the recorded toolchain, targets, features, cfgs, and available build output; see [semantic analysis](docs/semantic-analysis.md). Requesting `--all` includes all collected data, without changing its coverage status. Neither mode establishes purity. Automatic encapsulation assessment and snapshot comparison remain design work.

The CLI and JSON format are provisional. We refine the runnable project directly as the design develops.
