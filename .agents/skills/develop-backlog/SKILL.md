---
name: develop-backlog
description: Coordinate autonomous development from a Markdown backlog, using separate worktrees, parallel implementation agents, adversarial review, and guided human decisions and feature acceptance. Use when asked to advance or resume the project backlog; delegated workers follow their assigned item.
---

# Develop the backlog

Advance the authorized backlog until no actionable work remains or the user's run limit is reached. Keep independent work moving while human decisions are pending. Use the project's TODO as the canonical queue and its linked documents for details.

## Queue and readiness

Keep implementation items and design questions separate. Give each item a stable ID, status, outcome, prerequisite IDs, and a link to details when the TODO entry is insufficient. Preserve existing work and IDs when normalizing older entries. Check the current checkout and active worktrees before claiming work; an unchecked item may already have an owner.

| Status | Meaning and required information |
| --- | --- |
| `ready` | Outcome and acceptance criteria permit useful work; prerequisites are satisfied. |
| `active` | An owner is working; record worktree, branch, base revision, and phase: implementation, adversarial review, integration, or cleanup. |
| `waiting-human` | Name whether a decision, other feedback, or acceptance is needed, the exact question, and the review artifact or demo. Pause the ticket's implementation and merge until the required answer arrives. |
| `blocked` | Name prerequisite IDs or an external condition and what will unblock the item. |
| `done` | Implemented and committed on its item branch, required human decisions recorded, required reviews passed, merged into the designated integration branch and checked, and its item worktree removed; new features also have recorded human acceptance. A design question instead needs a recorded answer and decision link, with any file changes committed, reviewed, merged, and its item worktree removed. |

Use checked TODO boxes only for `done`. Retain completed tickets only while another ticket references them; apply ticket cleanup below. Update status as it changes, rather than creating a second status list in task notes. The coordinator owns the canonical TODO; workers report status changes and edit only their assigned task documents and implementation files.

A research task or runnable experiment can be ready while the eventual implementation awaits a design decision. Split these outcomes so unknowns do not block evidence gathering. Record newly discovered tasks and questions; ready status requires that they fit the authorized scope. Dependencies normally require `done`; using a provisional result requires an explicit recorded agreement from the human.

## Worktree ownership and scheduling

1. Inspect TODO, linked requirements, applicable project instructions, working-tree changes, and existing worktree ownership. Record the canonical TODO location and designated integration checkout/branch in the run's linked notes so resumption from an item worktree is unambiguous. Resume active work where possible. If a recorded owner is absent, inspect its branch and changes before reassigning it.
2. Create a separate Git worktree and branch for every item that changes files, including coordinator-implemented items. Record its path and base revision. Start from the recorded integration baseline containing its completed prerequisites. Leave unrelated uncommitted work in place; if a task needs it, record the dependency and coordinate with its owner.
3. Delegate independent ready items to sub-agents up to available capacity. Each assignment names the item, worktree, outcome, acceptance criteria, dependencies, owned files, and required evidence. Run commands with an explicit worktree directory. Use distinct ports, output paths, and mutable build caches where concurrent jobs could collide. A worktree alone does not isolate these resources.
4. Refill capacity as agents finish. Reserve or free capacity for reviews rather than leaving all completed implementations waiting behind more implementation. Schedule overlapping interface changes with explicit dependencies even when their files are isolated.

Workers implement and perform appropriate checks inside their own worktree. They report the changes, verification, remaining concerns, and candidate revision to the coordinator. They do not integrate another item's branch or start their own backlog scheduler.

Commit work autonomously on the item's separate branch at meaningful checkpoints, before review handoffs, and before ending a run with changes. Stage only changes belonging to that item, including its task notes and review fixes. Commit incomplete work as clearly described work in progress so it is recoverable; a commit does not imply completion. Each review handoff identifies a committed candidate. The coordinator commits its owned tracker and decision updates on the appropriate item branch before closure, preserving other contributors' edits; final closure records follow the bookkeeping procedure below. Local commits require no additional human confirmation.

