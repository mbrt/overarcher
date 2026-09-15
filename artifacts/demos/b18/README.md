# Open source with its project

Start the command below, open [index.html](index.html), then **Open the live report**. The original review server has been stopped after acceptance. The landing page explains the change and acceptance steps; its link leads to the actual running `--serve` report. This replaces the earlier direct-file-link demo. Static HTML export remains available, with file-only editor URLs.

The user selected optional local serve mode after reporting that the old demo opened a file without the project. Reviewed candidate: `393155484717972e433b463c0318eb4d94000a6d`, branch `backlog/b18-source-links`. All 20 Rust integration tests, served/static browser suites and independent review passed. Native Zed/VS Code command launches returned success; the user accepted the project/window/cursor behavior with “Accept B18” on 2026-09-15. See the [B18 guide](../../../docs/tasks/b18.md) for verification and review records. Both Zed and VS Code commands must be available on the serving process's PATH.

## Start or restart

From the integration checkout, build the accepted implementation and start its example:

```sh
cargo build --locked --offline --target-dir /tmp/overarcher-b18-build
python3 /home/mbrt/priv/overarcher/artifacts/demos/b18/run.py \
  --binary /tmp/overarcher-b18-build/debug/overarcher
```

Keep the command running while testing. Ctrl+C stops it. The script uses the maintained fixture under the integration checkout, starts a real local report, and updates `index.html` with its session URL. Reopen the landing page after a restart. Source links therefore keep referring to durable fixture files, after the implementation worktree is removed.

The server analyzes once at startup. Source locations describe that snapshot; restart after editing the fixture. Automated browser checks use substitute editor executables and verify the actual arguments passed. Human review accepted the native project context, window reuse and cursor position.

For the user's GlassDB workspace, run the implementation directly and open its printed URL:

```sh
cargo run --quiet -- \
  ~/priv/worktrees/glassdb-rs/rosy-acorn/glassdb-rs --serve
```
