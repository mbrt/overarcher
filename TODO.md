# TODO

Implementation work and open questions. Status and ownership follow
[develop-backlog](.agents/skills/develop-backlog/SKILL.md).

## Implementation

- [ ] **C01 — Publish to crates.io** — `waiting-human (decision: license, name)`. CI installs from Git until the command line is stable.
- [ ] **C02 — Actual-use graph** — `waiting-human (design)`. Report the uses between items, and the changes to the uses that cross a seam, for example a new use of an implementation type of another crate. Needs bodies, so rustdoc JSON is not enough. The prototype at tag `prototype-v0` has a rust-analyzer backend.
- [ ] **C03 — Large reports** — `todo`. A GitHub comment holds at most 65536 characters. A diff shows only the changed items, but a large refactor can still go past the limit. Decide whether the tool should fit a report to a size limit itself.
