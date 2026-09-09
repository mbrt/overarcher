# Backlog run: 2026-09-07

Canonical queue: `/home/mbrt/priv/overarcher/TODO.md`. Integration checkout: `/home/mbrt/priv/overarcher`, branch `main`. Initial baseline: `822d40d88d42c7832cdf75d8c0971e1a0cbe63e8`. Coordinator owns queue edits. The checkout began clean with no item worktrees or stale registrations.

Queue normalization/decision preparation: coordinator branch `backlog/coordination-20260907`, worktree `/tmp/overarcher-coordination-20260907`, same baseline. This branch holds the existing backlog's stable IDs, readiness, and run records. Independent review is required before integration. Normalization does not select implementation architecture or accept features.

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

B01 candidate `d2c38dd` is under reviewer `b06_semantic`; B04a candidate `9a7b0a4` is under reviewer `b03_conformance`; B06 candidate `332ffdd` is under reviewer `b04_performance`. Each item worktree remains required. B09a started independently at `/tmp/overarcher-b09a`, branch `backlog/b09a-module-paths`, base `6ee17d5`, build cache `/tmp/overarcher-build-b09a`.

## Completed evidence batch

Projection conformance integrated `72a0ddb`; B06 integrated `cf8c773`, B04a integrated `a94da47`. Each combined result was checked, had no substantive integration changes to reviewed files, and its clean worktree was removed after checking process use and durable main ancestry. Earlier ownership/path records for those worktrees are historical. Reusable reports, scripts, test fixtures, raw metrics, and screenshots remain in main.

B01 technical review passed `7e7b666`; the concrete catalog/GlassDB acceptance request is pending, and `/tmp/overarcher-b01` and `/tmp/overarcher-b01-artifacts` remain required. B09a implementation transferred to `b04_performance` in its original assigned worktree. Q09 brief `3bbb641` passed independent review; Q03 brief preparation started in `/tmp/overarcher-q03`, branch `backlog/q03-purity-evidence`, base `a94da47`, owner `b03_conformance`.

## Pending navigation and workflow decisions

Q01's reviewed B04a report is the decision artifact: choose focus primary for large components with explicit expansion retained, or expansion primary with layout/camera stability work. Root recommends the focus prototype, with thresholds still to specify before implementation. The question was presented through asynchronous input; no answer yet.

Q09 reviewed brief `3bbb641` (factual review commit `a8563c1`) in `/tmp/overarcher-q09` compares browsing, refactoring targets, and change evaluation. Root asked which should lead after requested exploration work; recommendation browsing. No answer yet; retain that worktree. Q04 and Q07 briefs are being prepared in `/tmp/overarcher-q04` and `/tmp/overarcher-q07`, respective branches `backlog/q04-interface-comparison` and `backlog/q07-identity-comparison`, base `37ab453`.

## Ticket cleanup checkpoint

Removed the completed projection-conformance ticket and its dedicated brief after closure records were committed at `37ab453`. Checked the canonical queue and retained/active item briefs: no other ticket refers to that item. The reusable [conformance guide](../projection-conformance.md), executable test, and fixtures remain; no permanent document linked to the deleted brief. Review/correction/merge/cleanup evidence remains in Git history. Measurement and semantic-research tickets stay because pending decisions and implementation tickets still reference them.

## Current review and decision preparation

B09a candidate `03b0aa4` passed review by `b06_semantic`; live demo `/tmp/overarcher-b09a-demo/demo.html` remains available for acceptance. The subsequently completed edge-routing optimization is described in the permanent performance report; it preserved routes, evidence, layout and camera behavior.

Reviewed Q03 (`fe3d146` by `b06_semantic`), Q04 (`3f29451` by `b03_conformance`), and Q07 (`5113331` by `b03_conformance`) briefs were presented with options/consequences and recommendations through asynchronous input. Each awaits an actual answer; their branch worktrees remain needed. No proposed interface authority, finding threshold, or identity strategy is selected.

