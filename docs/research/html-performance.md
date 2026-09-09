# GlassDB HTML performance and expansion evidence

In the measured 2026-09-07 baseline, the fit-to-view layout lost readable scale before interactive computation became expensive. Opening the storage library reduces 16-unit component titles from **12.04 CSS pixels** in the package overview to **5.17 CSS pixels**. A dense but bounded selection has 395 components, 1,397 relationships, and **0.67-pixel** titles. Repeated edge routing was a measurable bottleneck and was subsequently optimized, as recorded below. These historical measurements establish a baseline; they do not choose a navigation policy or change the generated snapshot contract.

## Reproducible baseline

Measured 2026-09-07 against Overarcher `822d40d88d42c7832cdf75d8c0971e1a0cbe63e8` and GlassDB `8a3ff3695c0b094d5421329d07a8e94fe467c2f6`. GlassDB had no tracked modifications; its untracked `.agents/` and `.claude/` directories do not affect Rust extraction. The snapshot includes all scanned targets and conditional alternatives, including benchmarks and tests. It is the existing syntax-only extractor's model, not complete Rust semantic dependencies.

[Raw samples and scenario selectors](html-performance/metrics.json) include the HTML and benchmark SHA-256 values. [Generation provenance](html-performance/generation.json) records input revisions and the one-shot extraction/emission measurement. The benchmark loads the unmodified generated file using `file://`, blocks non-file page requests, and does not start a server.

Environment: Chrome 152.0.7977.82 in headless mode, Node 24.8.0, Linux 7.0.0-31-generic, Intel Core Ultra 9 185H with 22 logical CPUs. Main viewport is 1600 × 1050, device scale factor 1; the graph receives 1226 × 665 CSS pixels. Additional geometry checks use 900 × 800, where the fixed sidebar leaves 526 × 420 for the graph. Results describe this desktop and snapshot. Other concurrent backlog work was running; the experiment did not control CPU frequency, thermals, scheduler load, or garbage collection.

## Payload and evidence

| Measurement | Bytes / count |
| --- | ---: |
| Complete HTML | 16,835,045 bytes (16.84 MB, decimal) |
| Embedded JSON | 16,801,028 bytes |
| Observation array, serialized alone | 14,800,469 bytes |
| Element map, serialized alone | 1,982,529 bytes |
| Limitation array, serialized alone | 17,877 bytes |
| Sum of serialized observation source objects | 2,928,369 bytes |
| Whole HTML gzip level 9, size experiment only | 630,233 bytes |
| Elements / observations / limitation notes | 6,071 / 47,215 / 206 |
| Observations with unresolved targets | 36,909 |

The standalone component sizes omit their containing JSON keys and punctuation. Source-object bytes are a **subset** of observation bytes, not an additional payload category. Evidence dominates the file; repeated source paths and element identities give lossless compression considerable scope. The gzip result is a storage-size experiment only: the generated HTML still ships uncompressed, and this run did not test browser decompression, an alternative encoding, or a distribution mechanism.

One dev-profile extraction plus HTML emission took 2.01 seconds, excluding compilation. One fresh page navigation reached `DOMContentLoaded` at 241 ms and load completion at 243 ms; these include HTML parsing and initial execution, but exclude browser startup. Warm standalone `JSON.parse` and hierarchy indexing medians were 13.2 ms and 1.3 ms. Chrome's initial reported JS heap was approximately 37.3 MB; this is an implementation-specific estimate, not retained-memory or total-browser measurement.

The benchmark checks that each full-workspace projection accounts for all 47,215 observations through displayed relationships, hidden/internal observations, unresolved observations, or explicit filtering. It also checks the embedded observation count after every selection. Focusing intentionally leaves unrelated observations out of the selected view. The focused storage export contains 11,422 evidence records and source locations, and remains 5,092,122 bytes with pretty printing. The arrow inspector showed the two observations behind `Surrounding context → cache`: `Cache` at `crates/glassdb-storage/benches/cache.rs:61` and `Cache::new` at line 67. The source at line 61 was independently checked against the recorded GlassDB checkout. This validates evidence availability for the exercised paths; it is not an exhaustive semantic-conformance test.

## Expansion cost and readable scale

All timing columns below are medians in milliseconds. Each timing group has three warmups and 15 samples. Projection, layout, routing, and drawing are **standalone batches**, not instrumentation of one render: do not add or subtract their medians. In particular, drawing without yielding can collect more garbage than the later full-render samples, which yield between trials. `draw` includes layout, routes, SVG replacement, geometry measurement, and fit. Full-render samples time synchronous `render()` work; they do not include the input event queue or completed painting.