## Important decisions and tradeoffs

Whenever an agent judges that an important decision or tradeoff is needed, obtain human feedback before committing to a direction. This applies to every kind of ticket, including bugs, refactors, architecture, infrastructure, research, and documentation. Examples include architectural boundaries, public contracts or compatibility, persistent data, and consequential choices involving correctness, performance, cost, or user experience. These examples are not exhaustive. Routine implementation choices within agreed requirements remain autonomous. Reuse prior human decisions within their stated scope; the agent's own recommendation is not human feedback.

Checkpoint existing work on the item branch, set the ticket to `waiting-human (decision)`, and pause its implementation and merge. Have assigned workers stop implementation too. Record the unresolved question separately in the TODO's design-question list and link the ticket and its decision brief. Keep its worktree and evidence available. Block dependent tickets on that question while continuing independent tickets. Preparing read-only evidence or a focused review artifact can support the question while paused; implementing a preferred option must wait.

Use `show-me` to expose the tradeoff with the smallest useful comparison or diagram. Ask a pointed question that names the choice, why it matters, the viable options and their consequences, and the agent's recommendation with its reason. Ask for the decision the ticket needs, rather than a general request for thoughts. Use a focused demo when it materially helps the human choose. Present the question through the conversation's user-input mechanism and keep it pending until an actual answer arrives; elapsed time, a default option, technical review, and another agent's agreement cannot substitute for human feedback.

Record the human's answer and rationale in the design document, link it from the question, and update the affected ticket's requirements before resuming. If the answer does not settle the choice, keep the ticket paused and ask the remaining pointed question. At any stage, including review or integration, reopen the decision when new evidence or changes introduce an important tradeoff outside the earlier answer's scope. A human design decision permits implementation in that direction; it does not replace the later acceptance of a new feature.

## Adversarial review loop

After implementation and its checks, assign a separate sub-agent that did not implement the item to adversarial review. Apply this to every implementation item, including documentation or workflow changes. This is independent technical review; human feature acceptance is a later step.

Give the reviewer the requirements, applicable standards, exact base and candidate revisions, changed files, and worktree path. Have it inspect the complete item diff, including new files. Freeze writes during each review round; the reviewer reports findings without editing. Its brief is to challenge correctness, requirement coverage, regressions, edge cases, and whether the verification supports the claims. Require concrete scenarios and file references rather than speculative objections. Initial review should be independent of the author's preferred verdict.

For every finding, record one disposition in the item's linked notes:

- **Implement:** make the correction and run the relevant checks.
- **Reject:** explain why the finding does not apply, with requirements, code evidence, or a reproducer.

Send both the revised candidate and the dispositions back to the reviewer. Have it verify fixes, challenge unsupported rejections, and inspect consequences of the changes. Repeat until there are no unresolved material findings. A follow-up task can capture an out-of-scope improvement, but does not close a defect in the current acceptance criteria. A finding that exposes an important tradeoff immediately uses the human-decision procedure above; it need not wait for repeated disagreement. Other repeated disagreement that needs human judgment also becomes `waiting-human` with evidence and the specific choice; continue unrelated work. A run limit leaves review incomplete rather than implying a pass.

Record the final reviewed revision and review outcome. Subsequent substantive changes, including conflict resolutions, receive targeted re-review and appropriate checks before completion.

## Guided human acceptance

Every new feature requires human review after implementation, checks, and adversarial review. Set it to `waiting-human` with reason `acceptance`; technical completion alone cannot make it `done`. Other tickets can finish after technical review once any important decisions have human answers, unless the item or user also requests final human acceptance.

Use the available `show-me` skill for each human review or design-feedback request. Prepare the smallest artifact that makes the decision concrete. For features, also provide a focused runnable demo in the actual project, following its prototype conventions. If the skill is unavailable, record that limitation and produce an equivalent focused diagram and demo; the human acceptance requirement still applies.

