# Concrete-use source links

Open [index.html](index.html), a generated live report with an introduction and review steps. This candidate adds Zed / VS Code source links to concrete uses. The source files are the maintained fixture under `/home/mbrt/priv/overarcher/docs/examples/explorer/fixture`, so they remain available outside the item worktree.

Reviewed candidate: `70b6360e1341fd4e4792041b99615912ed519b3c`, branch `backlog/b18-source-links`, worktree `/tmp/overarcher-b18`. Rust and desktop/narrow browser checks pass; independent review has no unresolved material findings. See the [task guide](../../../docs/tasks/b18.md) for evidence and dispositions. The user requested changes: Zed reported no available app and VS Code opened a file without project context. The application cache has been repaired, but actual handoff must be retested. [Q13](../../../docs/tasks/q13.md) records the selected local serve mode for project-aware navigation; this earlier prototype is not awaiting acceptance.

The links use each editor's registered URL handler. A browser may ask to open the editor. The report targets the local checkout where it was generated; source line numbers describe that generation. No server, browser extension or global configuration change is required. Browser checks intercept link activation and verify the emitted destination; actual desktop editor handoff and project context must be tested in the revised candidate.

## Regenerate

```sh
cargo build --locked --offline --manifest-path /tmp/overarcher-b18/Cargo.toml --target-dir /tmp/overarcher-b18-build
/tmp/overarcher-b18-build/debug/overarcher /home/mbrt/priv/overarcher/docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both --format html \
  > /home/mbrt/priv/overarcher/artifacts/demos/b18/index.html
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py \
  /home/mbrt/priv/overarcher/artifacts/demos/b18/index.html \
  /home/mbrt/priv/overarcher/artifacts/demos/b18/brief.json
```

The standalone HTML and brief remain in the integration checkout while acceptance is pending. No process must stay running.
