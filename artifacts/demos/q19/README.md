# Q19 decision comparison

Open `index.html` directly; no server or build is required. It presents actual
intermediate GlassDB measurements and the remaining builtin-derived body gap.

Feedback requested: choose a small maintained patch to current rust-analyzer,
an older unmodified release, or explicit partial coverage. This is a maintenance
decision, not acceptance of the unfinished B20 feature.

B20 checkpoint: `b1d833a`, `/tmp/overarcher-b20`, branch
`backlog/b20-glassdb-semantic`. Read `docs/tasks/q19.md` for experiment evidence
and the reviewed decision revision (`db55f65`, passed without material findings). The full GlassDB reports are disposable
intermediate files; the measurements and hashes are committed in
`docs/research/glassdb-semantic-progress.json`.

No report server is required. Keep this comparison while Q19 is pending.

The `probe/` directory preserves the exact patch, fixture, HIR proof, compact
results with hashes, full before/after snapshots, and probe sources. Its README
records the isolated experiment commands and temporary build paths. The
published dependency was not vendored into the product as part of this decision.
