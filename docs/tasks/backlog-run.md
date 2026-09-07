# Backlog run: 2026-09-07

Canonical queue: `/home/mbrt/priv/overarcher/TODO.md`. Integration checkout: `/home/mbrt/priv/overarcher`, branch `main`. Initial baseline: `822d40d88d42c7832cdf75d8c0971e1a0cbe63e8`. Coordinator owns queue edits. The checkout began clean with no item worktrees or stale registrations.

Queue normalization/decision preparation: coordinator branch `backlog/coordination-20260907`, worktree `/tmp/overarcher-coordination-20260907`, same baseline. This branch holds the existing backlog's stable IDs, readiness, and run records. Independent review is required before integration. Normalization does not select implementation architecture or accept features.

## B03

Worker `b03_conformance`; `/tmp/overarcher-b03`; `backlog/b03-projection-conformance`; base `822d40d`; build cache `/tmp/overarcher-build-b03`.

Outcome: compare existing Rust and pure JavaScript projections for collapsed/deeply expanded/focused/filtered states, with evidence and coverage, deterministic normalization, and intentional differences documented. Own conformance tests/scripts, reusable check documentation, and `docs/tasks/b03.md`. Do not change production semantics or select a shared-code architecture without reporting the decision. No dependencies.

## B04a

Worker `b04_performance`; `/tmp/overarcher-b04`; `backlog/b04-layout-evaluation`; base `822d40d`; build cache `/tmp/overarcher-build-b04`; artifacts `/tmp/overarcher-b04-artifacts`; reserved port `8764` if needed.

Outcome: reproducible GlassDB payload, projection/render measurements, and readability/layout evidence covering overview, package/library expansion, and dense module expansion. Own `docs/research/html-performance.md`, `docs/tasks/b04a.md`, and a focused measurement script. Keep production behavior unchanged; prepare evidence for Q01 rather than choosing navigation. No dependencies.

## B06

Worker `b06_semantic`; `/tmp/overarcher-b06`; `backlog/b06-semantic-evaluation`; base `822d40d`; build cache `/tmp/overarcher-build-b06` if needed.

Outcome: primary-source research and actual GlassDB examples for receivers, fields, traits, generics, and B07 import cases; identify coverage/maintenance/build/configuration tradeoffs. Own `docs/research/semantic-extraction.md`, `docs/tasks/b06.md`, and isolated evidence scripts. Do not execute project build scripts/procedural macros or choose architecture. Separate measured results from source inspection. No dependencies.

## Pending selection feedback

The user answered Q10: “keep their uses when functions are hidden,” and Q11: “yes, selected + outgoing.” See [selection comparisons](selection-decisions.md) and the design decision. B01 implementation is assigned to the coordinator in `/tmp/overarcher-b01`, branch `backlog/b01-kind-filter`, base `822d40d`; use `/tmp/overarcher-build-b01`. B02 follows to avoid overlapping projection/UI edits. Final feature acceptance is still required.

## Scheduling and cleanup

Free capacity for adversarial review as evaluations finish. B09a can follow in a separate worktree. Ready design questions need comparisons before asking for decisions. Accepted answers belong in the design document on a separate item branch, reviewed before integration.

Keep active/review/demo worktrees. At batch boundaries inspect ownership, processes, dirty/ignored artifacts, preserved revisions, and stale metadata. Remove only completed, preserved worktrees. Closure records and eligible ticket deletion use a temporary coordination worktree. Initial cleanup found nothing to remove.

## Coordination review dispositions

Initial reviewer: `b03_conformance`, candidate `a8c4489`, base `822d40d`.

- Implement P2: B02 now explicitly depends on B01 and is blocked until its shared projection/UI baseline is integrated. The human already settled direction; this dependency schedules overlapping interface work.
- Implement P3: removed extra trailing blank lines in both new task documents; `git diff --check` passes.

Revised candidate submitted for verification.

Final coordination review: `b03_conformance` passed candidate `451432b508dec58b3cf78e68fd6d4d5237cb857b`, with no unresolved material findings. The follow-up diff records only this factual verdict. Integration may proceed under the approved workflow.

## Review batch and coordination closure

The reviewed coordination/decision records integrated by fast-forward at `6ee17d53230b6360cda3c5672765f81b96078e67`; checked complete diff and verified clean main. The original coordination worktree `/tmp/overarcher-coordination-20260907` was clean, had no using processes, and was removed. Its path above is historical. Q10 and Q11 completion now includes reviewed human answers, integration, and cleanup; retain them while B01/B02 reference them. Final status records use branch `backlog/coordination-status-20260907` in `/tmp/overarcher-coordination-status`.

B01 candidate `d2c38dd` is under reviewer `b06_semantic`; B03 candidate `79c0457` awaits reviewer `b04_performance` verification of corrected pair-evidence checks; B04a candidate `9a7b0a4` is under reviewer `b03_conformance`; B06 candidate `332ffdd` is under reviewer `b04_performance`. Each item worktree remains required. B09a started independently at `/tmp/overarcher-b09a`, branch `backlog/b09a-module-paths`, base `6ee17d5`, build cache `/tmp/overarcher-build-b09a`.

## Completed evidence batch

B03 integrated `72a0ddb`, B06 integrated `cf8c773`, B04a integrated `a94da47`. Each combined result was checked, had no substantive integration changes to reviewed files, and its clean worktree was removed after checking process use and durable main ancestry. Earlier ownership/path records for those worktrees are historical. Reusable reports, scripts, test fixtures, raw metrics, and screenshots remain in main.

B01 technical review passed `7e7b666`; the concrete catalog/GlassDB acceptance request is pending, and `/tmp/overarcher-b01` and `/tmp/overarcher-b01-artifacts` remain required. B09a implementation transferred to `b04_performance` in its original assigned worktree. Q09 brief `3bbb641` passed independent review; Q03 brief preparation started in `/tmp/overarcher-q03`, branch `backlog/q03-purity-evidence`, base `a94da47`, owner `b03_conformance`.

## Pending navigation and workflow decisions

Q01's reviewed B04a report is the decision artifact: choose focus primary for large components with explicit expansion retained, or expansion primary with layout/camera stability work. Root recommends the focus prototype, with thresholds still to specify before implementation. The question was presented through asynchronous input; no answer yet.

Q09 reviewed brief `3bbb641` (factual review commit `a8563c1`) in `/tmp/overarcher-q09` compares browsing, refactoring targets, and change evaluation. Root asked which should lead after requested exploration work; recommendation browsing. No answer yet; retain that worktree. Q04 and Q07 briefs are being prepared in `/tmp/overarcher-q04` and `/tmp/overarcher-q07`, respective branches `backlog/q04-interface-comparison` and `backlog/q07-identity-comparison`, base `37ab453`.
