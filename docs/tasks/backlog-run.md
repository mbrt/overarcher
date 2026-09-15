# Backlog resumption

Canonical queue: [TODO.md](../../TODO.md), in `/home/mbrt/priv/overarcher` on `main`. The queue owns statuses and unanswered choices; [design.md](../design.md) holds lasting decisions. Owner for pending coordination: `coordinator`. The user answered “Accept B18” for candidate `3931554`, after the Rust/browser checks and independent review passed. The accepted feature was integrated as `7ebe08c`, with no product changes from the reviewed candidate. All 20 Rust integration tests and served browser checks passed on main. Review server `31697` is stopped, and `/tmp/overarcher-b18` was removed after clean-state and process checks. B18 is done; its branch remains preserved. B18 and Q13 remain linked to each other, so both tickets and the example are retained under the skill's cleanup rule. See the [acceptance record](b18.md) and [lasting behavior](../design.md#project-context-requested-during-source-link-review-2026-09-15).

**B15 — Repeatable view URLs** is now the user-authorized item, in `/tmp/overarcher-b15` on `backlog/b15-view-urls`, based on implementation baseline `cad3455`. Its [brief](b15.md) records the known state/restoration requirements. The user selected latest-view URL updates with existing Undo. The [browser-history decision](q18.md) passed review, was integrated as `83de158` and its worktree was removed. Implementation and checks are complete. Independent review passed `e481acd` after both findings were fixed; human feature acceptance is pending through the [published demo](../../artifacts/demos/b15/index.html). The main checkout contains only demo/tracker publication; product source stays on the item branch. After acceptance, record the actual answer, combine current main in the item worktree and check equivalence, integrate/check, remove the item worktree, then close and clean tickets according to the skill. Other implementation items remain blocked on the listed design questions or prerequisites.

## Pending decision worktrees

The current reviewed briefs are published under `docs/tasks/` and linked from TODO. These clean worktrees preserve the original question branches and their review history; keep them while the human answers are pending. On resumption, combine current main and preserve its cleaned documentation and updated baseline context rather than restoring obsolete ticket/demo files from an old branch.

| Question | Worktree / branch | Preserved tip | Reviewed brief |
| --- | --- | --- | --- |
| Q03 | `/tmp/overarcher-q03` · `backlog/q03-purity-evidence` | `4b6e56c` | `fe3d146` |
| Q04 | `/tmp/overarcher-q04` · `backlog/q04-interface-comparison` | `91fdf5c` | `3f29451` |
| Q07 | `/tmp/overarcher-q07` · `backlog/q07-identity-comparison` | `8a7c4c0` | `5113331` |
| Q09 | `/tmp/overarcher-q09` · `backlog/q09-workflow-comparison` | `a8563c1` | `3bbb641` |

Record each actual answer in the design document before implementing dependent work. Q01 uses the retained [layout evidence](../research/html-performance.md); Q05/Q06/Q12 use the retained [semantic research](../research/semantic-extraction.md). Q06 still needs two answers. No unanswered choice is inferred from accepted navigation or this cleanup.
