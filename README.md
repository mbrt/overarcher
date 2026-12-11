# Overarcher

Lists the interfaces of a Rust workspace, and shows how they change between
two revisions. Use it to review the interface changes of a branch or a
commit, locally or in CI.

The tool sorts each item into one interface tier of its crate:

- **User interface:** what the user crate (`--user-crate`) exports, including
  the items that it re-exports from the other crates.
- **Crate interfaces:** what each of the other library crates exports.
- **Internal interfaces:** the items that a crate shares between its modules:
  `pub(crate)`, `pub(super)`, and `pub(in ..)` items, and `pub` items that the
  crate root does not export.

Private items are not in a tier. A package with `publish = false` has no
interface, so the tool skips tools, benchmarks, and examples.

An entry is the path of an item and its declaration, as the source writes it,
without the body. A change to a body or to a doc comment is not an interface
change. The declaration also shows the attributes that change how other code
can use the item: derives, `#[non_exhaustive]`, `#[repr]`, `#[must_use]`, and
`#[deprecated]`.

An item that a `macro_rules!` call generates has the call as its source. Its
entry shows the call, so a change to the macro definition shows no change.

## Install

```sh
cargo install --git https://github.com/mbrt/overarcher --locked
```

The tool reads the rustdoc JSON output, which only a nightly toolchain emits.
Each version of the tool reads one format, from the toolchain that
`--toolchain` names. Its default is the right toolchain. With `rustup`, Cargo
installs it on the first run.

## Use

```sh
# List the interfaces of the working tree.
overarcher --user-crate mycrate

# Show the changes since the merge-base with main.
overarcher --user-crate mycrate --base "$(git merge-base HEAD main)"

# Review one commit: check it out, and compare it to its parent.
overarcher --user-crate mycrate --base HEAD^

# Write the changes as JSON, then render only the exported tiers as Markdown.
overarcher --user-crate mycrate --base main --format json > diff.json
overarcher --from diff.json --format markdown --tier user --tier crate
```

`--base` compares the working tree to a revision. The tool extracts the
revision and the rustdoc output to `target/overarcher` of the workspace.
`--all-features` documents the crates with all their features.

A diff shows each tier of each crate that changed as a unified diff of its
whole interface: `+` for an added entry, `-` for a removed one, both for a
changed one, and a space for the others. A path that is in both revisions with
another declaration is changed. A moved or renamed item is removed at one path
and added at the other. `--context N` keeps only N unchanged entries around
each change, and a `...` line replaces the others. JSON output always has all
the entries. The Markdown report has one `diff` block for each tier and crate.
