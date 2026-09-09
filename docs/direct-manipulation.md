# Shape a diagram through context

Choose **Focus here** on a component to show its contents and separate Incoming context / Outgoing context. Open either context to reveal directly connected neighboring boxes. Code boxes remain solid green; context boxes are dashed blue. Their **+** reveals components, and **×** removes that direction from the view.

Select a real box and choose **Remove from view**. The box and its displayed descendants disappear, while their observations regroup into a remaining containing box or context. Removing an external neighbor folds its crossing connections into Incoming context / Outgoing context. A displayed containing component that is an ancestor of the current focus cannot be removed there; its action explains how to focus its parent first. Click the context's **+** to reveal removed neighbors again, including when that context was already partly open. **Collapse context** remains available in its action panel.

When focused contents are removed and no real containing box remains on the diagram, their observations appear in **This component**. Click it or choose **Restore removed contents** to reveal those contents again. Removing a child from an expanded component keeps its uses in the surrounding real box. **Restore removed** restores all removed real boxes and dismissed context controls in the current view. Restored code may be collapsed; open its contents as usual.

## Remove a direction and recover

Removing a context dismisses that direction and collapses its disclosure. Its crossing arrows disappear from the visible view. A neighbor connected in both directions remains a single real box if the other open context still exposes it; the other direction's observations remain intact. **Restore removed** brings dismissed context controls back collapsed, ready to reveal neighbors.

**Undo** restores the preceding diagram state, including selection, expansion and camera. It applies to focus, expansion, removal, restoration, kind changes and Reset. Ctrl+Z or Command+Z works while focus is outside text fields. State and history live in the page's memory; reloading the file restores the generated initial view.

Focus here, breadcrumbs and finding a component establish a fresh scope without prior view removals or dismissed context. Undo can return to the previous view. Opening a neighbor's code contents adds no dependency hop. To explore its own neighborhood, focus it and reveal its context.

## Element kinds and generation-time exclusions

**Show element kinds** remains available. Hidden kinds retain their observations, aggregated through visible ancestors. **Find a component** can locate code removed from the current view.

The browser has no Hide components pattern field. CLI `--exclude` remains a separate operation: it removes selected subtrees and connected observations before projection. A generated HTML file with exclusions shows **Restore excluded components**; using it restores that evidence too. Undo and Reset can recover the original exclusion state. This action is separate from restoring boxes removed through the diagram.

## Reproduce a selected view

```sh
cargo run --offline -- artifacts/demos/b16/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --remove storage --format json --details
cargo run --offline -- artifacts/demos/b16/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --dismiss-context incoming --format html > /tmp/overarcher-view.html
```

`--remove` takes real component selectors and retains observations. `--dismiss-context` takes incoming, outgoing, both or none. These select a view and cannot be combined with `--all`. JSON records explicit removed IDs in `view_removed`, and dismissed directions in `context.dismissed`. Browser export records the same selection and original evidence. These CLI/JSON fields belong to the provisional prototype contract.

The [live demo and review guide](../artifacts/demos/b16/README.md) provide a prepared fixture, before/after examples and regeneration instructions. This feature changes diagram selection; extraction remains partial syntax analysis. It does not implement automatic multi-hop package traversal or a combined multi-package focus.