| Selection | Components | Relationships | Title CSS px after Fit | Project ms | Layout ms | Route batch ms | Draw ms | Render ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Workspace | 11 | 27 | 12.04 | 7.4 | 0.0 | 0.0 | 1.1 | 10.0 |
| Storage package expanded | 14 | 30 | 9.62 | 7.3 | 0.0 | 0.0 | 1.3 | 9.8 |
| Storage library expanded | 34 | 120 | 5.17 | 7.7 | 0.1 | 0.3 | 2.9 | 11.7 |
| Storage: node_store + tree_router expanded | 61 | 215 | 2.79 | 7.5 | 0.2 | 0.9 | 6.2 | 14.6 |
| Storage + trans libraries expanded | 53 | 352 | 3.02 | 8.2 | 0.3 | 2.4 | 8.8 | 17.8 |
| Both libraries and all immediate modules expanded | 395 | 1397 | 0.67 | 8.8 | 6.3 | 37.5 | 70.2 | 62.1 |
| Focus storage library | 20 | 74 | 10.33 | 7.5 | 0.0 | 0.0 | 1.8 | 10.6 |
| Focus storage; expand node_store + tree_router | 47 | 169 | 3.82 | 7.5 | 0.1 | 0.2 | 4.2 | 12.8 |
| Workspace; exclude glassdb-bench-* | 9 | 19 | 14.42 | 34.0 | 0.0 | 0.0 | 0.8 | 36.0 |

The dense selection expands every immediate module of the storage and transaction libraries, plus their ancestors (42 expanded elements). It leaves deeper types/members and other packages collapsed. It is a realistic stress selection from this repository, not an all-elements synthetic graph or evidence of how frequently users expand this far. `Components` excludes synthetic context boxes: focused storage additionally draws `Surrounding context`, for 21 rendered nodes.

The dense graph spans approximately 3,313 × 15,772 layout units and creates 8,241 SVG descendants. Its synchronous render sample maximum was 86.9 ms. A separate interval from starting render through two `requestAnimationFrame` callbacks had a median of 83.4 ms; small unfiltered views were approximately 33.3 ms and the filtered overview 50.0 ms. These callback intervals include deliberate frame scheduling and are **not** click-to-paint measurements. No perceptual latency threshold or frame-rate target has been agreed.

Actual screenshots at the main viewport, with no visual editing:

| Workspace | Storage library expanded |
| --- | --- |
| [![Workspace overview](html-performance/01-workspace.png)](html-performance/01-workspace.png) | [![Storage library expanded](html-performance/03-storage-library.png)](html-performance/03-storage-library.png) |

| Dense expansion | Focused storage library |
| --- | --- |
| [![Dense expansion](html-performance/06-dense-two-libraries.png)](html-performance/06-dense-two-libraries.png) | [![Focused storage](html-performance/07-focused-storage.png)](html-performance/07-focused-storage.png) |

The screenshots and measured title sizes show a scale problem even with only one library expanded. Focused storage roughly doubles title size relative to that expansion, but its 74 arrows still cross heavily; focusing and expanding two modules reduces titles to 3.82 pixels again. Thus focus alone does not establish a readable solution at every level. At the narrower viewport, overview titles are 7.60 pixels, dense titles 0.43 pixels, and focused storage titles 6.40 pixels. CSS-pixel size is a geometric proxy, not a human legibility study or an accessibility conformance claim. Edge crossings were visually inspected, not counted.

## Layout stability

The measured [layout implementation](../../src/html_explorer.js) recomputes sibling ranks and nested sizes from scratch. Each draw then calls `fit()`, even after a user expansion. For the nine workspace packages outside storage and trans, median screen-center displacement relative to the initial overview is 43.6 pixels after storage-package expansion, 111.2 pixels after library expansion, and 166.5 pixels in the dense selection; maxima are 53.8, 200.2, and 295.1 pixels. These measurements combine layout movement and camera refitting, because both affect users' visual context. Per-package screen and layout positions are retained in the raw results. This is expansion stability, not stability across source revisions or a browser cumulative-layout-shift score.

A real keyboard expansion handler was also exercised after manually zooming the overview by 2×. The camera width changed from 814.88 to 2,039.03 layout units when opening the storage package, losing that manually selected zoom. Stable anchoring or preserving the camera would improve continuity at the cost of leaving some newly revealed content offscreen; choosing this behavior requires human feedback.

## Bottlenecks and follow-up choices

The following observations are grounded in local source and the measured file, rather than assumptions about a replacement library:

