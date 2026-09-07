# Development

- For design and development work, read [TODO.md](TODO.md) and keep it current as work progresses. Track implementation work and unresolved design questions separately.
- Add newly identified tasks and questions. Mark implementation tasks complete after checks, independent adversarial review, integration, and removal of their item worktree; new features also require recorded human acceptance. Periodically clean up leftover worktrees using the skill's cleanup procedure. When resolving a question, record the answer in [docs/design.md](docs/design.md) and link to it from the TODO entry.
- When advancing or resuming the backlog, use [develop-backlog](.agents/skills/develop-backlog/SKILL.md) for statuses, parallel sub-agents, separate worktrees per item, review loops, and guided human acceptance with `show-me`. Apply its worktree and review requirements to individual implementation tasks too. Delegated workers stay within their assigned item and report tracker updates to the coordinator.
- Build prototypes by evolving the runnable project directly.
