# TODO

Implementation work and open questions. Status and ownership follow
[develop-backlog](.agents/skills/develop-backlog/SKILL.md).

## Implementation

- [ ] **C01 — Publish to crates.io** — `waiting-human (decision: license, name)`. CI installs from Git until the command line is stable.
- [ ] **C02 — Actual-use graph** — `waiting-human (design)`. Report the uses between items, and the changes to the uses that cross a seam, for example a new use of an implementation type of another crate. Needs bodies, so rustdoc JSON is not enough. The prototype at tag `prototype-v0` has a rust-analyzer backend.
- [ ] **C03 — Large reports** — `todo`. A diff shows the whole interface of each changed group, so a report is often larger than a GitHub comment, which holds at most 65536 characters. On GlassDB, the user interface alone is about 60 KB. `--context N` shortens a report, but the caller must choose N. Decide whether the tool should fit a report to a size limit itself.