B09a final review passed `03b0aa4`; the combined result with main passed the 25-scenario conformance check without feature-file changes. The live demo and exact restart guide in `/tmp/overarcher-b09a/docs/tasks/b09a.md` are ready for acceptance. Preserve `/tmp/overarcher-b09a` and `/tmp/overarcher-b09a-demo` while the user's answer is pending.

## Semantic decision requests

Using the reviewed permanent semantic-extraction report as the artifact, root presented Q05's next-experiment boundary, Q06's execution opt-in and incomplete-project behavior (two independent answers), and Q12's default target scope. Read-only reviewer `b03_conformance` corrected overlapping execution options and library-only omission of binary projects before presentation. The questions now distinguish measured LSP evidence from proposed HIR/default-configuration experiments; project/dependency execution, configuration and production replacement are not conflated. Exact pending options are in canonical TODO. No answer is recorded; implementation remains paused. No separate item worktree is needed for these read-only questions until a decision causes document or implementation changes.

## Final routing review and resumption

Routing candidate `c3180805d4ac530cab12fdd6170311207efdfa05` passed independent review, integrated, and completed cleanup as recorded below. The permanent performance report, raw metrics, comparison script and fixture preserve its reusable evidence.

The remaining feature answers are B01 kind filtering (`7e7b666`, guide/demo under `/tmp/overarcher-b01` and `/tmp/overarcher-b01-artifacts`) and B09a literal module paths (`03b0aa4`, guide/demo under `/tmp/overarcher-b09a` and `/tmp/overarcher-b09a-demo`). Approval of either permits its prepared branch to integrate after checking any newer main changes; then clean up and schedule newly ready work. B02 follows B01's shared projection/UI baseline and the already recorded outgoing-only decision.

Q01/Q03/Q04/Q05/Q06/Q07/Q09/Q12 await actual user choices; Q06 needs both execution and incomplete-result answers. Their exact questions and artifacts are linked from canonical TODO. Record each received answer in docs/design.md on its question/item branch, revise affected requirements, and obtain required review/integration/cleanup before treating its prerequisite as done. Q02/Q08 wait on workflow context. Defaults, elapsed time and technical reviews do not settle these choices.

## Routing completion

Independent review passed `c318080`; routing implementation integrated `630787f` with mechanically unchanged reviewed files, and integration-check route equality passed. Cleanup records integrated `c6e11ba`; clean worktree `/tmp/overarcher-b04c` was removed after checking durable ancestry, processes and artifacts. The permanent [routing report](../research/edge-routing.md), raw timings and regression/comparison tools remain.

## End-of-run cleanup checkpoint

Deleted the completed, unreferenced routing ticket and dedicated brief after closure evidence was committed at `af137f2`. Checked canonical retained tickets and the current B01, B09a, Q03, Q04, Q07 and Q09 briefs in their active worktrees; none referenced the routing ticket. No permanent document linked its deleted brief. Code, tests, benchmark/comparison scripts, durable report/raw evidence remain. Rechecked remaining ticket references: measurement and semantic-research tickets remain referenced, as do the completed selection decisions.

No ready implementation or actionable active work remains without a human answer. All delegated agents have completed their assignments. Preserve B01/B09a acceptance worktrees and demos, plus Q03/Q04/Q07/Q09 decision-brief worktrees; no servers are required. Canonical TODO lists every pending request and dependency. The final coordination worktree is temporary and will be removed after these records are merged; retained item paths remain available for resumption.

## Prototype explanation correction

The user requested visible change/feedback introductions because the two feature demos looked similar. The annotated catalog and GlassDB pages for kind filtering and the explicit-module-path page are now preserved under [committed demos](../../artifacts/demos/). Canonical TODO links each ready-to-open page and its candidate/feedback/regeneration README from the integration checkout. Earlier `/tmp` demo paths above are historical intermediate output; pending review no longer relies on those copies. Feature implementation worktrees remain required for B01/B09a acceptance and later integration. Both features still await acceptance.

The user's concurrent AGENTS update supplies the introduction, durable-artifact and cleanup rules. The user committed that guidance at `7eefd32`; this correction preserves it and documents its application in [prototype demos](../prototype-demos.md).

