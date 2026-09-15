# Shape a diagram through context

Choose **Focus here** on a component to show its contents and separate Incoming context / Outgoing context. Open either context to reveal directly connected neighboring boxes. Code boxes remain solid green and have **×** to remove them from the view. Dashed blue context boxes only expand and contract; they cannot be removed.

Hover or keyboard-focus a component box to highlight every displayed arrow entering or leaving it, including arrowheads and self-loops. The same highlight remains over its × control. Hover takes precedence over earlier keyboard focus; moving away restores that focus or the selected context's highlight. A component highlight follows the arrows attached to its displayed box; expanded children have their own arrows.

## One context pair for the focused scope

Each context box names its owner, such as **Context for search**, and reports how many neighboring components it reveals. Hover or keyboard focus highlights those components and the direction's crossing arrows. When both directions expose the same neighbor, it appears once. Contracting one direction regroups its arrows into context while the other direction can keep the shared neighbor visible.

Revealing `storage` while focused on `search` keeps both contexts owned by `search`. Opening storage's code contents reveals `Store`, without adding another dependency hop or another context pair. **Focus here** on storage replaces the pair with storage's own context; its outgoing context can then reveal `telemetry`. Undo returns to the previous focus.

## Open the source of a use

Click a dependency arrow to inspect its concrete uses. Choose **Open source in → Zed / VS Code** above the inspector, then click a use's `file:line` link. Keyboard users can tab to a link and press Enter. The editor opens the current local file at the recorded line, column 1. This is the location where the use occurs. Unresolved observations offer the same source links.

The selected editor remains in effect through focus changes, filters, Undo and Reset; a page reload starts with Zed. Editor selection and source-link activation do not change the diagram or add Undo entries. Links use the editor's registered URL handler; the browser may ask to open the application. Install the selected editor and its URL handler on the viewing machine. Source files must still be available at the generated absolute paths, and line numbers describe the source when the report was generated. Regenerate after moving the checkout or changing the source.

The HTML records the same analysis root used for source evidence. This resolves relative paths correctly even when the CLI starts from a workspace member, a manifest or a standalone Rust file. Absolute external source paths remain absolute. The existing JSON snapshot and evidence keep their original relative/absolute path spelling.

## Remove components and recover

Click **×** directly on a real box. The box and its displayed descendants disappear, while their observations regroup into a remaining containing box or context. Removing an external neighbor folds its crossing connections into Incoming context / Outgoing context. A displayed containing component that is an ancestor of the current focus has a disabled ×; focus its parent first to remove it there.

Click a context's **+** to reveal removed neighbors again, including when that context was already partly open. **Collapse context** remains available in its action panel. When focused contents are removed and no real containing box remains on the diagram, their observations appear in **This component**. Click it or choose **Restore removed contents** to reveal those contents again. Removing a child from an expanded component keeps its uses in the surrounding real box. **Restore removed** restores all removed real boxes in the current view. Restored code may be collapsed; open its contents as usual.

**Undo** restores the preceding diagram state, including selection, expansion and camera. It applies to focus, expansion, removal, restoration, kind changes and Reset. Ctrl+Z or Command+Z works while focus is outside text fields. State and history live in the page's memory; reloading the file restores the generated initial view.

Focus here, breadcrumbs and finding a component establish a fresh scope without prior view removals. Undo can return to the previous view.

## Element kinds and generation-time exclusions

**Show element kinds** remains available. Hidden kinds retain their observations, aggregated through visible ancestors. **Find a component** can locate code removed from the current view.

The browser has no Hide components pattern field. CLI `--exclude` remains a separate operation: it removes selected subtrees and connected observations before projection. A generated HTML file with exclusions shows **Restore excluded components**; using it restores that evidence too. Undo and Reset can recover the original exclusion state. This action is separate from restoring boxes removed through the diagram.

## Reproduce a selected view

```sh
cargo run --offline -- docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --remove storage --format json --details
```

`--remove` takes real component selectors and retains observations. It selects a view and cannot be combined with `--all`. JSON records explicit removed IDs in `view_removed`; `context.open` records which directions are expanded. Browser export records the same selection and original evidence. These CLI/JSON fields belong to the provisional prototype contract.

The [explorer example and guide](examples/explorer/README.md) provide a prepared fixture, before/after examples and regeneration instructions. This feature changes diagram selection; extraction remains partial syntax analysis. It does not implement automatic multi-hop package traversal or a combined multi-package focus.
