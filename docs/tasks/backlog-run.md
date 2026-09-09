# Backlog resumption

Canonical queue: [TODO.md](../../TODO.md), in `/home/mbrt/priv/overarcher` on `main`. The queue owns statuses and unanswered choices; [design.md](../design.md) holds lasting decisions. Owner for pending coordination: `coordinator`. No feature currently awaits acceptance.

## Pending decision worktrees

The current reviewed briefs are published under `docs/tasks/` and linked from TODO. These clean worktrees preserve the original question branches and their review history; keep them while the human answers are pending. On resumption, combine current main and preserve its cleaned documentation and updated baseline context rather than restoring obsolete ticket/demo files from an old branch.

| Question | Worktree / branch | Preserved tip | Reviewed brief |
| --- | --- | --- | --- |
| Q03 | `/tmp/overarcher-q03` · `backlog/q03-purity-evidence` | `4b6e56c` | `fe3d146` |
| Q04 | `/tmp/overarcher-q04` · `backlog/q04-interface-comparison` | `91fdf5c` | `3f29451` |
| Q07 | `/tmp/overarcher-q07` · `backlog/q07-identity-comparison` | `8a7c4c0` | `5113331` |
| Q09 | `/tmp/overarcher-q09` · `backlog/q09-workflow-comparison` | `a8563c1` | `3bbb641` |

Record each actual answer in the design document before implementing dependent work. Q01 uses the retained [layout evidence](../research/html-performance.md); Q05/Q06/Q12 use the retained [semantic research](../research/semantic-extraction.md). Q06 still needs two answers. No unanswered choice is inferred from accepted navigation or this cleanup.

## Current cleanup

The user requested removal of finished tasks and no-longer-useful demo/research artifacts. Coordination worktree `/tmp/overarcher-cleanup`, branch `backlog/cleanup-finished-artifacts`, base `b5a2368`. Completed-task chronology is preserved in Git; useful references now point directly to lasting decisions, guides, tests and research. The one current [explorer example](../examples/explorer/index.html) retains its fixture and browser checks. Superseded demos and the completed routing investigation are removed; layout/semantic evidence for pending choices remains. The four pending briefs are published here without changing their unanswered choices. Phase: `active (cleanup)`; implementation and independent review have finished, and reviewer ownership is released.

Cleanup checks passed: 101 local documentation links/anchors, all nine unfinished implementation items and ten unanswered questions retained, four module-path compiler-backed regressions, 178 routing comparisons, JavaScript syntax and whitespace. The relocated explorer passed the full Chrome browser harness at 1600/390 pixels, including source-evidence export and initial-state cases. Its snapshot, initial selection and embedded viewer/model scripts exactly match the accepted example; only the displayed fixture path and non-pending introduction changed. Desktop/narrow screenshots were inspected. All retained research JSON/screenshots/probes/fixtures are unchanged. The pinned historical benchmark script matches the SHA-256 recorded in its metrics. No production source changed.

Independent adversarial review by `cleanup_review` passed candidate `0c9c588ba98c4fef7be916932fcf9e6d4d7cd4e5` against `b5a2368d0ce6916b81b549e3b10dc61093ebbd96` with no material findings. The reviewer inspected all 64 changed files, including generated artifacts, and independently verified unfinished choices, links, preserved fixture/scripts/data, exact example regeneration, historical benchmark provenance and 178 routing comparisons. The reviewer assessed the reported Chrome/module-path checks but did not independently rerun those or the historical benchmark.

The exact reviewed candidate was fast-forwarded into clean `main` at `0c9c588` on 2026-09-09. Integration checks confirmed a clean checkout, exact reviewed example/harness/queue, and unchanged production source. This follow-up changes only factual review/integration/cleanup records. Next: inspect worktree/process ownership and ignored/untracked files, remove the temporary cleanup checkout without force, and remove obsolete B16 review scratch files and completed browser-check screenshots. Keep all four pending decision worktrees and the reusable build cache. After removal, delete this temporary cleanup section through a closure coordination checkout; Git preserves the completed review and integration record.