The prototype explanation correction passed independent review at `98fa9e45`, integrated at `5e81974`, and its cleanup-readiness record integrated at `c8091f1`. Integrated pages/helper/convention match the reviewed files; durable links resolve. The clean, unused `/tmp/overarcher-b15` worktree was removed after preserving its work in main. B01/B09a guide-only review passes are recorded on their retained feature branches; neither feature is accepted yet.

Ticket cleanup removed the completed correction's queue entry and dedicated notes after committing closure evidence. No retained ticket or permanent document referenced them. The reusable annotation helper and demo convention remain; committed artifacts belong to pending kind-filter/module-path reviews and are retained. Reviewed all remaining worktree registrations against the queue: B01/B09a acceptance and Q03/Q04/Q07/Q09 decision worktrees remain required, with no stale registration to prune. This temporary coordination worktree will be removed after merging its factual records.

## Approved module paths completed

The user approved `/tmp/overarcher-b09a-demo/demo.html`, byte-identical to the committed [module-path demonstration](../../artifacts/demos/b09a/index.html). That accepts reviewed implementation `03b0aa4`. Combined candidate `879c6925` passed independent integration review; eight Rust tests, 25 conformance scenarios, 178 route comparisons and formatting passed. Fresh combined-demo payload and all five browser review states matched the approved page, including SVG, source evidence and limitations. The only merge conflict was the B09a TODO guide link; main's queue/durable links were preserved.

The feature integrated at `b625bc2`, was checked in main, and its clean unused item worktree `/tmp/overarcher-b09a` was removed after cleanup-readiness record `882b75b`. B09a is complete; its retained task and README record actual acceptance and regeneration from main. Preserve the ticket while B09b refers to it and the demo while the B01 artifact guide links it. Earlier B09a acceptance-pending and item-worktree references above are historical.

Cleanup rechecked the remaining registrations: B01 acceptance and Q03/Q04/Q07/Q09 decision worktrees remain required. B04a/B06 and selection-decision tickets remain referenced. No stale registration or newly ready implementation was found. B01's feature acceptance and the outstanding design choices remain pending; B09a approval does not settle them. Closure coordination worktree `/tmp/overarcher-b09a-closure` will be removed after merging these factual records.

## Approved kind filtering completed; dependency-boundary question

The user approved `artifacts/demos/b01/index.html`, accepting reviewed kind-filter behavior `7e7b666`. Combined candidate `8388591` passed independent integration review; nine Rust tests, 25 conformance scenarios, 178 route comparisons and formatting passed. Fresh combined catalog payload, SVG, evidence, kind controls, JSON export, reset and exclusions matched the approved page; narrow layout and page-error checks passed. Main's route/module-path changes are preserved.

The feature integrated at `8a7bc4b`, was checked in main, and its clean unused worktree `/tmp/overarcher-b01` was removed after cleanup-readiness record `e9a66ad`. B01 is complete. Its ticket remains referenced by B02; retained guides still reference both accepted demos. Earlier B01 acceptance-pending and item-worktree references are historical.

Read-only B02 preparation found that Q11 settled outgoing direction and expansion but not dependency box boundaries. Q13 compares the current browsing boundaries (`search → storage`) with referenced owners (`search → Store`). The reviewed comparison is integrated as a decision artifact through this coordination branch; no dependency-view implementation or mapping choice is made. Keep `/tmp/overarcher-q13` for the actual answer, and record it in design before starting B02. B02 now waits on Q13.

Cleanup retains Q03/Q04/Q07/Q09/Q13 decision worktrees and referenced completed tickets. No stale registration was found. This temporary closure coordination worktree is removed after its records and reviewed decision artifact integrate.

Independent review of the Q13 artifact, queue gating and kind-filter closure records passed coordination candidate `5e3beb22` with no material findings. The final diff adds only this factual review outcome. Present the Q13 choice through the conversation and await the actual answer before B02 implementation.

## Dependency-boundary decision completed

