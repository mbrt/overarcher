# Compare dependency return placements

Open [the comparison](index.html). It starts with a visible explanation and the actual B02 viewer already showing `search → storage`. A, B and Current move the same working return control. Both alternatives use **← Back to previous view**; Current retains the original wording. The comparison buttons are prototype tools, not proposed product controls.

- **A — Beside breadcrumbs (recommended):** navigation is grouped together; the mode label stays visible, and the group takes its own row on narrow screens.
- **B — Diagram header:** return and mode appear at the top of the canvas, before counts/zoom; the action stays attached to the view it closes.

Return restores the captured scope and expansion while retaining current kind/exclusion filters. It differs from Reset view and clicking a scope breadcrumb. Use **Restore dependency example** to start again. The opening brief requests a placement/label choice, not final feature acceptance. Reply in the conversation; this page does not submit feedback.

This is a runnable presentation experiment derived from the committed [B02 demo](../b02/index.html), code `369d197`, reviewed full candidate `379df6e`. It preserves the embedded snapshot, model and explorer; the additional comparison script moves the existing button and label, wraps render to keep the placement, and seeds the example through the existing dependency-capture operation. No production source changes are included. Exact candidate and review evidence are recorded in [Q14](../../../docs/tasks/q14.md).

The page is self-contained, with no server or network assets. Regenerate from any checkout containing these committed artifacts:

```sh
python3 artifacts/demos/q14/build.py
```

The generator reads the sibling B02 artifact and local CSS/JS, then replaces its opening brief with [brief.json](brief.json). Keep the B02 artifact while this comparison is retained. Regeneration must preserve and recheck the intro and all three placements. Keep the comparison until the [navigation decision](../../../docs/tasks/q14.md) is settled and the dependent feature no longer needs it.