- Edge routing was optimized after this baseline. The per-draw index preserves route geometry and evidence; the controlled result is recorded in [Completed routing optimization](#completed-routing-optimization). Remaining large-view work should start from that implementation rather than repeat the completed optimization.
- [Projection](../../src/html_model.js), `project`, constructs element-name suffixes and recomputes exclusion matches each render, then scans all observations. The same overview with one `glassdb-bench-*` wildcard takes 34.0 ms to project instead of 7.4 ms, despite showing fewer nodes. Caching immutable name candidates and exclusions keyed by patterns, plus avoiding exclusion work for no patterns, are candidates whose semantics need conformance checks.
- Layout rescans relationship endpoints for each expanded sibling group. The dense view's separate layout batch is 6.3 ms. Drawing also replaces every SVG node and measures `getBBox`; layout and routing timings do not isolate the remaining DOM, text, style, or paint cost. A profiler or controlled implementation comparison is needed before attributing the remainder or replacing the rendering backend.
- Snapshot parsing is a one-time cost; projection and routing recur during navigation. Removing evidence from HTML would alter reversible filtering, offline navigation, and exports. The payload is highly compressible, but an encoding or loading change is a separate contract/distribution decision. No evidence-dropping proposal is needed to address the demonstrated recurring work.

Important unresolved navigation choice: should the next prototype make focus the primary action for large components while retaining optional expansion, or keep expansion primary and invest in readable scale plus camera/sibling stability? Focus trades simultaneous sibling context for more screen space; in-place expansion retains that context but needs a way to explore content larger than the viewport. **Recommendation for human discussion:** test focus as the default large-component navigation while retaining explicit expansion, because even one expanded library loses readable scale, while profiling remaining projection and drawing work without changing evidence. This is a proposal, not an accepted decision. No cutoff for “large,” automatic hiding/capping, new layout backend, performance budget, or source-evidence encoding has been selected. Present those choices with a focused project demo before implementing them.

## Completed routing optimization

A controlled comparison on 2026-09-07 reduced the dense selection's route batch from **38.3 ms to 0.8 ms** median, including index construction, and synchronous rendering from **87.1 ms to 57.8 ms**. The candidate was `c3180805d4ac530cab12fdd6170311207efdfa05`, against baseline `e09d7729b55e655f4e78ed22e99bb9344f146558`, with GlassDB at the same `8a3ff3695c0b094d5421329d07a8e94fe467c2f6` revision.

Chrome 152.0.7977.82 ran headless at 1600 × 1050 on the same Intel Core Ultra 9 185H, using Node 24.8.0. Trials used three warmups and 15 samples per page, alternating baseline/candidate order. Exact SVG paths, ordering, widths, camera and evidence matched across six catalog and eleven GlassDB selections. The two pages shared a browser process, so these timings should not be directly compared with the earlier single-page baseline table. They do not establish a frame-rate guarantee; projection, drawing and readable scale remain separate concerns.

The active [routing regression](../../tests/edge_routing.mjs) and its [original routing oracle](../../tests/fixtures/edge-routing-baseline.js) retain the 178 exact-path cases, including reciprocal/self edges and repeated pair references. The completed investigation's full report, raw JSON and comparison script are preserved in Git at candidate `c3180805`; they are no longer needed as separate current research artifacts. For its exact historical reproduction recipe, read `git show c3180805:docs/research/edge-routing.md` and run it from that revision, whose model/template still match its script-swapping assumptions.

## Rerun and inspect

These measurements describe historical HTML, before the accepted context/removal controls. The [baseline harness](../../scripts/benchmark-html.cjs) uses that older page interface, including its former filter field. It is not a benchmark for today's generated explorer. Reproduce the recorded baseline from source/instrumentation revision `9a7b0a417483b34351c9c82d8835cf2358961469` (production source unchanged from the measured `822d40d`), rather than running the old harness against current HTML.

From the current integration checkout, export the pinned source and GlassDB input into a disposable directory:

```sh
baseline_dir=$(mktemp -d /tmp/overarcher-html-baseline-XXXXXX)
git archive 9a7b0a417483b34351c9c82d8835cf2358961469 | tar -x -C "$baseline_dir"
mkdir "$baseline_dir/glassdb"
git -C /home/mbrt/priv/glassdb-rs archive 8a3ff3695c0b094d5421329d07a8e94fe467c2f6 | tar -x -C "$baseline_dir/glassdb"
cd "$baseline_dir"
cargo build --locked --offline --target-dir /tmp/overarcher-baseline-build
mkdir output
/tmp/overarcher-baseline-build/debug/overarcher "$baseline_dir/glassdb" --format html > output/glassdb.html
node scripts/benchmark-html.cjs \
  output/glassdb.html output \
  /path/to/playwright /path/to/chrome
```

Use local installed Playwright/Chrome paths for the last two arguments. The historical harness launches a disposable headless browser with `--no-sandbox`, writes metrics/screenshots/export under `output`, and checks unique GlassDB scenario selectors. Preserve the recorded tool versions and environment when comparing timings; output paths and tool versions can change generated hashes or measurements.

For manual inspection, open the generated `output/glassdb.html`. Expand `glassdb-storage`, then `glassdb_storage`; observe title scale and movement of other packages. Choose **Focus here** and compare the same library with surrounding uses grouped into context. Inspect an arrow's source evidence and export the view JSON. This older file intentionally demonstrates the measured baseline. The report, raw measurements, four screenshots and pinned reproduction recipe retain the useful evidence; full generated snapshots, exports and intermediate screenshots are disposable.