The user answered Q13: “keep current component boundaries”. Independent review passed `abb54cd`, the answer integrated at `bbc1530` and matched the reviewed design record. After cleanup-readiness record `5c64528`, the clean unused `/tmp/overarcher-q13` worktree was removed. Q13 is complete and remains referenced by B02; its answer preserves Q10/Q11. B02 is now ready to implement the recorded current-boundary direct-outgoing selection. Q03/Q04/Q07/Q09 worktrees remain required; no stale registration was found.

B02 implementation assigned to `b02_worker` in `/tmp/overarcher-b02`, branch `backlog/b02-direct-dependencies`, base `9efe409a8d5c1a24f99cfa8b40e87768da98c42c`. Isolated build cache `/tmp/overarcher-build-b02`; coordinator owns canonical TODO and demo documentation, worker owns implementation/tests/README and its task notes. No feature acceptance is implied by the settled design decisions.

## Direct-dependency review

B02 implementation `369d197` and its complete demo/guide candidate `379df6e` are under independent adversarial review in `/tmp/overarcher-b02`. Ten Rust tests, the 25 existing plus 12 dependency conformance scenarios and additional state checks, 178 routes and formatting passed. Root's refreshed live demo exercised module/type boundaries, source evidence, no extra hop, CLI parity, kinds, export, exclusions, exit/reset and desktop/narrow layouts. B02 feature acceptance remains pending; the coordination demo branch prepares only artifacts/documentation and factual queue records for main.

## Direct-dependency feature ready for acceptance

Independent review passed complete candidate `379df6e` with no unresolved material findings. Reviewer probing covered 370 captures and 2,960 dynamic projections, plus focused CLI/context/member evidence checks. The implementation and all required automated/browser checks are complete. This coordination change publishes the exact reviewed standalone demo, fixture, opening brief and guides with factual review/status records. Source code remains on `backlog/b02-direct-dependencies` in `/tmp/overarcher-b02` until actual human acceptance. The saved HTML is generated from code `369d197` and is unchanged from the reviewed artifact.

Canonical TODO now links the ready-to-open demo and exact regeneration commands in the integration checkout. User decisions Q10/Q11/Q13 are already recorded; the remaining request is acceptance of the implemented controls and behavior. B05 remains blocked on B02. No new unblocked task or stale worktree registration was found. The temporary publication worktree is removed after merging these artifact-only updates; the feature and other pending decision worktrees remain required.

## Dependency navigation feedback

The user requested better placement for **Exit dependencies**, then suggested replacing the separate action with **Focus here → expand Surrounding context**. Q14 now asks whether expanding context reveals both incoming and outgoing neighbors (the existing focus context) or only outgoing dependencies (the earlier B02 choice). The [proposed flow](q14.md) uses the actual demo fixture: focusing search shows Query and context; revealing that context shows consumer/storage or storage alone, with telemetry still absent. This is a diagram of proposed behavior, not a live implementation.

The unpresented placement experiment was checkpointed at `f3820f6` and removed from the final change after the user's steering. Its browser check was not completed; no verification or acceptance is claimed for it. The coordinator owns `/tmp/overarcher-q14`, branch `backlog/q14-dependency-navigation`, base `494cb91`. Only the revised decision brief and factual queue records will be published after review; no production choice is implemented. Keep this question worktree for the answer and `/tmp/overarcher-b02` for feature revision. Other waiting decision worktrees remain required.

Independent review passed proposal candidate `4c44c17` with no material findings. The publication checkout `/tmp/overarcher-q14-publication`, branch `backlog/coordination-q14-brief`, copies only the exact reviewed four-file result and these factual review records. After local integration and copy/link checks, remove that clean unused temporary publication worktree. Q14 remains waiting for the actual direction answer; its worktree and B02's feature worktree remain required.

## Selective directional context chosen

