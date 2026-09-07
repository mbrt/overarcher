# Review selective incoming and outgoing context

Open [the live project demo](index.html). Its first block explains the changed behavior, what to try, and the requested feedback. The page contains its snapshot, viewer and source evidence; no server or network assets are needed. Input is the [small Rust fixture](fixture/Cargo.toml).

1. Select **search**, then **Focus here**. Expect **Query**, **Incoming context**, and **Outgoing context**, with both contexts initially collapsed.
2. Open **Outgoing context**. **storage** appears; incoming uses remain grouped. Expand storage to see **Store**; **telemetry** stays hidden.
3. Open **Incoming context** too. **consumer** appears, and storage remains one shared component. Close incoming again: consumer disappears and incoming arrows regroup; storage remains exposed through outgoing context. Each context node stays available as its expand/collapse control.

Click arrows to inspect the original observations: Query's field use at `src/search.rs:6`, its method call at `src/search.rs:11`, and Store's incoming signature use at `src/storage.rs:8`. The unused import of `unrelated` adds no relationship. A reciprocal relationship establishes two directions, not two copies of storage or its evidence.

Focus storage and open its outgoing context to explore its own neighborhood, including telemetry. Breadcrumbs return to enclosing scopes. Kind filters retain evidence; exclusions remove matching code and uses, and clearing them restores the view. At narrow widths, use zoom/pan to read the diagram's fitted layout.

Feedback requested: accept the revised focus/context controls, or identify behavior to change. The user chose independently expandable incoming/outgoing context; final acceptance of the implemented revision remains pending. The [feature guide](../../../docs/direct-dependencies.md) explains the state and CLI. The [task notes](../../../docs/tasks/b02.md) record implementation and review evidence.

## Candidate and verification

This is the revised candidate on `backlog/b02-direct-dependencies`, based on integration `5cf58f0`. It supersedes the old separate dependency-mode demo; the former code candidate `379df6e` was never accepted. Code candidate: `1fc31afaf856e1b060ba7337b5f9b8d9fb172e2c`. Ten Rust integration tests, 25 baseline plus 13 context conformance scenarios with additional interaction checks, 178 routing comparisons, formatting and whitespace checks passed. Live Chrome checks passed selective open/collapse, shared identity, source evidence, no extra hop, kinds/exclusions, CLI export parity, focus/breadcrumb/reset and desktop/390-pixel behavior. Final generated snapshot/model/viewer scripts match that browser-tested milestone and the committed source exactly. Independent reviewer `q14_brief_review` passed full source/demo/guide candidate `53fedbbc55ff3c8b851693680fda70c69115f0c6` with no material findings. Additional probes covered 124 captures, 3,966 projections and 72 exclusion states, checking unique rendering, valid endpoints, boundary/refocus behavior and evidence preservation. Final human feature acceptance remains pending.

## Regenerate

Until acceptance and source integration, use `/tmp/overarcher-b02` on `backlog/b02-direct-dependencies`. If needed, recreate that checkout from the retained branch. The fixture has no dependencies or build scripts. Overarcher needs its normal dependency cache for an offline build.

```sh
cd /tmp/overarcher-b02
CARGO_TARGET_DIR=/tmp/overarcher-build-b02 cargo build --locked --offline
/tmp/overarcher-build-b02/debug/overarcher artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --format html > artifacts/demos/b02/index.html
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py \
  artifacts/demos/b02/index.html artifacts/demos/b02/brief.json
```

The opening [brief](brief.json) is preserved when regenerating. After exercising and reviewing the candidate, publish its exact artifact/fixture/guide files through a coordination branch into `/home/mbrt/priv/overarcher`; the saved page can be reviewed there while source acceptance is pending. Keep these artifacts while review/acceptance is pending or retained tickets reference them, following the [demo convention](../../../docs/prototype-demos.md).
