# Backlog resumption

Canonical queue: [TODO.md](../../TODO.md), in `/home/mbrt/priv/overarcher` on `main`. The queue owns statuses and unanswered choices; [design.md](../design.md) holds lasting decisions. Owner for pending coordination: `coordinator`. Component arrow highlighting is committed, independently reviewed, accepted through the user's commit instruction, and integrated; its item worktree has been removed. See the [lasting behavior and decision](../design.md#component-arrow-highlighting-2026-09-15). No feature currently awaits acceptance.

Current authorized item: **B18 — Open source for a concrete use**, in `/tmp/overarcher-b18` on `backlog/b18-source-links`, based on `44bb961`. The coordinator owns the viewer, docs and integration; a delegated worker owns source-root metadata and its Rust checks. See the [task and review guide](b18.md). The agreed destination and editors are recorded in the [design document](../design.md#source-navigation-destination-2026-09-15). Implement, check and independently review before requesting acceptance of a runnable demo.

**B15 — Repeatable view URLs** remains ready but is outside this B18 implementation request. Other implementation items remain blocked on the listed design questions or prerequisites.

## Pending decision worktrees

The current reviewed briefs are published under `docs/tasks/` and linked from TODO. These clean worktrees preserve the original question branches and their review history; keep them while the human answers are pending. On resumption, combine current main and preserve its cleaned documentation and updated baseline context rather than restoring obsolete ticket/demo files from an old branch.

| Question | Worktree / branch | Preserved tip | Reviewed brief |
| --- | --- | --- | --- |
| Q03 | `/tmp/overarcher-q03` · `backlog/q03-purity-evidence` | `4b6e56c` | `fe3d146` |
| Q04 | `/tmp/overarcher-q04` · `backlog/q04-interface-comparison` | `91fdf5c` | `3f29451` |
| Q07 | `/tmp/overarcher-q07` · `backlog/q07-identity-comparison` | `8a7c4c0` | `5113331` |
| Q09 | `/tmp/overarcher-q09` · `backlog/q09-workflow-comparison` | `a8563c1` | `3bbb641` |

Record each actual answer in the design document before implementing dependent work. Q01 uses the retained [layout evidence](../research/html-performance.md); Q05/Q06/Q12 use the retained [semantic research](../research/semantic-extraction.md). Q06 still needs two answers. No unanswered choice is inferred from accepted navigation or this cleanup.
