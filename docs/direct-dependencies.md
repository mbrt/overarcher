# Explore incoming and outgoing context

The user approved this focused-context interaction and appearance on 2026-09-07. The [review demo](../artifacts/demos/b02/index.html) is generated from the runnable project, with an opening explanation and source evidence embedded. Its README identifies the exact candidate and verification status.

Select a component and choose **Focus here**. The diagram shows its contents, with external uses grouped into two nodes:

```mermaid
flowchart LR
    I["Incoming context +"] --> Q["Focused contents"]
    Q --> O["Outgoing context +"]
```

Context boxes use pale blue fills, dashed outlines and rounder corners; actual code components retain solid green styling. The context appearance persists when expanded, hovered or selected. Contexts only expand and contract. The [direct diagram controls](direct-manipulation.md) put × on real components; removing a neighbor folds its crossing uses back into context.

**Incoming context** contains components that use the focused code. **Outgoing context** contains components used by the focused code. Open either node to reveal one level of direct neighboring components, initially collapsed. Each direction expands and collapses independently; the context control remains available after opening it. This follows the [selective-context decision](design.md#selective-focused-context-2026-09-07).

The context uses the component boundaries from the view before focusing. In the demo, start at the module view, select `search`, and choose **Focus here**. `Query` is inside the focused module. Open outgoing context to reveal `storage`; incoming uses stay grouped. Expanding `storage` reveals `Store`, without introducing transitive-only `telemetry`. Both context boxes still belong to `search`: expanding code contents does not create another context pair. To explore storage's own neighborhood, focus it and open its context. The current [diagram demo](../artifacts/demos/b16/index.html) labels each context's owner and highlights its revealed neighbors on hover or keyboard focus.

Open incoming context too. `consumer` appears, and the shared `storage` component is shown once: `Query` uses `Store`, while `Store::notify` accepts a `Query`. Click arrows to inspect the actual observations and source locations. Collapsing incoming context regroups incoming relationships while storage stays visible through outgoing context; collapsing outgoing works symmetrically. A real component's identity and evidence are not duplicated just because both directions expose it.

Breadcrumbs navigate to enclosing scopes. **Focus here** on a revealed component explores that component's contents and context. There is no separate **Direct dependencies** mode or **Exit dependencies** control. Reset restores the generated file's initial selection.

Kind filters hide boxes while retaining their observations. CLI wildcard exclusions remove matching subtrees and connected observations; **Restore excluded components** restores them in the browser. Opening or expanding a context does not turn unused imports, unrelated code, or transitive-only relationships into direct neighbors.

## Command line

The starting view uses `--level` and `--expand`. `--focus` performs the focus step from that view, preserving its component boundaries. `--context` selects which directional contexts open, and `--context-expand` opens contents within those captured neighboring components.

From the project checkout:

```sh
cd /home/mbrt/priv/overarcher
cargo run --offline -- artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --focus search --context outgoing --format text
cargo run --offline -- artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --focus search --context both \
  --context-expand storage --format json --details
```

Without a preceding navigation step, direct `--level` views expose context using the nearest real sibling branches along the scope’s containment path. When focusing further in the browser, the containing view’s boundary seed remains available for external branches that were previously grouped as context.

Text, JSON, Mermaid and HTML describe the same selected view and evidence. JSON records the context selection for reproduction; exported browser JSON uses the same contract. The provisional CLI and JSON contract remain subject to the backlog's versioning work.

## Scope and limits

This changes navigation and projection, not Rust extraction. Observation counts remain syntax-analysis evidence, not proof of complete semantic coverage. Context expansion reveals directly connected boundaries; opening a neighbor's Rust contents does not recursively follow its dependencies. Original source identities, locations and evidence remain available.

The [demo README](../artifacts/demos/b02/README.md) contains the exact regeneration command, candidate and verification evidence.
