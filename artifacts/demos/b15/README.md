# Repeatable view URL review

Open [the actual explorer demo](index.html). Its introduction explains the change and acceptance steps. The fixture is the maintained explorer project; this page embeds the candidate viewer and needs no server.

Reviewed candidate: `e481acda29999ab3deed2073d4fca18387342894`. All 20 Rust tests, codec/CLI checks and browser suites passed, including normal Chrome history limits, sustained gestures and malformed-camera recovery. Independent review passed with no remaining material findings. Human acceptance is pending; reply “Accept B15” or describe the behavior to change. The [implementation brief](../../../docs/tasks/b15.md) records the checks and review dispositions.

## Regenerate

From the implementation worktree `/tmp/overarcher-b15`:

```sh
cargo build --locked --offline --target-dir /tmp/overarcher-b15-build
/tmp/overarcher-b15-build/debug/overarcher \
  /home/mbrt/priv/overarcher/docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --format html > artifacts/demos/b15/index.html
python3 scripts/annotate-demo.py artifacts/demos/b15/index.html artifacts/demos/b15/brief.json
```

To try the same behavior on GlassDB with project-aware source links:

```sh
/tmp/overarcher-b15-build/debug/overarcher \
  /home/mbrt/priv/worktrees/glassdb-rs/rosy-acorn/glassdb-rs --serve
```

Open the printed local URL and keep that command running. Copying/reloading its URL works during that session; restarting the server prints a new base URL. The snapshot must match the saved view. URLs do not save editor choice, search text or the Undo stack. After a reload, Undo starts with your next diagram change.
