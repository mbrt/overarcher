# Selection decisions

The accepted HTML prototype records requests for kind filtering and one component plus direct observed dependencies in `docs/design.md#interactive-html-exploration`; the following details were not previously settled. Kind-filter implementation is now authorized and assigned to the coordinator. Canonical statuses are in TODO; ownership is in [run notes](backlog-run.md).

## Q10

Decision needed by B01: should hiding an element kind remove its observations?

```text
Query::run() uses Store
        |
        +-- Hide function boxes: Query -> Store remains
        +-- Remove function uses: that arrow disappears
```

| Choice | Visible result | Consequence |
| --- | --- | --- |
| Hide boxes, retain observations (recommended) | Functions disappear; ancestors summarize their uses | Fits filtering displayed elements; counts continue describing observed component dependencies |
| Remove kinds and their uses | Functions and uses disappear from the selection | Like subtree exclusion; a component can lose an arrow despite remaining code using the dependency |

The first choice still needs containing hierarchy for navigating to structs. Explain the selected kinds and keep CLI/browser projections aligned. Recommendation: evidence-preserving display filtering. Human answer (2026-09-07): “keep their uses when functions are hidden.” Recorded in [design](../design.md#selection-filter-decisions-2026-09-07).

## Q11

Decision needed by B02: outgoing dependencies only, or also incoming consumers?

```text
Consumer -> Selected -> Dependency -> Transitive

Outgoing one hop:      Selected -> Dependency
Both directions:      Consumer -> Selected -> Dependency
```

Recommendation: outgoing only, because the requested view is a component plus its dependencies. The selected component and dependency components initially remain collapsed, with existing expansion available. Unrelated and transitive-only components are hidden; imports/declarations alone create no observed dependency. Source evidence remains available. This differs from the existing focus action, which opens the component's contents and groups outside endpoints as surrounding context.

Human answer (2026-09-07): “yes, selected + outgoing.” Recorded in [design](../design.md#selection-filter-decisions-2026-09-07). Final acceptance of each implemented feature is separate from a design answer.

