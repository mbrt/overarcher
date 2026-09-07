# Review kind filtering

Open the [catalog demo](index.html) first, then optionally the [same filter on GlassDB](glassdb.html). Each page starts with what changed, what to try, and the feedback requested. These are actual generated Overarcher snapshots with the viewer, source evidence and data embedded; no server or external assets are needed.

This change adds **Show element kinds**, **All kinds**, and **Structs only** controls. The catalog starts with member boxes hidden. Choose **All kinds**, expand `Query`, then choose **Structs only**. Its method and field disappear, but `Query → Store` retains their call and field-type evidence. The separate [module-path demo](../b09a/index.html) changes extraction, which is why its renderer looks familiar.

Accepted on 2026-09-07: the user approved `artifacts/demos/b01/index.html`. Its opening feedback prompt records the original request to review the controls and evidence-preserving behavior. The earlier instruction to keep hidden functions' uses determined the implementation.

Candidate: `backlog/b01-kind-filter`, technically reviewed implementation `7e7b6665f833fe1453071f9e8404b769ac066317`. Subsequent integration preparation and guide edits preserve the demonstrated behavior. The committed pages preserve the demonstrated candidate snapshots and their explanatory text. Feature integration/checks are recorded in the [task notes](../../../docs/tasks/b01.md#human-acceptance-and-final-integration).

Five Rust regression tests and independent CLI/browser comparisons passed. Browser review covered filtering, restored members, source evidence, export/reset and narrow layouts. The new introductions were checked at desktop and 390-pixel widths. Analysis remains syntax-only and large expansions retain the prototype's layout limits.

## Regenerate

The pages open directly after a fresh clone. The feature integrated into `main` at `8a7bc4b`. Regenerate from the integration checkout using the commands below; the temporary item worktree has been removed. These commands assume that checkout is `/home/mbrt/priv/overarcher`; adjust that path elsewhere. Cargo needs its normal dependency cache for offline builds.

```sh
cd /home/mbrt/priv/overarcher
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b01
CARGO_TARGET_DIR=/tmp/overarcher-build-b01 cargo run --offline --quiet -- fixtures/catalog --format html --level catalog:lib:catalog --expand search storage btree Query Store Page --kinds struct > "$demo_dir/index.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/index.html" "$demo_dir/catalog-brief.json"
```

The optional GlassDB page is self-contained, but regenerating it requires the separately held source checkout at `/home/mbrt/priv/glassdb-rs` (or an adjusted source path):

```sh
cd /home/mbrt/priv/overarcher
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b01
CARGO_TARGET_DIR=/tmp/overarcher-build-b01 cargo run --offline --quiet -- /home/mbrt/priv/glassdb-rs --format html --level glassdb_storage --expand node_store --kinds struct > "$demo_dir/glassdb.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/glassdb.html" "$demo_dir/glassdb-brief.json"
```

Keep these snapshots while retained tickets reference them. Review regenerated pages and commit artifact updates through a coordination branch; apply ticket cleanup when references no longer need the demos. Follow the [demo convention](../../../docs/prototype-demos.md).
