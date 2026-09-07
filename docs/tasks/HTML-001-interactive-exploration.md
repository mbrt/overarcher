# HTML-001: interactive structure exploration

The user wants to explore project output as interactive HTML: filtering changes the view immediately, and clicking components expands them. This prototype adds `--format html` to the runnable CLI and applies the existing hierarchy and observed-use rules to a browser view.

Acceptance decision: does the interaction provide a useful starting point for exploring GlassDB, or should expansion, filtering, or focus behave differently? Live source refresh, include-with-dependency-depth filters, and production layout/format stability are outside this iteration.

## Ownership and revisions

- Canonical TODO: `/home/mbrt/priv/overarcher/TODO.md`.
- Integration checkout: `/home/mbrt/priv/overarcher`, branch `main`.
- Historical item worktree: `/tmp/overarcher-html-explorer` (removed after integration). Branch `codex/html-explorer` retains its commits.
- Base: `45fb5f2c9a0062944563e0cb684ea89b4a241385`.
- Initial candidate: `bce1947` (`Prototype standalone interactive HTML exploration`).
- Revised candidate: `aa6d2b3bd483db5da1724cdc5d31ce8c8829d003` (`Separate dependency routes and preserve exploration focus`).
- Owner: primary implementation agent; independent reviewer: `html_review`.
- The work began in the integration checkout under its previous instructions. When the workflow instructions changed, the completed implementation was copied into the isolated item worktree and committed for independent review. Concurrent development-workflow changes remain separate. The accepted item has now been merged; the integration and cleanup record appears below.

## Guided review

Open the prepared [GlassDB explorer](../../target/glassdb.html) in a browser. This is the actual CLI output with real GlassDB observations, not a mockup. It runs offline with all assets and source evidence embedded.

Regenerate it from the integration checkout:

```sh
cd /home/mbrt/priv/overarcher
cargo run --quiet -- ~/priv/glassdb-rs --format html > /tmp/glassdb.html
# Open /tmp/glassdb.html in a browser.
```

Try these three short scenarios:

1. **Filter and restore:** the initial view shows 11 packages and 27 arrows. Enter `glassdb-bench-*` under **Hide components**. The view shows 9 packages and 19 arrows, with a recalculated width legend. Clear the filter to restore the benchmarks.
2. **Expand and focus:** click `glassdb-storage`, then its `glassdb_storage` library target. Other packages remain visible while the selected contents open. Click **Focus here** to give the storage modules the full diagram; use the breadcrumbs to return. Click an expanded header to collapse it, or use **Collapse all**. Pan and zoom if the view becomes crowded.
3. **Inspect and export:** reset the view, then click the `glassdb-storage → glassdb-proto` arrow. The panel shows 50 observed uses, including signature/construction evidence and source locations. **Export view JSON** downloads the current selection and all associated evidence, including observations beyond the panel's first 50 rows.

The visual model is:

```mermaid
flowchart LR
    Snapshot["Source snapshot"] --> View["Current scope + expansion + filters"]
    View --> Diagram["Components + weighted arrows"]
    Diagram -->|"click component"| View
    Diagram -->|"click arrow"| Evidence["Actual uses + source locations"]
    View --> JSON["Export view JSON"]
```

Accepted on 2026-09-07: the user said, “The first version looks good.” This covers the demonstrated candidate `aa6d2b3bd483db5da1724cdc5d31ce8c8829d003`. Filtering by element kind and focusing on a component with only its direct dependencies were requested as follow-up TODO items, not acceptance blockers.

## Verification

- `cargo test --offline`: all four existing regression tests pass.
- `cargo clippy --offline --all-targets -- -D warnings`: passes.
- Rust formatting, JavaScript syntax checks, and `git diff --check`: pass.
- Chrome opened the complete standalone GlassDB file with page network requests blocked. The browser's visible elements, expanded groups, relationships by kind, and internal/unresolved counts matched CLI JSON across seven initial, filtered, expanded, focused, and search-selected views.
- Browser actions exercised mouse arrow selection, keyboard expansion, collapse, context inspection, focus fallback when hidden, wildcard clearing, empty views, search, reset, zoom, and JSON download. Initial CLI flags and safe embedding of a project path containing a closing script tag were checked too.
- The initial GlassDB page loaded in about 0.5 seconds in the local browser check. One measured wildcard projection took 78 ms; these are local observations, not a performance guarantee.
- The demo was visually inspected at desktop and narrower widths. Initial layout problems were reduced by vertical dependency ranks and wrapping large cycles.

## Review and integration

The first independent review against `bce1947` found two material issues:

1. **Implement — overlapping arrows selected the wrong dependency.** Some vertically aligned and reciprocal paths shared geometry; the topmost hit target could conceal another relationship. The fix distributes endpoints, separates reciprocal routes, and bends longer paths away from aligned short paths. Diagram fitting includes the resulting path extents. Rechecked by sampling centerlines in the actual browser and identifying their hit targets.
2. **Implement — keyboard expansion lost focus.** Replacing the SVG removed the focused node. The fix restores focus to its recreated component, or a visible ancestor/breadcrumb if it disappears. Navigation from the inspector also leaves focus on the current breadcrumb.

The revised candidate passed the original review reproducer: no inaccessible arrow centerlines were found in the initial, expanded-storage-package, or focused-storage-library views, and keyboard expansion retained focus on the storage node.

Independent re-review of `aa6d2b3bd483db5da1724cdc5d31ce8c8829d003` reported **no remaining material findings**. The reviewer verified selectable arrows in initial, filtered, expanded, focused, and narrower focused GlassDB views; keyboard expansion/collapse retained focus, and there were no browser errors. The guide was reviewed too.

The reviewed implementation was merged into `main` at `7c9248cf6fba066c7c53a29e6f01c816c968ff19` after recording human acceptance. Changes after reviewed candidate `aa6d2b3` contain only tracker additions, the reviewed guide, and factual acceptance/review records; implementation behavior is unchanged. Existing concurrent workflow edits were preserved byte for byte during integration. All four regression tests and `git diff --check` passed on the merged result.

The item worktree `/tmp/overarcher-html-explorer` was removed after confirming it was clean, its reviewer had completed, and no process used it. The prepared GlassDB HTML is preserved in the integration checkout and matched the candidate byte for byte. The item branch is retained. Final status and cleanup records are committed through the temporary coordination branch `codex/html-explorer-closure`; its worktree is removed after that bookkeeping merge.

## Limitations relevant to acceptance

The HTML is a snapshot; re-run the CLI when source changes. Browser state is temporary. The file includes all extracted evidence, including hidden elements, and is about 17 MB for GlassDB. Filtering hides elements rather than removing them from the file. Dense relationships and deep expansions can still become crowded; focus and zoom are available. The syntax-only analysis remains partial, so missing arrows and use counts do not establish purity. Browser projection currently duplicates the Rust rules; keeping them aligned is follow-up work in TODO.
