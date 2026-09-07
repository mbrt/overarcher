# Inspect direct dependencies at the current level

This guide describes the candidate on `backlog/b02-direct-dependencies`, awaiting feature acceptance. The saved demo is available in the integration checkout; CLI regeneration uses the feature checkout until the implementation is merged.

The dependency view keeps one selected component and the components it directly uses. It uses the boundaries displayed when the action is invoked. At a module view, `search` keeps `storage` as a collapsed dependency; if `Store` is already exposed, the captured view can use that type boundary instead. This follows the [recorded choice](design.md#direct-dependency-component-boundaries-2026-09-07).

The distinction is visible in the [review demo](../artifacts/demos/b02/index.html). It begins with the ordinary diagram and a short explanation of the new action. The source fixture contains these observed relationships:

```mermaid
flowchart LR
    C[consumer] --> S[search]
    S --> D[storage]
    D --> T[telemetry]
    U[unrelated]
```

Select `search` and choose **Direct dependencies**. The initial result is `search → storage`, with both components collapsed. The incoming-only consumer, unrelated module and transitive-only telemetry module are hidden. An unused import from `unrelated` establishes no observed dependency.

Expand `storage` to see `Store`; expanding a captured component reveals its contents without adding another dependency hop. Click an arrow to inspect the original field/call observations and source locations. Hidden function/member kinds still contribute their uses. Wildcard exclusions continue to remove excluded code and its uses.

Outgoing observations select the components. Relationships between retained components remain available, including reciprocal uses; unresolved observations in their contents remain inspectable.

The ordinary **Focus here** action remains available. **Exit dependencies** returns to the starting scope and expansion while retaining current filters. To compare type boundaries in the demo, expose `Query` and `Store` in the ordinary view, select `Query`, then choose **Direct dependencies**: the result is `Query → Store`.

The dependency view records its selected component, captured components and starting scope/expansion in JSON so its component boundaries can be explained and reproduced.

## CLI selection

Use `--level`, `--expand`, `--kinds` and `--exclude` to describe the starting view, then add `--dependencies` with a displayed component selector. The focused scope itself can also be selected. Captured components start collapsed. `--dependency-expand` opens contents within the captured selection afterward.

From the checkout containing the feature:

```sh
cargo run --offline -- artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --dependencies search --format text
cargo run --offline -- artifacts/demos/b02/fixture \
  --level dep_demo:lib:dep_demo --dependencies search \
  --dependency-expand storage --format json --details
```

Text, JSON, Mermaid and interactive HTML describe the same selected components and their evidence. A complete snapshot remains a separate operation. The [demo README](../artifacts/demos/b02/README.md) supplies exact candidate-aware regeneration instructions while feature acceptance is pending.

## Scope and limits

This filters observed relationships; it does not improve syntax extraction or infer missing uses. Grouping depends on the starting view. It does not automatically open target owners, normalize all boxes to the same kind/depth, or expand package dependencies recursively.

When a focused starting view already groups external endpoints as surrounding context, that existing boundary stays collapsed and inspectable. It includes the selected subtree's outgoing evidence to that context, without importing unrelated external observations. Captured real components retain their original source identities and parents; rendering a selection does not rewrite Rust containment.
