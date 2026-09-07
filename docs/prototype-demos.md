# Explain the prototype before asking for feedback

Open a review demo with a short, visible text block in the page itself. State the change, a concrete before/after difference, two or three actions with expected results, and the decision or feedback requested. Use the actual component names and controls. Explain whether the change affects presentation or extraction so a familiar-looking diagram is not mistaken for an unchanged result.

Keep the explanation visible on first load, above the live project view. A diagram from the runnable project remains the demonstration; the introduction guides its review. Label any hypothetical example or mockup. Record feedback in the conversation rather than implying the page submits or saves acceptance.

## Annotate a generated HTML demo

Generate the real snapshot using the item branch, then add its brief:

```sh
cargo run --quiet -- /path/to/project --format html > /tmp/demo.html
python3 scripts/annotate-demo.py /tmp/demo.html /path/to/brief.json
```

The brief contains plain text, which is escaped for HTML:

```json
{
  "title": "A specific change to inspect",
  "changed": "What this candidate adds or changes.",
  "before": "The concrete previous behavior.",
  "after": "The new behavior visible below.",
  "steps": ["Use a named control; expect a specific visible result."],
  "feedback": "The exact behavior to accept or change."
}
```

Reapplying a brief replaces its previous opening block. It leaves the embedded snapshot and explorer scripts intact. Keep the brief with its task's review artifacts and include the annotation command in the exact regeneration instructions. Use an absolute script/brief path when the helper and feature live in different worktrees.

Before presenting the link, open the annotated page at desktop and narrow widths, follow the listed actions, and check the resulting evidence. Refresh screenshots after annotation. Review copy should help the user assess the feature; branch hashes and internal workflow bookkeeping belong in task notes.
