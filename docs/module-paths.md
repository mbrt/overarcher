# Explicit Rust module locations

The syntax extractor follows literal `#[path = "..."]` attributes while retaining Rust containment identities. For example, `#[path = "wire/records.rs"] mod schema;` creates `crate::schema::Record` from a `Record` definition in that file. The filename does not become the module's identity. Module declarations retain their declaration location; definitions and actual-use observations retain the file and line where they occur.

```mermaid
flowchart LR
    A["api::Request\nentry.rs:4"] -->|"field uses Record"| B["schema::Record\nwire/records.rs:1"]
    B -->|"field uses Page"| C["schema::child::Page\nwire/child.rs:1"]
```

Previously the explicit `schema` module was skipped, so the first use remained unresolved and its contents were absent. The same CLI/HTML projections now show both relationships and their evidence.

## Lookup rules

| Declaration context | Ordinary `mod child;` | `#[path = "other.rs"] mod child;` |
| --- | --- | --- |
| Crate root `src/lib.rs` | `src/child.rs` or `src/child/mod.rs` | `src/other.rs` |
| Ordinary file `src/outer.rs` | `src/outer/child.rs` or `src/outer/child/mod.rs` | `src/other.rs` |
| `src/outer/mod.rs` | `src/outer/child.rs` or `src/outer/child/mod.rs` | `src/outer/other.rs` |
| Inline `mod inner` within ordinary `src/outer.rs` | Under `src/outer/inner/` | `src/outer/inner/other.rs` |

An explicit path on an inline block replaces that block's lookup directory. For example, `#[path = "custom"] mod inner { mod child; }` in `src/outer.rs` searches under `src/custom/`. If an explicit path loads `src/files/other.rs`, ordinary children of that loaded module are searched for under `src/files/`, independent of its logical name.

These rules follow the [Rust module reference](https://doc.rust-lang.org/reference/items/modules.html#the-path-attribute). The [regression fixture](../tests/module_paths.rs) also compiles with `rustc` before checking extracted identities, locations, and uses, including nested inline overrides and wrong-location decoys. A separate compiler-backed fixture covers an inner `#![path]` in an already loaded module file: it removes the ordinary filename-based child directory without relocating that loaded source to its string value. An inner path on a crate root is invalid; the extractor records this and retains ordinary root lookup.

Normal and raw string literals, relative paths including `..`, absolute paths, repeated inclusion under distinct module names, and nested ordinary children are supported. Source evidence uses the canonical file location; files outside the analyzed root retain their absolute location. Files are read for syntax analysis; this does not build the analyzed project or execute its build scripts or procedural macros.

## Partial results and configuration

Missing, unreadable, non-UTF-8, or unparseable module files leave other source available. A module declaration remains in the inventory when its contents cannot be loaded. Recursive file inclusion is detected using canonical active-file paths; reusing a file under a different module after the first traversal finishes is allowed.

The following cases receive explicit limitations:

- A nonliteral or malformed `#[path]`, including a macro expression.
- Multiple path attributes, or a path selected by `cfg_attr`, including nested `cfg_attr`.
- Both ordinary candidates (`child.rs` and `child/mod.rs`) existing together.
- Missing/unreadable source, parse failures, and recursive inclusion.

The extractor never picks a `cfg_attr` path branch or guesses its default location. For a plain `#[cfg]` paired with a known literal path, it keeps the existing behavior of scanning conditional alternatives and reports that the condition was not evaluated. Thus this feature does not select a Cargo/cfg policy or make the resulting snapshot a coherent compiler configuration. Declarative/attribute macro expansion and block-local module discovery remain outside this extension.

## Try the actual project

Run this setup from the checkout being reviewed. The fixture has no dependencies or build code:

```sh
mkdir -p /tmp/overarcher-b09a-demo/wire
cat > /tmp/overarcher-b09a-demo/entry.rs <<'RS'
#[path = "wire/records.rs"]
pub mod schema;
pub mod api {
    pub struct Request { pub record: crate::schema::Record }
}
#[cfg_attr(any(), path = "alternate.rs")]
pub mod conditional;
RS
cat > /tmp/overarcher-b09a-demo/wire/records.rs <<'RS'
pub struct Record { pub page: child::Page }
pub mod child;
RS
printf 'pub struct Page;\n' > /tmp/overarcher-b09a-demo/wire/child.rs
printf 'pub struct Unchosen;\n' > /tmp/overarcher-b09a-demo/conditional.rs
cargo build --offline --target-dir /tmp/overarcher-build-b09a
/tmp/overarcher-build-b09a/debug/overarcher /tmp/overarcher-b09a-demo/entry.rs \
  --level crate --expand schema api --format html > /tmp/overarcher-b09a-demo/demo.html
# Add the review explanation using the integration checkout's helper.
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py \
  /tmp/overarcher-b09a-demo/demo.html \
  /home/mbrt/priv/overarcher/docs/tasks/demo-briefs/b09a.json
/tmp/overarcher-build-b09a/debug/overarcher /tmp/overarcher-b09a-demo/entry.rs \
  --all --format json > /tmp/overarcher-b09a-demo/snapshot.json
```

Open `/tmp/overarcher-b09a-demo/demo.html` locally. Its opening block explains why the renderer looks familiar: the change is recovered module definitions and relationships. It states the previous missing arrow, the new result, what to try, and the exact feedback requested. Click the `Request → Record` arrow: its evidence points to `entry.rs:4`. Select `Record`: its definition points to `wire/records.rs:1`. Expand the `child` module to find `Page` from `wire/child.rs:1`. Open **Limitations**: the `conditional` module was preserved but its contents were skipped because the extractor does not evaluate its `cfg_attr` path. Even an easily evaluated predicate is left to the future configuration policy.

The HTML is generated by the runnable project and retains the full snapshot; the Mermaid above is only a compact explanation. The focused demo and full Rust regression suite were exercised during implementation. Browser verification covered the actual relationship evidence, included-file location, keyboard expansion, limitation display, and absence of page errors.
