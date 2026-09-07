# Review explicit module paths

Open the [module-path demo](index.html). It starts with the change, expected evidence and feedback request, followed by the actual generated Overarcher view. The page embeds its source evidence, snapshot and viewer; no server or external assets are needed. The small Rust input is preserved in [fixture/entry.rs](fixture/entry.rs).

The extractor follows literal `#[path]` module locations. Previously it skipped `schema`'s contents, leaving `Request`'s use of `Record` unresolved. Now it shows `Request → Record`, with field-use evidence at `entry.rs:4` and `Record`'s definition at `wire/records.rs:1`. The logical identity remains `crate::schema::Record`. Expand `child` to find `Page` from `wire/child.rs:1`.

The renderer itself is unchanged. The separate [kind-filter demo](../b01/index.html) changes the visible controls and boxes. Here, open **Limitations** to see why the conditional module has no guessed contents: its path depends on unevaluated `cfg_attr`.

Accepted on 2026-09-07: the user approved `/tmp/overarcher-b09a-demo/demo.html`, which is byte-identical to this committed page. The opening feedback prompt records the original request to review recovered definitions, relationships and explicit limitations.

Candidate: `backlog/b09a-module-paths`, technically reviewed implementation `03b0aa4076e3ca8eb848059e017bb7101d10e43e`. Subsequent integration preparation and guide edits preserve the demonstrated behavior. The committed page preserves that accepted candidate snapshot and its explanatory text. Feature integration/checks are recorded in the [task notes](../../../docs/tasks/b09a.md#human-acceptance-and-final-integration).

Eight Rust regressions passed. The independent reviewer also checked five compiler-backed lookup/source/re-export fixtures, source-use removal and partial failures. Browser review checked the recovered evidence, definitions, expansion and limitation display; the introduction was checked at desktop and 390-pixel widths. Analysis remains syntax-only. This feature does not choose Cargo/cfg policy or expand macros.

## Regenerate

The page opens directly after a fresh clone. The feature integrated into `main` at `b625bc2`. Regenerate from the integration checkout using the commands below; the temporary item worktree has been removed. These commands assume that checkout is `/home/mbrt/priv/overarcher`; adjust that path elsewhere. Cargo needs its normal dependency cache for offline builds.

```sh
cd /home/mbrt/priv/overarcher
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b09a
CARGO_TARGET_DIR=/tmp/overarcher-build-b09a cargo run --offline --quiet -- "$demo_dir/fixture/entry.rs" --level crate --expand schema api --format html > "$demo_dir/index.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/index.html" "$demo_dir/brief.json"
```

Keep this accepted snapshot while retained tickets reference it. Review regenerated pages and commit artifact updates through a coordination branch; apply ticket cleanup when references no longer need the demo. Follow the [demo convention](../../../docs/prototype-demos.md).
