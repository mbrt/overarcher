# DEV-001: autonomous development workflow

## Outcome and scope

Make backlog development resumable and parallel, with isolated item worktrees, independent adversarial review, and easy human acceptance of every new feature. This item installs the workflow instructions; product implementation remains in its existing tasks. Status lives in [TODO](../../TODO.md).

The user requested TODO-driven work, linked Markdown details, explicit readiness and dependencies, parallel sub-agents, and show-me reviews. They additionally require a separate adversarial reviewer with a fix-or-reject loop, one worktree per item, and guided human review of new features.

## Acceptance criteria

- Project instructions route backlog coordination to the discoverable skill and preserve the runnable-project prototype convention.
- Statuses distinguish technical work, human feedback/acceptance, dependencies, and completion; feature completion requires actual human acceptance.
- Every implementation item uses its own worktree; the coordinator handles tracker updates and serialized integration.
- Work is committed autonomously on item branches. Successful review triggers the merge without another approval prompt; features first require adversarial review and human acceptance. Completion requires a recorded integration revision.
- A separate reviewer challenges each implementation; every finding has an evidenced disposition and is returned for review.
- Human review uses focused artifacts and an exercised demo, while independent work continues.
- Any important decision or tradeoff requires a pointed human question and pauses the ticket, regardless of whether it introduces a feature. Record the answer before resuming; important choices raised during review or integration use the same gate.
- Closing an item removes its worktree after preserving its work and review artifacts; periodic sweeps also clean up leftovers while protecting active work and pending reviews.
- Completed tickets without references from other tickets are deleted, including their TODO entries and dedicated notes. Lasting decisions and reusable artifacts live in project documentation; the development record remains in Git history.

## Implementation and verification