Keep a review guide linked from the TODO item for as long as the ticket is retained. Include:

- What changed for the user and the specific acceptance decision.
- A ready-to-open artifact or exact worktree-aware demo command, using prepared data where possible.
- A short sequence of actions with expected visible results and relevant before/after examples.
- A concise verification and adversarial-review summary, plus limitations that affect the decision.
- A simple way to respond: accept the item or identify the behavior to change.

Run the demo yourself before presenting it. Label live results and mockups accurately. Keep commands, artifacts, and any required server available while review is pending; record restart instructions for session boundaries. Ask through the conversation's user-input mechanism, and continue independent work. Silence and elapsed time do not count as acceptance.

Record the human's actual answer and which candidate it covers. Requested changes return the item to `active`; implement, check, and run adversarial review on the revision before requesting acceptance again. If later changes, including integration or conflict resolution, change accepted behavior or invalidate the demonstrated acceptance criteria, refresh the artifact/demo and obtain human acceptance again before `done`. Mechanically equivalent integration may retain acceptance when its equivalence and checks are recorded; a new commit hash alone does not require another human review. Human acceptance is separate from permission to publish or deploy.

## Prototypes and demos

- Build prototypes by evolving the runnable project directly.
- Start every prototype or review demo with a visible text block explaining what changed, the relevant before/after behavior, what to try and expect, and the exact feedback needed. Preserve this introduction when regenerating the demo.
- Preserve review demos in committed `artifacts/demos/<item-id>/` directories. Include the ready-to-open entry page, required assets/data, and a short README identifying the candidate, feedback request, and regeneration or restart commands. Use relative asset links. Present links from the durable integration checkout, including while feature acceptance is pending; integrate artifact-only updates through a coordination branch without treating them as feature acceptance. `/tmp` is for disposable build caches and intermediate output, not the only copy of a review artifact.
- Keep demo artifacts while review or acceptance is pending or another retained ticket references them. At ticket cleanup, preserve reusable demos and lasting evidence in project docs/assets, repair links, and delete disposable artifact directories once no longer needed. Commit deletions through the existing cleanup procedure; Git history retains the prior versions.

## Integration and resumption

Successful review means the applicable checks pass, the adversarial reviewer has no unresolved material findings, and all required human decisions and acceptance are recorded. For new features, that includes the human's acceptance of the demonstrated behavior. Successful review authorizes the coordinator to merge the item branch into the designated integration branch autonomously, with no separate merge-approval prompt. Passing technical review alone does not settle an important tradeoff or constitute feature acceptance.

Before merging, prepare and check the combined result against the current destination in the item's worktree. Resolve conflicts there, commit the resolutions, and repeat technical review and human acceptance where required by the changed behavior. The coordinator serializes merges, verifies that the destination and reviewed candidate have not changed, and follows the repository's merge convention. Record the reviewed candidate and resulting integration revision, and verify the merged result. Copying files into a checkout or leaving an approved branch unmerged does not complete integration.

Commit review outcomes as evidence rather than leaving them only in the conversation. Bookkeeping-only follow-up commits may record verdicts, revision IDs, or status without repeating the completed reviews: inspect and record the diff from the reviewed candidate to confirm that it changes only those records. Changes to code, requirements, or workflow rules follow the normal review loop.

Inspect the integration checkout immediately before merging and preserve unrelated edits. If those edits prevent a safe merge, coordinate with their owner and record the integration blocker while other work continues; keep the approved branch and review evidence available. Commit or discard only work owned by this item, rather than including unrelated changes in its merge. This authorization covers local commits and merges; external publication follows the user's existing authorization. After a successful merge and checks, follow the cleanup procedure before closing the item.

Mark an implementation item `done` only after its completion conditions hold. Record resolved design answers in the project's design document and link from the question. Reevaluate dependent items and schedule newly ready work.

