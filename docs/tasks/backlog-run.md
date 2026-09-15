# Backlog resumption

Canonical queue: [TODO.md](../../TODO.md), in `/home/mbrt/priv/overarcher` on `main`. The queue owns statuses and unanswered choices; [design.md](../design.md) holds lasting decisions. Owner for pending coordination: `coordinator`. B18's first demo received requested changes: Zed failed application discovery, and VS Code opened a file without its project. The feature remains unmerged in `/tmp/overarcher-b18` on `backlog/b18-source-links` (base `44bb961`; earlier reviewed candidate `70b6360`).

The missing Zed desktop application cache has been repaired and handler discovery rechecked; direct `gio open` dispatch now succeeds; browser/cursor behavior needs retesting. **Q13 — Project-aware source navigation** has the user's choice: optional local serve mode, with a running command and no installation. Its comparison passed independent review at `b570309`; the decision records were integrated as `d5c31d7` and the Q13 worktree removed after checks. B18 has implemented the selected behavior and is waiting for human acceptance. Independent review passed final candidate `3931554` with no unresolved findings. Twenty Rust integration tests, served/static browser suites, and native editor command handoff passed; cursor/project context and repeated-click reuse still need human acceptance. Read the [comparison](q13.md) and [B18 feedback record](b18.md). Q13's removed worktree was `/tmp/overarcher-q13`, branch `backlog/q13-project-navigation`, base `0ad2770`. The local-serve replacement is implemented on the item branch; bidirectional editor integration is not specified. The [revised demo entry page](../../artifacts/demos/b18/index.html) links to the real local report. Coordinator exec session `31697` keeps its server running for review; see the demo README for restart instructions.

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
