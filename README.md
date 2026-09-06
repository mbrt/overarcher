# Overarcher

Explore Rust project structure at successive levels of detail, for people and automation.

This is an early design exploration with a runnable Rust CLI prototype.

- [Working high-level design](docs/design.md)
- [Domain vocabulary](CONTEXT.md)
- [Editable example Rust project](fixtures/catalog/src/search.rs)

## Play with the project

```sh
# Inspect the complete hierarchy and actual-use observations.
cargo run -- fixtures/catalog

# Show the modules directly inside the example crate.
cargo run -- fixtures/catalog --level catalog:lib:catalog

# Open storage, or any element ID printed by the hierarchy.
cargo run -- fixtures/catalog --level catalog:lib:catalog::storage

# Generate a diagram from the same level.
cargo run -- fixtures/catalog --level catalog:lib:catalog --format mermaid

# Inspect machine-readable facts, evidence, and a level projection.
cargo run -- fixtures/catalog --level catalog:lib:catalog --format json

# Inspect another Cargo project, one Rust source file, or Overarcher itself.
cargo run -- /path/to/project
cargo run -- /path/to/lib.rs
cargo run -- .
```

In the example, `Query` uses `Store`; `Store` uses `Page`. `Page` is publicly accessible, re-exported, and imported into `search`, but that availability does not create a `Query → Page` use.

To introduce a real use, add `pub page: Page,` to `Query` in `fixtures/catalog/src/search.rs` and rerun. The graph now records `Query → Page`, backed by the field declaration. Change `run` to `Page::decode(&self.page)` to explore a direct call as well. Remove those changes to return to the original structure.

The text view shows source locations; JSON also preserves owning types and member-level evidence. A level shows immediate children and uses between them, with uses to the surrounding context retained as `@outside`. Mermaid without `--level` includes containment and actual-use relationships for the whole project.

## Prototype scope

Cargo metadata discovers workspace packages and compilation targets. The prototype parses real Rust with `syn`, follows ordinary module files, inventories modules/types/functions/fields/inherent methods, and collects type paths and selected expression uses. Simple local imports and re-exports support syntactic name matching; they are not counted as uses themselves.

This is not compiler analysis: matches are marked `syntactic_candidate`; unresolved uses remain in the output. Method receivers and field accesses are not inferred, and macros, conditional compilation, trait impls, local shadowing, `#[path]`, and dependency-crate resolution are incomplete or unsupported. Partial results cannot establish purity. There is no automatic encapsulation assessment or snapshot comparison yet; these remain design work.

The CLI and JSON format are provisional. We refine the runnable project directly as the design develops.
