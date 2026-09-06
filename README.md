# Overarcher

Explore Rust project structure at successive levels of detail, for people and automation.

This is an early design exploration with a runnable Rust CLI prototype.

- [Working high-level design](docs/design.md)
- [TODO](TODO.md)
- [Domain vocabulary](CONTEXT.md)
- [Editable example Rust project](fixtures/catalog/src/search.rs)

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

Text, JSON, and Mermaid default to the same first-level view. `--expand` opens one or more elements in place; siblings remain collapsed. Selecting a deeper element also opens its ancestors. `--level` focuses on one element's immediate children, retaining uses to the surrounding context. Selectors accept exact IDs, package names, or unambiguous names and module paths; ambiguous names produce an error with candidate IDs.

Relationships are aggregated without source details by default. `--details` adds evidence and coverage notes; `--all` explicitly requests the complete hierarchy and uses. Full snapshots and detailed evidence preserve the underlying owning types and members.

Mermaid view diagrams encode use counts as arrow widths. A legend shows the minimum, median, and maximum counts among the displayed relationships, with matching sample arrows. Widths use a logarithmic scale from 1.5 to 6 pixels, recalculated for each view. Equal counts have equal widths; when all counts match, every arrow is 3 pixels wide. Text and JSON retain exact counts.

## Explore GlassDB

See the [generated first-level diagram](docs/examples/glassdb.md).

```sh
# The first level has 11 workspace packages.
cargo run -- ~/priv/glassdb-rs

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

The prototype includes all Cargo targets and does not evaluate conditional compilation, so observations can include tests, benchmarks, and alternative configurations. Counts describe collected observations, not unique runtime calls or a purity score.

## Prototype scope

Cargo metadata discovers workspace packages, compilation targets, and the import names of workspace path dependencies. The prototype parses real Rust with `syn`, follows ordinary module files, inventories modules/types/functions/fields/inherent methods, and collects type paths and selected expression uses. Simple imports and re-exports support syntactic name matching within and between workspace packages. Imports and Cargo dependency declarations are not counted as uses themselves.

This is not compiler analysis: matches are marked `syntactic_candidate` in detailed evidence; unresolved observations remain in coverage counts and detailed output. Method receivers and field accesses are not inferred, and macros, conditional compilation, trait impls, local shadowing, `#[path]`, and dependencies outside the workspace are incomplete or unsupported. Partial results cannot establish purity. There is no automatic encapsulation assessment or snapshot comparison yet; these remain design work.

The CLI and JSON format are provisional. We refine the runnable project directly as the design develops.
