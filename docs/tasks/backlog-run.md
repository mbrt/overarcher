# Backlog resumption

## GlassDB completeness request, 2026-09-18

The user requested a complete GlassDB report after seeing 46,432 unresolved
observations. B19 reproduced the count on current source and prepared the
[coverage audit](../research/glassdb-coverage.md); its preserved branch is
`backlog/b19-glassdb-coverage`, base `35c1e9f`; the worktree
`/tmp/overarcher-b19` has been removed after integration and checks.
B20 tracks the requested implementation. The user selected the pinned
rust-analyzer library backend, all workspace targets excluding tests, and
GlassDB build/proc-macro execution with incomplete results labelled partial.
The [decision record](../design.md#glassdb-semantic-coverage-decision-2026-09-18)
keeps native/simulation contexts distinct and excludes the separate fuzz
workspace. The prerequisite passed review at `18a9dfd`, integrated as `5ba3cad`, and
completed cleanup. The user accepted B20; integration is in progress in `/tmp/overarcher-b20`, branch
`backlog/b20-glassdb-semantic`, base `21ce454`, owned by the coordinator.
The approved patch is committed at `b2512f4`, with main's decisions combined at
`d8e120e`. Independent reviews found nine defects; all are implemented at
`3e6a37d`, `179995a`, `b800adb`, `9e80fbc`, and `4fe7f5f`. All 33 Rust checks
pass, including the final generated-macro ordering regression. Final extraction
from `4fe7f5f` records 94,463 observations across 16 native roots and 96,304 across
11 simulation roots, both with zero unresolved observations and zero coverage
gaps. The source-case audit and runnable demo in `artifacts/demos/b20/` retain
the exact verified report bytes. Independent review passed candidate `face620`
with all nine findings addressed. The user answered **"Accept B20"** to the
prepared reports and review steps, accepting reviewed candidate `face620`. The artifact-only publication passed review
at `3af7a2a`, integrated as `b51601a`, and passed main checks. Its temporary
publication worktree was removed; the feature worktree was retained at `d3a9355`
after publication. The accepted integration candidate is `182590f`.
The review page is available from the durable main checkout. No product changes
are merged into main yet; the feature is being combined with current main
and checked before its authorized merge.
The user selected Q19's reviewed current-backend patch. Q19 used the now-removed worktree
`/tmp/overarcher-q19`, branch `backlog/q19-builtin-derive-coverage`, base `1201b1b`.
Its decision comparison passed independent review at `db55f65`; the user
answered **"Patch the current pinned backend (Recommended)"**. Q19
was integrated as `c0b7339` and its clean, released worktree was removed; B20
implements and validates the selected patch.
The earlier architecture, scope and GlassDB execution choices remain settled.

The four older question worktree directories are absent on this machine.
Their branch tips still match the table below and preserve committed work.
The dry-run prune identified only those missing directories; their stale
registrations were pruned after checking branch preservation and process users.
Their briefs on main remain available. Recreate a question worktree from its preserved branch
when needed, combine current main, and avoid restoring obsolete artifacts.

## Previously completed features

Canonical queue: [TODO.md](../../TODO.md), in `/home/mbrt/priv/overarcher` on `main`. The queue owns statuses and unanswered choices; [design.md](../design.md) holds lasting decisions. Owner for pending coordination: `coordinator`. The user answered “Accept B18” for candidate `3931554`, after the Rust/browser checks and independent review passed. The accepted feature was integrated as `7ebe08c`, with no product changes from the reviewed candidate. All 20 Rust integration tests and served browser checks passed on main. Review server `31697` is stopped, and `/tmp/overarcher-b18` was removed after clean-state and process checks. B18 is done; its branch remains preserved. B18 and Q13 remain linked to each other, so both tickets and the example are retained under the skill's cleanup rule. See the [acceptance record](b18.md) and [lasting behavior](../design.md#project-context-requested-during-source-link-review-2026-09-15).

**B15 — Repeatable view URLs** is complete. The user answered “Accept B15” for reviewed candidate `e481acd`. The accepted implementation was combined with current main without product changes, passed all 20 Rust tests, codec/CLI and full static/served browser checks, and was integrated as `aafe862`. Main's codec/CLI and published-demo smoke checks passed; the clean `/tmp/overarcher-b15` worktree was removed after confirming no remaining process users. Branch `backlog/b15-view-urls` remains preserved. The [accepted demo](../../artifacts/demos/b15/index.html) and [review/cleanup record](b15.md) remain because B18 explicitly mentions this feature's title; Q18 remains because B15 references its decision. Their meaningful references were preserved. The demo needs no server and its regeneration commands use the integration checkout. Other implementation items remain blocked on the listed design questions or prerequisites; no further implementation item is ready.


## Pending decision worktrees

The current reviewed briefs are published under `docs/tasks/` and linked from TODO. The original branches preserve their review history; the listed worktree paths are historical and their directories are now absent. Keep the branches while human answers are pending. On resumption, combine current main and preserve its cleaned documentation and updated baseline context rather than restoring obsolete ticket/demo files from an old branch.

| Question | Worktree / branch | Preserved tip | Reviewed brief |
| --- | --- | --- | --- |
| Q03 | `/tmp/overarcher-q03` · `backlog/q03-purity-evidence` | `4b6e56c` | `fe3d146` |
| Q04 | `/tmp/overarcher-q04` · `backlog/q04-interface-comparison` | `91fdf5c` | `3f29451` |
| Q07 | `/tmp/overarcher-q07` · `backlog/q07-identity-comparison` | `8a7c4c0` | `5113331` |
| Q09 | `/tmp/overarcher-q09` · `backlog/q09-workflow-comparison` | `a8563c1` | `3bbb641` |

Record actual answers in the design document before implementing dependent work. Q01 uses the retained [layout evidence](../research/html-performance.md). Q05/Q06/Q12 are now settled for GlassDB in the [semantic coverage decision](../design.md#glassdb-semantic-coverage-decision-2026-09-18). The older question branches listed above remain unanswered; accepted navigation and this cleanup do not infer their answers.
