# Review kind filtering

Open the [catalog demo](index.html) first, then optionally the [same filter on GlassDB](glassdb.html). Each page starts with what changed, what to try, and the feedback requested. These are actual generated Overarcher snapshots with the viewer, source evidence and data embedded; no server or external assets are needed.

This change adds **Show element kinds**, **All kinds**, and **Structs only** controls. The catalog starts with member boxes hidden. Choose **All kinds**, expand `Query`, then choose **Structs only**. Its method and field disappear, but `Query → Store` retains their call and field-type evidence. The separate [module-path demo](../b09a/index.html) changes extraction, which is why its renderer looks familiar.

Feedback requested: accept the kind-filter controls and evidence-preserving behavior, or describe what should change. The user's earlier instruction to keep hidden functions' uses determined the implementation; final feature acceptance remains pending.

Candidate: `backlog/b01-kind-filter`, technically reviewed implementation `7e7b6665f833fe1453071f9e8404b769ac066317`. Subsequent integration preparation and guide edits preserve the demonstrated behavior. The committed pages add explanatory text to those candidate snapshots; they do not imply that the feature is integrated into `main`.

Five Rust regression tests and independent CLI/browser comparisons passed. Browser review covered filtering, restored members, source evidence, export/reset and narrow layouts. The new introductions were checked at desktop and 390-pixel widths. Analysis remains syntax-only and large expansions retain the prototype's layout limits.

## Regenerate

The pages can be opened directly after a fresh clone. To regenerate while acceptance is pending, use the feature checkout; `main` does not yet have this feature. If its worktree is absent, recreate it with `git worktree add /tmp/overarcher-b01 backlog/b01-kind-filter`. These commands assume the durable integration checkout is `/home/mbrt/priv/overarcher`; adjust that path elsewhere. Cargo needs its normal dependency cache for offline builds.

```sh
cd /tmp/overarcher-b01
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b01
CARGO_TARGET_DIR=/tmp/overarcher-build-b01 cargo run --offline --quiet -- fixtures/catalog --format html --level catalog:lib:catalog --expand search storage btree Query Store Page --kinds struct > "$demo_dir/index.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/index.html" "$demo_dir/catalog-brief.json"
```

The optional GlassDB page is self-contained, but regenerating it requires the separately held source checkout at `/home/mbrt/priv/glassdb-rs` (or an adjusted source path):

```sh
cd /tmp/overarcher-b01
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b01
CARGO_TARGET_DIR=/tmp/overarcher-build-b01 cargo run --offline --quiet -- /home/mbrt/priv/glassdb-rs --format html --level glassdb_storage --expand node_store --kinds struct > "$demo_dir/glassdb.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/glassdb.html" "$demo_dir/glassdb-brief.json"
```

Review regenerated pages, commit through a coordination branch, and preserve these artifacts until acceptance and ticket cleanup. Follow the [demo convention](../../../docs/prototype-demos.md).
