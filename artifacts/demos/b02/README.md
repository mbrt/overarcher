# Focused-context demonstration

Open [the live project demo](index.html). Its first block explains the requested visual refinement, what to try, and the feedback needed. Context boxes now have pale blue fills, dashed outlines and rounder corners; real code components retain solid green styling. Hover and selection preserve the distinction. The page contains its snapshot, viewer and source evidence; no server or network assets are needed. Input is the [small Rust fixture](fixture/Cargo.toml).

1. Select **search**, then **Focus here**. Expect **Query**, **Incoming context**, and **Outgoing context**, with both contexts initially collapsed.
2. Open **Outgoing context**. **storage** appears; incoming uses remain grouped. Expand storage to see **Store**; **telemetry** stays hidden.
3. Open **Incoming context** too. **consumer** appears, and storage remains one shared component. Close incoming again: consumer disappears and incoming arrows regroup; storage remains exposed through outgoing context. Each context node stays available as its expand/collapse control.

Click arrows to inspect the original observations: Query's field use at `src/search.rs:6`, its method call at `src/search.rs:11`, and Store's incoming signature use at `src/storage.rs:8`. The unused import of `unrelated` adds no relationship. A reciprocal relationship establishes two directions, not two copies of storage or its evidence.

Focus storage and open its outgoing context to explore its own neighborhood, including telemetry. Breadcrumbs return to enclosing scopes. Kind filters retain evidence; exclusions remove matching code and uses, and clearing them restores the view. At narrow widths, use zoom/pan to read the diagram's fitted layout.

The user said the reviewed interaction “looks good” and requested visually distinct context boxes. The user then answered “approved” on 2026-09-07, accepting the refreshed appearance and the complete demonstrated feature. The opening block remains the exact brief shown for that review. The [feature guide](../../../docs/direct-dependencies.md) explains the state and CLI. The [task notes](../../../docs/tasks/b02.md) record implementation and review evidence.

## Candidate and verification

This is the revised candidate on `backlog/b02-direct-dependencies`, based on integration `5cf58f0`. It supersedes the old separate dependency-mode demo; the former code candidate `379df6e` was never accepted. Code candidate: `1fc31afaf856e1b060ba7337b5f9b8d9fb172e2c`. Ten Rust integration tests, 25 baseline plus 13 context conformance scenarios with additional interaction checks, 178 routing comparisons, formatting and whitespace checks passed. Live Chrome checks passed selective open/collapse, shared identity, source evidence, no extra hop, kinds/exclusions, CLI export parity, focus/breadcrumb/reset and desktop/390-pixel behavior. Final generated snapshot/model/viewer scripts match that browser-tested milestone and the committed source exactly. Independent reviewer `q14_brief_review` passed full source/demo/guide candidate `53fedbbc55ff3c8b851693680fda70c69115f0c6` with no material findings. Additional probes covered 124 captures, 3,966 projections and 72 exclusion states, checking unique rendering, valid endpoints, boundary/refocus behavior and evidence preservation. The user subsequently gave positive interaction acceptance with the requested styling change. The current appearance revision is based on merge `b4a2c2e`, which adds only tracker records to that reviewed source. Targeted Chrome checks passed distinct context styling in collapsed/open/hovered/selected/focused-own states, unchanged solid styling for real and expanded components, keyboard toggles, shared-neighbor collapse and desktop/390-pixel layout. The generated snapshot and projection model exactly match the interaction demo. Independent reviewer `q14_brief_review` passed appearance candidate `7c2a87d1e29eed014c049d89ae1390667a66e163` against `b4a2c2e` with no material findings. It verified styling scope/state consistency, unchanged behavior/data, artifact/source equivalence and the desktop/narrow screenshots. The user approved this exact appearance candidate and demo on 2026-09-07.

## Regenerate

Source integrated into main at `0b8391e`; the checked item worktree was removed. Regenerate from the main project checkout. The retained feature branch is `backlog/b02-direct-dependencies`. The fixture has no dependencies or build scripts. Overarcher needs its normal dependency cache for an offline build.

```sh
cd /home/mbrt/priv/overarcher
CARGO_TARGET_DIR=/tmp/overarcher-build-b02 cargo build --locked --offline
/tmp/overarcher-build-b02/debug/overarcher artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --format html > artifacts/demos/b02/index.html
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py \
  artifacts/demos/b02/index.html artifacts/demos/b02/brief.json
```

The opening [brief](brief.json) is preserved when regenerating. The committed page is the exact approved artifact (SHA-256 `53d716dcfcf5ff2401dbd8ed46e402baa1048819cb34f36122ce2733c4a735a6`). Keep these artifacts while review/acceptance is pending or retained tickets reference them, following the [demo convention](../../../docs/prototype-demos.md).
