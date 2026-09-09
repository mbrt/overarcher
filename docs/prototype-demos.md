# Explain the prototype before asking for feedback

Open a review demo with a short, visible text block in the page itself. State the change, a concrete before/after difference, two or three actions with expected results, and the decision or feedback requested. Use the actual component names and controls. Explain whether the change affects presentation or extraction so a familiar-looking diagram is not mistaken for an unchanged result.

Keep the explanation visible on first load, above the live project view. A diagram from the runnable project remains the demonstration; the introduction guides its review. Label any hypothetical example or mockup. Record feedback in the conversation rather than implying the page submits or saves acceptance.

## Annotate a generated HTML demo

Keep each review demo in `artifacts/demos/<item-id>/` with a ready-to-open `index.html`, required assets/data, saved brief, and short README. Use relative asset links. The README identifies the candidate and feedback request, gives exact regeneration or restart commands, and explains any prerequisites. Standalone HTML snapshots already contain their data and viewer; they need no server.

Generate the real snapshot using the item branch, then add its brief. For example, from that checkout (adjust the integration path and generation options):

```sh
demo_dir="/home/mbrt/priv/overarcher/artifacts/demos/<item-id>"
cargo run --quiet -- /path/to/project --format html > "$demo_dir/index.html"
python3 /home/mbrt/priv/overarcher/scripts/annotate-demo.py "$demo_dir/index.html" "$demo_dir/brief.json"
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

Before presenting the link, open the annotated page at desktop and narrow widths, follow the listed actions, and check the resulting evidence. Refresh screenshots after annotation. Review copy should help the user assess the feature; branch hashes and internal workflow bookkeeping belong in the README or task notes.

Commit and integrate artifact-only updates through a coordination branch while feature acceptance is pending, then present links from the durable integration checkout. This publishes review evidence without accepting or merging the feature implementation. `/tmp` is for disposable intermediate files and build caches, never the only copy of a pending review demo.

Retain artifacts while review or acceptance is pending or another retained ticket references them. At ticket cleanup, preserve reusable demos and lasting evidence in project docs/assets, repair links, then commit deletion of disposable artifact directories through the existing cleanup procedure. Git history retains previous versions.

The [maintained explorer example](examples/explorer/README.md) shows the accepted controls and provides a reusable fixture and browser checks. Its optional feedback prompt does not request acceptance again.
