# Shape a diagram through context

Choose **Focus here** on a component to show its contents and separate Incoming context / Outgoing context. Open either context to reveal directly connected neighboring boxes. Code boxes remain solid green and have **×** to remove them from the view. Dashed blue context boxes only expand and contract; they cannot be removed.

Hover or keyboard-focus a component box to highlight every displayed arrow entering or leaving it, including arrowheads and self-loops. The same highlight remains over its × control. Hover takes precedence over earlier keyboard focus; moving away restores that focus or the selected context's highlight. A component highlight follows the arrows attached to its displayed box; expanded children have their own arrows.

## One context pair for the focused scope

Each context box names its owner, such as **Context for search**, and reports how many neighboring components it reveals. Hover or keyboard focus highlights those components and the direction's crossing arrows. When both directions expose the same neighbor, it appears once. Contracting one direction regroups its arrows into context while the other direction can keep the shared neighbor visible.

Revealing `storage` while focused on `search` keeps both contexts owned by `search`. Opening storage's code contents reveals `Store`, without adding another dependency hop or another context pair. **Focus here** on storage replaces the pair with storage's own context; its outgoing context can then reveal `telemetry`. Undo returns to the previous focus.

## Open the source of a use

Run `cargo run -- /path/to/project --serve`, open the printed local URL, and keep the command running. Click a dependency arrow to inspect its concrete uses. Choose **Open source in → Zed / VS Code** above the inspector, then click a use's `file:line`. Keyboard users can tab to a source location and press Enter or Space. The editor opens the analyzed project and the current local file at the recorded line, column 1. This is the location where the use occurs. Unresolved observations offer the same source actions.

The local process invokes `zed --existing PROJECT FILE:LINE:1` or `code PROJECT --goto FILE:LINE:1`. Install the selected editor with its command on the serving process's PATH. The editors reuse a matching project when available; Zed can add an unmatched project to an existing window's project sidebar. The inspector reports launch failures so you can correct the editor setup and retry. If you stop and restart Overarcher, open its new URL. The served page is a single analysis snapshot; it does not watch edits.

The selected editor remains in effect through focus changes, filters, Undo and Reset; a page reload starts with Zed. Editor selection and source activation do not change the diagram or add Undo entries. Source files must still be available at their analyzed paths, and line numbers describe the source when the report was generated. Regenerate after moving the checkout or changing the source.

Standalone `--format html` export remains available. Its source links use the editor's registered URL handler and open only the file; the browser may ask to open the application. Use served mode for opening the whole project. On Linux, if Zed's desktop entry exists but the browser says “No apps available”, compare `gio mime x-scheme-handler/zed` with `xdg-mime query default x-scheme-handler/zed`: an absent application cache can make these disagree. Rebuild the user cache with `update-desktop-database ~/.local/share/applications`, then retry the link. This was the cause of the initial Zed handoff failure on the development machine.

The HTML records the same analysis root used for source evidence. This resolves relative paths correctly even when the CLI starts from a workspace member, a manifest or a standalone Rust file. Absolute external source paths remain absolute. The existing JSON snapshot and evidence keep their original relative/absolute path spelling.

## Remove components and recover

Click **×** directly on a real box. The box and its displayed descendants disappear, while their observations regroup into a remaining containing box or context. Removing an external neighbor folds its crossing connections into Incoming context / Outgoing context. A displayed containing component that is an ancestor of the current focus has a disabled ×; focus its parent first to remove it there.

Click a context's **+** to reveal removed neighbors again, including when that context was already partly open. **Collapse context** remains available in its action panel. When focused contents are removed and no real containing box remains on the diagram, their observations appear in **This component**. Click it or choose **Restore removed contents** to reveal those contents again. Removing a child from an expanded component keeps its uses in the surrounding real box. **Restore removed** restores all removed real boxes in the current view. Restored code may be collapsed; open its contents as usual.

**Undo** restores the preceding diagram state, including selection, expansion and camera. It applies to focus, expansion, removal, restoration, kind changes and Reset. Ctrl+Z or Command+Z works while focus is outside text fields. The Undo history lives in page memory and starts empty after a reload. The current view is saved in the URL.

Focus here, breadcrumbs and finding a component establish a fresh scope without prior view removals. Undo can return to the previous view.

## Element kinds and generation-time exclusions

**Show element kinds** remains available. Hidden kinds retain their observations, aggregated through visible ancestors. **Find a component** can locate code removed from the current view.

The browser has no Hide components pattern field. CLI `--exclude` remains a separate operation: it removes selected subtrees and connected observations before projection. A generated HTML file with exclusions shows **Restore excluded components**; using it restores that evidence too. Undo and Reset can recover the original exclusion state. This action is separate from restoring boxes removed through the diagram.

## Return to a saved view

The address bar updates automatically when you change filters, remove or restore boxes, expand components or context, focus another component, inspect a component or arrow, or pan and zoom. Refresh or copy the full URL into another tab to restore that view against the same snapshot. The captured context and source evidence selection return with it.

Browser Back/Forward navigates between pages; diagram changes replace the current history entry. Use **Undo** for diagram steps. **Reset view** restores the generated starting view and updates the URL; removing the saved fragment from the URL also starts from that generated view. Search text, the selected editor and the Undo stack are not saved.

View links work with both exported HTML and a running local report. A file link needs the same report at that path; a served link needs its originating command to remain running. Restarting the server prints a new base URL. Saved views are tied to the analyzed snapshot: an invalid link or one from a different snapshot shows the generated view with an explanation. A changed source snapshot is not automatically matched or migrated.

## Reproduce a selected view

```sh
cargo run --offline -- docs/examples/explorer/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --remove storage --format json --details
```

`--remove` takes real component selectors and retains observations. It selects a view and cannot be combined with `--all`. JSON records explicit removed IDs in `view_removed`; `context.open` records which directions are expanded. Browser export records the same selection and original evidence. These CLI/JSON fields belong to the provisional prototype contract.

The [explorer example and guide](examples/explorer/README.md) provide a prepared fixture, before/after examples and regeneration instructions. This feature changes diagram selection; extraction remains partial syntax analysis. It does not implement automatic multi-hop package traversal or a combined multi-package focus.
