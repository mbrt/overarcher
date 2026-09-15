# Concrete-use source links

Open [index.html](index.html), a generated live report with an introduction and review steps. This candidate adds Zed / VS Code source links to concrete uses. The source files are the maintained fixture under `/home/mbrt/priv/overarcher/docs/examples/explorer/fixture`, so they remain available outside the item worktree.

Candidate branch: `backlog/b18-source-links`, worktree `/tmp/overarcher-b18`; exact reviewed revision and check results are recorded in the [task guide](../../../docs/tasks/b18.md). User acceptance is pending. Reply with acceptance or the editor/action/location to change after trying the links.

The links use each editor's registered URL handler. A browser may ask to open the editor. The report targets the local checkout where it was generated; source line numbers describe that generation. No server, browser extension or global configuration change is required. Browser checks intercept link activation and verify the emitted destination; actual desktop editor handoff is part of the review steps.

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
