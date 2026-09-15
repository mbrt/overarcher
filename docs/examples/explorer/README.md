# Explorer example

Open [the standalone explorer](index.html). It uses the current viewer and a small source fixture to demonstrate approved focus, incoming/outgoing context, component ×, Undo and retained source evidence. No server or network assets are needed.

The page starts focused on `search`, with both contexts open. Hover or tab to a context to highlight its neighbors. Remove `storage` with ×, then reveal it through context or Undo. Contract incoming context: the shared storage component remains visible through outgoing context. Expanding storage shows `Store`; **Focus here** on storage changes the context owner and can reveal `telemetry` through its outgoing context.

Hover or tab to `Query` or `storage` to highlight its incoming and outgoing arrows, including their arrowheads.

Click the Query → storage arrow, choose **Open source in → Zed / VS Code**, and click `src/search.rs:6` to open the concrete field-type use in that editor. Standalone source links open the file and target the checkout where the example was generated; regenerate this page for your own checkout. To open the project alongside the source location, run the served example:

```sh
cargo run -- docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both --serve
```

Open the printed local URL and keep the command running. The accepted source navigation has a focused [runnable example](../../../artifacts/demos/b18/index.html).

The fixture is shared with [browser regression checks](../../../tests/diagram_actions_browser.cjs). Its observed relationships are consumer → search, search → storage, storage → search and storage → telemetry. The unused import creates no use. Query's field/call evidence is at `src/search.rs:6/:11`; the reciprocal signature is at `src/storage.rs:8`.

## Saved view URLs

Changes to filters, context, expansion, removal, focus, selection and camera update the address bar. Refresh or open that URL in another tab to restore the same view. Browser Back leaves diagram steps to **Undo**; the Undo history starts empty on reload. View links require the same snapshot, and served links require the originating server to keep running. The user accepted this behavior on 2026-09-15 (reviewed `e481acd`).

## Regenerate

From the repository root:

```sh
cargo build --locked --offline --target-dir /tmp/overarcher-example-build
/tmp/overarcher-example-build/debug/overarcher docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --format html > docs/examples/explorer/index.html
python3 scripts/annotate-demo.py docs/examples/explorer/index.html docs/examples/explorer/brief.json
```

The fixture has no build scripts or external dependencies. To exercise the example and additional initial-state cases with installed Playwright and Chrome:

```sh
PLAYWRIGHT_MODULE=/path/to/playwright CHROME_PATH=/path/to/chrome \
  node tests/diagram_actions_browser.cjs /tmp/overarcher-example-build/debug/overarcher
```

The saved-view checks cover exact reload/copied-link restoration, normal browser history limits, malformed links, and live reports with isolated editor shims:

```sh
node tests/view_url.cjs /tmp/overarcher-example-build/debug/overarcher
PLAYWRIGHT_MODULE=/path/to/playwright CHROME_PATH=/path/to/chrome \
  node tests/view_urls_browser.cjs /tmp/overarcher-example-build/debug/overarcher
```

The [navigation guide](../../direct-manipulation.md) explains the controls and limits. The user accepted the focus/removal interaction on 2026-09-09 (reviewed `3faf5b1`, integrated `42b06e3`); the [lasting decision](../../design.md#component-removal-and-context-ownership-refinement-2026-09-09) records that scope. The user accepted the added source navigation on 2026-09-15 (reviewed `3931554`); its example has restart instructions above. Historical review demos and acceptance records remain in Git history.