- Historical item worktree: `/tmp/overarcher-develop-backlog`, removed after verified integration; branch: `codex/develop-backlog`; base: `45fb5f2`.
- Canonical queue: `/home/mbrt/priv/overarcher/TODO.md`; integration checkout: `/home/mbrt/priv/overarcher`, branch `main`. Merge this item's branch after required acceptance, preserving the ongoing HTML implementation. The existing working-directory copies are available for inspection and do not count as a Git merge.
- Instructions: [develop-backlog](../../.agents/skills/develop-backlog/SKILL.md).
- Project decision: [development workflow](../design.md#development-workflow).
- Skill validation passes, the five workflow files' local Markdown links resolve, and `git diff --check` passes. The walkthrough below was checked against the rules, including resumption and behavior changes during integration. No product code changes or product tests are part of this item.
- Integration with main at `5b41c5c`: all four `cargo test --offline` regression tests pass; Rust formatting, skill validation, and local workflow link checks pass. TODO conflicts retain the accepted HTML ticket and new follow-ups while preserving approved completed-ticket pruning; the design conflict retains both HTML and workflow sections. The skill and AGENTS.md match approved candidate `1cfcdf0` exactly, and product code, fixtures, tests, Cargo files, and README match main exactly. The conflict resolutions preserve accepted behavior.

## Guided review

This is an instruction workflow, so the focused demo is the following walkthrough. Product feature reviews must include an exercised runnable project demo.

```mermaid
flowchart TD
    Ready[Ready item] --> Work[Implement, check, and commit on its own branch]
    Work --> Review[Separate adversarial reviewer]
    Work -->|Important tradeoff| Decide[Pause ticket: show options and pointed question]
    Review -->|Important tradeoff| Decide
    Decide -->|Human settles choice| Work
    Review -->|Findings| Respond[Implement or reject with evidence]
    Respond --> Review
    Review -->|Material findings resolved| Feature{New feature?}
    Feature -->|Yes| Human[Waiting for human: guided artifact and demo]
    Human -->|Changes requested| Work
    Human -->|Accepted| Integrate[Check combined result and merge automatically]
    Integrate -->|Important tradeoff| Decide
    Feature -->|No additional human review needed| Integrate
    Integrate --> Cleanup[Preserve records and remove item worktree]
    Cleanup --> Record[Commit and merge closure records on coordination branch]
    Record --> Done[Done: unblock dependents]
```

Walk through these four scenarios against the skill:

1. **Two independent features:** each gets a separate worktree and implementation agent. After adversarial review, each waits for human acceptance. Other ready items continue.
2. **A disputed finding:** the implementer fixes it or rejects it with evidence. The reviewer examines that response. Unresolved judgment is shown to the human; the item cannot silently pass.
3. **Human requests a feature change:** the item returns to active in its existing worktree. Checks and adversarial review cover the revision, then a refreshed guided demo requests acceptance. Dependents remain blocked until completion.
4. **An internal refactor exposes a tradeoff:** resolving more uses may take longer to analyze. Pause the ticket, show the available evidence, and ask: "Should this refactor prioritize resolving more uses even if analysis takes longer, or retain the current latency target and report incomplete coverage?" State the recommendation and its reason. Wait for the answer and record it before implementing the choice; unrelated tickets continue. An already-recorded human decision can settle this without asking again. This is a decision gate even though no new feature was requested.

Closure check: commit the candidate and review fixes on the item's branch. After all required reviews pass, verify the combined result and merge automatically, record the integration revision, preserve the review evidence and useful artifacts, and remove the item worktree. Commit and merge the factual closure records using a temporary coordination branch/worktree, then remove that temporary worktree; this bookkeeping does not create another ticket or require another feature review. Periodic sweeps remove leftovers from closed tickets, while pending reviews and unpreserved work stay available with their retention reason recorded.

Ticket cleanup check: if ticket B mentions completed ticket A, keep A. Once B is completed and unreferenced, delete B and recheck A. Delete A once nothing else mentions it. Preserve their lasting decisions in project documentation and their closure evidence in Git history. A ticket awaiting human review never qualifies for this cleanup. This walkthrough itself is temporary and will be deleted with DEV-001 when the ticket is completed and unreferenced.

The user approved this workflow on 2026-09-07 with "workflow approved", accepting candidate `1cfcdf0` and the behavior described above. Integration and cleanup proceed without another approval prompt.

## Review dispositions

- Candidate `7da4ee2` received independent adversarial review. One material finding: integration could change behavior after human acceptance without renewing that acceptance.
- **Implement:** acceptance now becomes stale when later edits change accepted behavior or invalidate the demonstrated criteria. Repeat guided human acceptance for those changes; record equivalence and checks for mechanical integration.
- **Implement (optional review suggestion):** record the canonical TODO path and designated integration checkout/branch to make resumption explicit.
- The reviewer examined revised candidate `71050e4` and these dispositions: no unresolved material findings or introduced contradictions.
- Follow-up requirement: remove worktrees on ticket closure and periodically clean up leftovers. Implementation adds closure conditions, safe preservation/removal, and a sweep at run boundaries and between batches.
- Candidate `255d0b2` received independent review. **Implement:** the protection for active worktrees conflicted with removing a worktree before `done`. Add an explicit `active (cleanup)` phase after integration, review, preservation, and worker release; removal is permitted in that phase after confirming no process still needs the worktree. The reviewer verified candidate `81ba3e6`: resolved, with no remaining material findings.
- Cleanup inventory at the cleanup amendment: the main checkout and this pending-review item worktree were retained. A separate HTML item worktree now also exists and belongs to its own active ticket. Retain this item worktree until acceptance, merge, and closure.
- Follow-up requirement: commit work autonomously on separate branches and merge after successful review. The amendment defines successful review, automatic commits and merges, verification of the combined result, and preservation of unrelated changes.
- Candidate `eecfbb9` received independent review. **Implement:** final closure records needed a commit path after deleting the item worktree. A temporary coordination branch/worktree now carries factual closure records, which are checked against the actual outcome, merged autonomously, and cleaned up without creating another ticket or feature-review cycle. Review-result-only commits likewise record evidence without reopening the implementation. The reviewer verified `4d5bbc3`: resolved, with no remaining material findings. Follow-up commits only record this verdict and the human-review handoff.
- Follow-up requirement: important decisions and tradeoffs require pointed human questions and pausing the ticket across all work types. The amendment adds decision tracking, preservation while paused, resumption after a recorded answer, and a merge condition independent of feature acceptance. The independent reviewer verified candidate `99a4e49`: no material findings. The subsequent commit records this verdict and the human-review handoff only.
- Follow-up requirement: delete completed tickets not mentioned by another ticket. The amendment adds reference checks, cascading cleanup, preservation of enduring knowledge and committed closure evidence, and deletion through the coordination branch. The initial sweep removes four unreferenced completed TODO entries; their lasting information is already in the design document and they have no dedicated task files. Their identities are recorded in the deletion commit, keeping this brief from introducing new references to them. The permanent design document's backlink to this temporary DEV-001 brief is removed. Independent review of `76fb795` found no material issues; the reviewer verified references, knowledge preservation, and protection of pending tickets. The final commit records that verdict and handoff only.
- Final independent integration review of `c6794e0`: no material findings. The reviewer confirmed preservation of main's HTML implementation, accepted ticket and follow-ups, exact approved workflow rules, and mechanical equivalence. Human acceptance of `1cfcdf0` remains valid; this follow-up commit records the verdict only.

## Handoff

Human acceptance is recorded for candidate `1cfcdf0`. The workflow was merged into main at `52d0e28`, preserving the accepted HTML implementation and follow-up tickets. The approved workflow rules remain unchanged, tests and checks pass, and final independent integration review found no material issues. The item worktree `/tmp/overarcher-develop-backlog` was removed after confirming clean tracked/untracked/ignored state, committed work reachable from main, and released implementation/reviewer ownership. The ticket is complete. This closure evidence is committed before deleting the unreferenced ticket and its temporary guide; lasting workflow decisions remain in `docs/design.md` and the skill.