Before ending a run, leave TODO statuses accurate and unfinished items' linked notes sufficient to resume: branch/worktree, candidate and base revisions, verification, review dispositions, artifacts, human decisions, and next action. Summarize pending human requests together. End when no ready or actionable active work remains, or the user-set limit is reached; these instructions govern an active run and do not schedule a later one.

## Worktree cleanup

Remove an item's worktree as part of closing the ticket, after its integration checks and required reviews are complete. Preserve its commits in the integration history or another durable ref, and keep the task notes, review record, and useful demo artifacts outside the worktree. Update demo commands to the integrated checkout where appropriate. Once these prerequisites hold, move the item to `active (cleanup)` and release worker/reviewer ownership of its worktree. This phase is eligible for removal after the process checks below; it is not ongoing implementation or pending review. Record the removed path as historical information rather than an active workspace. Mark a newly completed item `done` only after removal succeeds; if cleanup cannot finish, record the specific blocker and next action.

After removal, commit the final status, integration revision, and cleanup record on a separate coordination branch in a temporary coordination worktree; several items' closure records may be batched. Check these administrative records against the actual merge and cleanup outcomes, then merge that branch autonomously and remove its temporary worktree. This bookkeeping does not create a new ticket or restart implementation or feature acceptance, so it has no recursive ticket-closure requirement. Keep the diff limited to factual review/status records; substantive changes require normal review. This also provides a commit path for closure records when the item worktree no longer exists.

At run start/resumption, between work batches, and before ending the run, inspect `git worktree list --porcelain` against the queue and ownership records. Remove leftover worktrees belonging to closed items once their work is preserved. Inspect orphaned entries before deciding whether to recover work or remove them; age alone does not establish that a worktree is disposable. If an already-closed item has a cleanup blocker, track that cleanup explicitly without reopening its accepted feature work.

Before removal, confirm no agent, review, required demo server, or other process still uses the worktree. Preserve any uncommitted changes and needed untracked or ignored artifacts; stop only processes owned by that item after they are no longer needed. Run `git worktree remove <path>` from outside the target worktree. Keep the integration checkout and worktrees still needed for ongoing implementation or pending review. Leave locked or unpreserved worktrees in place with a recorded reason, and do not use forced removal to bypass these checks. Branch deletion is separate from worktree removal; retain refs needed to preserve work.

Inspect stale registrations with `git worktree prune --dry-run` and prune confirmed stale metadata after verifying ownership and preservation. Pruning metadata does not delete a live worktree directory and does not replace `git worktree remove`.

## Ticket cleanup

Tickets are temporary development aids. After closure and at the periodic worktree-cleanup checkpoints, delete completed tickets that no other retained ticket mentions. Remove their TODO entries, dedicated task briefs, and disposable review/demo files owned only by those tickets. Keep unfinished tickets, including ones waiting for human input. A completed ticket remains while any other ticket references it, whether that other ticket is open or completed.

Check the canonical queue and the current briefs of all retained tickets, including newer task notes held by active workers. Count incoming dependencies, links to the ticket or its brief, and explicit prose mentions of its ID or title. Its own entry and notes, stale TODO copies in old worktrees, and Git history are not other tickets. Shared subject matter alone is not a ticket reference. Recheck the remaining tickets after deletion: removing one completed ticket may make another unreferenced. Mutually referencing completed tickets remain while those references exist; do not remove meaningful references just to make a ticket eligible.

Before deletion, preserve lasting decisions, rationale, and reusable documentation or demos in the appropriate project documents or assets. Keep code and tests. Update permanent-document links to point to that enduring material rather than the disposable ticket. Check remaining links and preserve shared artifacts. Ensure final review/acceptance, merge, and cleanup evidence is committed in Git history before removing the current ticket files; use a closure commit before a deletion commit if needed. No permanent ticket archive or tombstone is required.

Commit and merge ticket removals through the coordination-branch bookkeeping procedure. The cleanup checks verify eligibility, preserved knowledge, and valid references; factual cleanup alone does not create a new ticket or require another feature review. A substantive decision about what information to preserve follows the important-decision rule.