The user accepted Focus here plus expandable context, then refined it to separate incoming/outgoing nodes for selective expansion. Q14 is no longer waiting for a direction answer. The coordinator records the [decision](../design.md#selective-focused-context-2026-09-07) in `/tmp/overarcher-q14`; the review base is integration `4819cac`. B02 waits for decision review/integration/cleanup before revision. Its previous candidate and demo are unaccepted history. The worker is performing read-only implementation assessment in `/tmp/overarcher-b02`; no source writes have occurred. Other waiting decision worktrees remain required.

Q14 answer review passed `b35c530`, integrated at `9c5ffe3`, and matched the reviewed files. Its clean unused worktree `/tmp/overarcher-q14` was removed. This closure change marks Q14 done and resumes B02 with `b02_worker` in `/tmp/overarcher-b02` on the current integration baseline. Root owns the refreshed artifacts/demo guide and tracker; worker owns source/tests and implementation notes. The existing item branch preserves the superseded unaccepted implementation. Keep Q14 notes while B02 references them. Temporary closure worktree is removed after this factual update integrates.

## Revised context feature under review

B02 source/tests/docs `1fc31af` and complete demo/guide candidate `53fedbb` are under independent adversarial review against main baseline `5cf58f0`. Main was merged into the item branch at `a9e700b`; the prior unaccepted mode is replaced. All 10 Rust tests, 25 baseline plus 13 context conformance scenarios and dynamic-state checks, 178 routing comparisons and formatting passed. Root exercised the live demo in Chrome and verified final embedded model/viewer/snapshot equivalence. The item worktree is frozen for review. This coordination branch first updates factual status, then will publish only the reviewed artifact/fixture/guide/notes; code remains on the feature branch pending actual human acceptance.

## Selective context ready for acceptance

Independent review passed full candidate `53fedbb` with no material findings, including 124 captures / 3,966 projection probes and 72 exclusion states. Required Rust, conformance, routing, formatting and live-browser checks passed; final embedded scripts/snapshot match the tested version. This coordination change publishes only the exact reviewed demo/fixture/guide and factual review/status records. Source code stays on `backlog/b02-direct-dependencies` in `/tmp/overarcher-b02` pending actual human acceptance. The earlier Direct dependencies demo is replaced by the requested separate incoming/outgoing context interaction.

The canonical TODO links the durable demo and guide. Q14 is settled and closed; no direction confirmation is needed again. B05 remains blocked on B02 acceptance/integration. Keep the feature worktree and existing waiting decision worktrees; no newly actionable independent item or stale registration was found. After checking the local artifact-only integration, remove the clean unused temporary `/tmp/overarcher-b02-context-publication` worktree.

## Context appearance feedback

The user said the revised interaction “looks good” and requested a distinct style for context boxes so they can be distinguished from regular components. This records positive acceptance of the demonstrated interaction (`53fedbb`) together with a requested visual refinement. The coordinator resumes B02 in its existing item worktree; only presentation and demo/guide records need revision. The new appearance still needs to be shown after targeted checks and independent review. Navigation/projection decisions are settled and will not be reopened.

The context appearance revision `7c2a87d` is under targeted independent review against mechanically equivalent baseline merge `b4a2c2e`. Browser checks at desktop/narrow widths passed distinct context styles across collapse/open/hover/selection, ordinary-box styling, keyboard interaction and shared-neighbor collapse. Source snapshot/projection and interaction semantics are unchanged. The coordinator prepares artifact/design/guide copies in `/tmp/overarcher-b02-style-publication`; source remains on the B02 branch pending appearance feedback.

Appearance review passed `7c2a87d` with no material findings. This publication carries the exact styled demo and supporting decision/guide records, with factual review/status updates; implementation source stays in `/tmp/overarcher-b02`. The canonical queue now requests only appearance confirmation, retaining the user's positive interaction acceptance. After artifact-only integration and byte-equivalence checks, remove the clean unused `/tmp/overarcher-b02-style-publication` checkout. Keep B02 and the other waiting decision worktrees; B05 remains blocked until B02 is accepted/integrated/cleaned up.

## Approved focused context integration

The user answered “approved” to the styled B02 demo, accepting reviewed appearance candidate `7c2a87d` and interaction `53fedbb`. B02 resumes integration under coordinator ownership; the worker has released its worktree. Combining main `8ec82c9` changed only tracker records, preserving source, tests, fixture and exact approved HTML. Record combined checks and source integration before removing `/tmp/overarcher-b02`. The B05 worker is assessing newly unblocked requirements read-only while integration completes.

B02 source integrated at `0b8391e`, exactly matching checked candidate `333b38b`; the integrated live Chrome checks passed. Its item worktree is clean and worker ownership is released. The feature enters cleanup; approval and all required technical evidence are durable in main. B05 assessment identified one remaining interaction choice: package overview selection versus a combined multi-package focus. Prepare its focused decision brief after B02 closure; traversal alone does not settle that UX.

B02 closure: the clean, unused item worktree `/tmp/overarcher-b02` was removed without force after integration checks and preserving cleanup-readiness records in main `1ab1fac`. The branch and approved demo remain durable. B02 is done; B05 can proceed with its requirements assessment. Final closure records use temporary `/tmp/overarcher-b02-closure`, removed after merge.

Ticket cleanup checked TODO and all retained task briefs, including the current Q03/Q04/Q07/Q09 worktrees. Completed B01/B02/B04a/B06/B09a/Q10/Q11/Q13/Q14 remain referenced by other retained tickets; no ticket or demo is eligible for deletion. The four pending decision worktrees remain required; no stale registration was found. B05's next consequential interaction question will be tracked separately before implementation.

## Package-depth interaction decision

B05 requirements assessment found that traversal depth and multiple roots are specified, but their placement in the now-accepted focus/context interaction is not. Q15 owns a focused Markdown/Mermaid comparison in `/tmp/overarcher-q15`, branch `backlog/q15-package-depth-navigation`, base `e1abd45`. Recommend a workspace package-overview selection with outgoing depth, retaining one-component focus; a combined multi-package focus is the alternative. B05 implementation pauses for the human's choice. This comparison changes no project behavior and needs independent review before presentation/publication. Existing waiting decisions remain pending.

Q15 comparison candidate `8daace9` passed independent review by `q14_brief_review` with no material findings. Its diagram/source claims and links were checked. Publish only the reviewed comparison and factual queue/review records through a temporary coordination branch so the question is available from main; retain `/tmp/overarcher-q15` for the actual human answer. This publication does not settle or integrate a package-depth implementation. No actionable independent implementation remains; earlier pending choices are listed in TODO.

## Direct diagram manipulation feedback

The user responded to Q15 by proposing removal of the filter in favor of removing boxes and expanding context, and is unsure of the best visuals. The coordinator resumed the clean Q15 worktree and combined main `9773463` without file changes. The old overview-filter recommendation is superseded, with neither earlier option accepted. The revised comparison recommends folding removed neighbors back into context, keeping source evidence available, and asks which existing filtering controls are in scope. Numeric depth/multiple roots and detailed recovery/navigation behavior are not silently redefined. B05 remains paused; the revised decision brief and factual direction record receive independent review before publication.

The revised direct-manipulation brief `82561a4` passed independent review by `q14_brief_review`, with no material findings. Publish the exact reviewed brief, actual human-direction record and factual queue/review updates through `backlog/coordination-q15-direct-actions`; retain the Q15 worktree while removal and filter scope await clarification. No source behavior changed, and no new implementation is ready before the outstanding choices are settled.

## Direct diagram manipulation authorized (2026-09-09)

The user said “ok, do that”. Q15 now records the recommended flow as the human's answer. B16 owns its bounded implementation and B05 waits for that demonstration before reassessing numeric depth/multiple roots. Decision recording/review/closure proceeds without another design question.

All five pending `/tmp` question directories were absent, but their branches/briefs were preserved. No live workers remained. Verified and pruned stale metadata, then recreated Q03/Q04/Q07/Q09/Q15 from those refs; pending review links work again. Main was clean at `9973b24`. Q15 combined it mechanically unchanged and now owns the decision records and B16 brief for independent review.

Q15 closed: reviewed decision `42e129a` integrated at `66c561c`; main matched the reviewed files plus factual records. Cleanup-readiness is preserved at `acfa151`, and the clean unused question worktree was removed. B16 is ready to implement in its own worktree. All other completed tickets remain referenced; retain their briefs/demos and the restored pending Q03/Q04/Q07/Q09 decision worktrees. No additional ready implementation was found.

B16 started in `/tmp/overarcher-b16` on `backlog/b16-diagram-actions`, base `23569d2`, after Q15 closure. Worker `removal_model` implements projection/CLI/conformance while the coordinator implements viewer controls, Undo, live demo and guides. Mutable build cache is `/tmp/overarcher-build-b16`; serialize builds between owners. Required final review and feature acceptance follow an exercised saved demo.

## Direct diagram demo ready for acceptance

B16 corrected candidate `db5c009` passed independent review with all findings resolved. Verification includes 13 Rust tests, 25 baseline + 13 context + 36 removal/dismissal conformance scenarios, 178 route comparisons, saved-demo desktop/narrow browser checks, CLI/export evidence, keyboard recovery and the ancestor guard. The reviewer independently probed 5,680 removal projections. The demo opens with the requested change/feedback explanation.

Publish only its exact artifact/fixture/README/brief and factual tracker/review records via `/tmp/overarcher-b16-publication`, branch `backlog/coordination-b16-demo`. Source remains in `/tmp/overarcher-b16` on `backlog/b16-diagram-actions` pending actual feature acceptance. Worker/reviewer ownership is released. Remove the clean unused publication checkout after verifying its integration. B05 remains blocked on B16; other pending decisions are unchanged, and no independent ready implementation remains. Completed tickets/demos remain referenced, so none is eligible for deletion. Retain the feature worktree and restored Q03/Q04/Q07/Q09 decision worktrees; no stale registrations were found.

## Component controls and context ownership revision

The user requested component × buttons, context expansion/contraction without dismissal, and clarification of ownership after expansion. B16 resumed in its clean item worktree, combining published main `33afdad` without file changes. Worker `removal_model` removed dismissal model/CLI state and checked the retained removal/disclosure semantics. The coordinator owns component controls, scope labels/highlights, updated browser checks and the refreshed demo. Q16 records the optional separate-context-per-component alternative; the current single-focus model remains the implemented baseline. No feature acceptance is inferred from the earlier technical pass.

The revised controls and owner labels/highlights passed live browser checks at 1600/390 pixels, including shared neighbors, keyboard recovery and source-evidence parity. Worker `4588ba4` passed 12 Rust tests and 25/13/36 projection conformance cases; all 178 routing comparisons and final format/syntax/artifact/link checks passed. The full revision now enters independent adversarial review, with item writes frozen. B16's source and refreshed demo remain on its branch until review and publication; no human acceptance has been inferred.

Independent review passed revised full candidate `3faf5b14ba32ee4704156c2e5d1de014f21eb364` with no material findings. It reran the browser suite and checked 5,200 additional removal/disclosure projections, exact embedded scripts, links and screenshots. B16 now awaits acceptance of the revised component × / context ownership interaction; Q16 remains an optional unanswered extension. Source and demonstrated HTML are frozen, with only factual verdict/status updates following review.

Publish the exact reviewed artifact plus supporting design/tracker/review records through `/tmp/overarcher-b16-publication`, branch `backlog/coordination-b16-component-controls`, based on clean main `33afdad`. After checking byte equivalence and local links in main, remove the temporary publication checkout without force. Keep `/tmp/overarcher-b16` and Q03/Q04/Q07/Q09 for pending feedback; their branches and briefs are preserved. The four decision checkouts are clean. No stale registration or other ready implementation was found. Completed tickets and demos are still referenced by retained tickets, so none is eligible for deletion at this checkpoint.

## Approved component controls and context ownership

The user said “looks great, approved” to the revised B16 demo, accepting reviewed candidate `3faf5b1`. Its artifact in main `3063e1f` matches exactly. Approval also settles Q16 in favor of the explicitly demonstrated one-pair-per-focus model. B16 resumes integration in its clean item worktree; combining published main changed no files. The prior temporary publication checkout is already removed. Record combined checks, source integration and cleanup before marking B16/Q16 done. A read-only B05 reassessment runs independently; the original depth/multiple-roots scope is not silently implemented or canceled.

Combined B16 candidate `7a2361d` passed the 12 Rust tests, 25/13/36 projection conformance cases, 178 routing comparisons and final format/syntax/whitespace checks. Source/tests/fixture/accepted HTML match reviewed `3faf5b1` exactly; only factual acceptance records and the demo's regeneration checkout path changed. The integration checkout remains clean at `3063e1f`. The next merge introduces the approved implementation, followed by integrated browser verification and cleanup.

B16 source integrated at `42b06e3`. Main matches the checked item branch and accepted HTML exactly; the full integrated Chrome harness passed at desktop/narrow widths. B16/Q16 enter cleanup. Completed-ticket audit checked canonical entries and all retained briefs, including Q03/Q04/Q07/Q09: every completed ticket plus B16/Q16 still has incoming ticket references, so no task notes or demos are eligible for deletion. Preserve lasting guides, the accepted demo and the feature branch; remove only the clean unused B16 worktree after ownership/process checks.

B16 closure: `/tmp/overarcher-b16` was clean, contained no ignored/untracked artifacts, had no using processes and no remaining worker/reviewer ownership. Its work was preserved in main through `ea9a8cb`, and the worktree was removed without force. B16/Q16 are done; the feature branch and accepted demo remain. Final status records use temporary `/tmp/overarcher-b16-closure`, removed after merge. All completed tickets remain referenced, so ticket/demo deletion is ineligible. The remaining B05 scope needs reassessment against the approved one-focus interaction before any further implementation.

## Package-depth scope after B16 acceptance

B16/Q16 closure is preserved at `0909839`. The coordinator's read-only reassessment found that the approved one-focus interaction does not implement B05's original numeric depth/multiple-root selection, and existing decisions explicitly leave that scope for reassessment. Neither implementation nor cancellation is inferred. Q17 owns a small comparison in `/tmp/overarcher-q17`, branch `backlog/q17-depth-scope`, base `0909839`; B05 waits for that scope answer. Q01/Q09 remain distinct pending navigation/workflow decisions. The comparison changes no source or accepted artifact and enters independent review before publication.

Q17 comparison `43897e6` passed independent review by `q17_brief_review` with no material findings. Publish its exact brief plus factual review/status records through `/tmp/overarcher-q17-publication`, branch `backlog/coordination-q17-brief`, then verify main and remove the clean unused publication checkout. Retain `/tmp/overarcher-q17` while the scope answer is pending. B05 waits on Q17; no other implementation is ready without the existing design answers. Q03/Q04/Q07/Q09 remain pending with their preserved worktrees/briefs. B16/Q16 are done, and all completed tickets/demos remain referenced. No stale worktree registrations were found.

## Package-depth request replaced by approved navigation

The user answered “yes, use the approved navigation,” choosing Q17's recommendation to retire B05. No further human action, prototype or implementation is needed for that request. The coordinator resumed `/tmp/overarcher-q17` and combined published main `6a5693b` without file changes. Answer records update the canonical backlog, lasting design decision, question brief and demo guide; source/tests/accepted HTML remain unchanged. Review and integrate these records, then remove the question worktree and close Q17. B05's retained entry is explicitly retired, not an assertion that numeric-depth/multi-root selection was implemented. Other previously pending decisions are unchanged.

Q17 answer revision `d92c7d8` passed independent review by `q17_answer_review` with no material findings and integrated unchanged into main at that revision. All links/anchors and whitespace checks passed; source/tests/accepted HTML remain unchanged, so no runtime tests were needed. Q17 enters cleanup with reviewer ownership released. B05 is retired in favor of approved navigation; the user has no further B05 action. Preserve referenced task records and the accepted demo; no other work becomes ready without the existing design answers.

Q17 closed: cleanup-readiness records are preserved at `500044b`; the clean question worktree had no ignored/untracked artifacts or using processes and was removed without force after reviewer ownership release. Final closure records use temporary `/tmp/overarcher-q17-closure`, removed after merge. The scope decision is complete and B05 is retired. Ticket cleanup retains these records because B16/Q15/Q17 reference B05 and B05 references Q17; the other completed tickets also retain incoming references. Preserve the existing Q03/Q04/Q07/Q09 decision worktrees and their briefs. No new implementation is ready; other pending design questions remain recorded in TODO without reopening them here.
