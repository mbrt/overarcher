# Review direct dependencies

Open [the live project demo](index.html). Its opening block explains the change, before/after behavior, steps and requested feedback. This is generated Overarcher HTML with the viewer, source evidence and snapshot embedded; no server or network assets are needed. The input is the [small Rust project](fixture/Cargo.toml).

1. Select `search`, then choose **Direct dependencies**. Only `search` and `storage` remain, initially collapsed. `consumer` is incoming-only, `telemetry` is transitive-only, and `unrelated` is referenced only by an unused import.
2. Click `search → storage`. Expect `Query`'s field use at `src/search.rs:6` and method call at `src/search.rs:11`.
3. Expand `storage`. `Store` appears; `telemetry` stays hidden. Choose **Exit dependencies** to return to the starting view.

For the type-level version, expose `Query` and `Store` in the ordinary view, select `Query`, and choose **Direct dependencies**. Expect `Query → Store`; the dependency action retains the boundaries already displayed.

The user chose the current component boundaries, outgoing-only dependencies, initially collapsed components with later expansion, and retained evidence from hidden kinds. Feedback requested: accept the implemented dependency view and its controls, or identify what should change. Feature acceptance remains pending.

The [feature guide](../../../docs/direct-dependencies.md) explains the selection and CLI behavior. Code candidate: `369d197dc82a4a4c57d0f896c0025cf83b5b8a04` on `backlog/b02-direct-dependencies`; generated from that implementation. Ten Rust integration tests, 25 baseline plus 12 dependency conformance scenarios with additional state checks, 178 route comparisons and formatting passed. The coordinator exercised the live module/type boundary actions, source evidence, no additional hop on expansion, CLI parity, kind filtering, export, exclusions, exit/reset and desktop/390-pixel layouts without page errors. Independent reviewer `demo_intro_review` passed complete candidate `379df6e9054dbabc29248cecc3fff39636ac78ea` without material findings, including additional nested-root and dynamic-state checks. The [task notes](../../../docs/tasks/b02.md) retain the detailed review record. Human feature acceptance remains pending.

## Regenerate

While acceptance is pending, use the feature checkout `backlog/b02-direct-dependencies`; the artifact-only integration does not add the feature to `main`. If needed, recreate its worktree with `git worktree add /tmp/overarcher-b02 backlog/b02-direct-dependencies`. These commands assume the durable integration checkout is `/home/mbrt/priv/overarcher`; adjust that path elsewhere. The fixture has no dependencies or build scripts. Cargo needs its normal dependency cache for offline builds of Overarcher.

```sh
cd /tmp/overarcher-b02
demo_dir=/home/mbrt/priv/overarcher/artifacts/demos/b02
CARGO_TARGET_DIR=/tmp/overarcher-build-b02 cargo run --offline --quiet -- "$demo_dir/fixture" \
  --level dep_demo:lib:dep_demo --format html > "$demo_dir/index.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/index.html" "$demo_dir/brief.json"
```

Review regenerated pages and commit artifact updates through a coordination branch. Preserve these files while review/acceptance is pending or retained tickets need them, following the [demo convention](../../../docs/prototype-demos.md).
