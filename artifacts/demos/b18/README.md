# Open source with its project

Open [index.html](index.html), then **Open the live report**. The landing page explains the change and acceptance steps; its link leads to the actual running `--serve` report. This replaces the earlier direct-file-link demo. Static HTML export remains available, with file-only editor URLs.

The user selected optional local serve mode after reporting that the old demo opened a file without the project. Reviewed candidate: `393155484717972e433b463c0318eb4d94000a6d`, branch `backlog/b18-source-links`. All 20 Rust integration tests, served/static browser suites and independent review passed. Native Zed/VS Code command launches returned success; human acceptance of the actual project/window/cursor result is pending. See the [B18 guide](../../../docs/tasks/b18.md) for verification and review records. Both Zed and VS Code commands must be available on the serving process's PATH.

## Start or restart

From the integration checkout, build the pending implementation and start its demo:

```sh
cargo build --locked --offline --manifest-path /tmp/overarcher-b18/Cargo.toml --target-dir /tmp/overarcher-b18-build
python3 /home/mbrt/priv/overarcher/artifacts/demos/b18/run.py \
  --binary /tmp/overarcher-b18-build/debug/overarcher
```

Keep the command running while testing. Ctrl+C stops it. The script uses the maintained fixture under the integration checkout, starts a real local report, and updates `index.html` with its session URL. Reopen the landing page after a restart. Source links therefore keep referring to durable fixture files, even while implementation lives in a separate worktree.

The server analyzes once at startup. Source locations describe that snapshot; restart after editing the fixture. Automated browser checks use substitute editor executables and verify the actual arguments passed. Human review checks the native project context, window reuse and cursor position.

For the user's GlassDB workspace, run the implementation directly and open its printed URL:

```sh
cargo run --quiet --manifest-path /tmp/overarcher-b18/Cargo.toml -- \
  ~/priv/worktrees/glassdb-rs/rosy-acorn/glassdb-rs --serve
```
