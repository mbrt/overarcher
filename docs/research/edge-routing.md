# Equivalent edge routing with one index per draw

The HTML explorer now computes endpoint slots and reciprocal relationships once per draw. Path geometry, relationship ordering, evidence, widths, layout and camera behavior are unchanged. On the measured dense GlassDB selection, the route batch fell from **38.3 ms to 0.8 ms** median, including index construction; synchronous full rendering fell from **87.1 ms to 57.8 ms**. Small views showed little consistent overall change.

The earlier [GlassDB evaluation](html-performance.md) found two complete pair-array filters, adjacency `indexOf` searches, and a reciprocal scan for every edge. The new `indexEdgeRoutes` in [the explorer](../../src/html_explorer.js) uses two passes over the pairs with maps/sets. Its expected indexing work and temporary storage are linear in the number of pairs. `edgePath` consumes the resulting slots. The index is local to one draw and never cached across a changed projection; pair objects and evidence are not modified.

## Exact equivalence checks

The [focused regression](../../tests/edge_routing.mjs) compares actual routing functions with the [pre-optimization implementation](../../tests/fixtures/edge-routing-baseline.js), retained verbatim from `e09d7729b55e655f4e78ed22e99bb9344f146558` as a test oracle. It checks 178 paths as exact strings, including self edges, reciprocal edges, short/long vertical and horizontal routes, nested groups, context nodes, reordered pairs, empty graphs, and repeated references to the same pair object. Pair serialization must remain unchanged. The same-reference case preserves the original `indexOf` first-occurrence behavior.

The [browser comparison](../../scripts/compare-html-routing.cjs) then compares generated baseline and candidate HTML on catalog and real GlassDB. The baseline page replaces only the embedded explorer script with the exact integration-base version. The emitter, model and template are unchanged in this item, so both pages receive identical snapshot data and controls. It checks complete SVG markup, including exact path strings, order and widths; legend markup; bounds and camera; selection; all pair/link evidence; and internal/unresolved observations. It also exercises real keyboard expansion and arrow inspection after manually zooming. These are rendered product results, not mocked paths.

All six catalog steps and eleven GlassDB steps passed, including an empty view followed by restoration, focused/expanded/filtered selections, and the dense view's 395 nodes and 1,397 arrows. No page errors occurred. Existing Rust tests and all 25 browser/CLI projection-conformance scenarios also passed. This does not establish cross-browser pixel equivalence or improve the underlying readability constraints.

## Timing evidence

Measured 2026-09-07 on the same GlassDB revision as the original baseline: `8a3ff3695c0b094d5421329d07a8e94fe467c2f6`. The analyzer baseline is `e09d7729b55e655f4e78ed22e99bb9344f146558`; production changes in this experiment are confined to routing. [GlassDB raw samples](edge-routing/glassdb-routes.json) and [catalog raw samples](edge-routing/catalog-routes.json) record page/script hashes, selections, and exact-equivalence outcomes.

Chrome 152.0.7977.82 ran headless at 1600 × 1050 on an Intel Core Ultra 9 185H; Node was 24.8.0. Each scenario uses three warmups and 15 measured samples per page, alternating which page runs first. Routing timing excludes layout, but includes construction of the new index and every path string. Full-render timing is a separate synchronous `render()` call, with two animation-frame callbacks before the next trial; it is not click-to-paint latency. There are no brittle timing assertions. Other backlog work was active; CPU frequency, garbage collection and scheduling were uncontrolled. The two pages share a browser process, so absolute numbers should not be compared directly with the single-page measurements in the earlier report.

| GlassDB selection | Arrows | Old route ms | Indexed route ms | Old render ms | Indexed render ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| workspace | 27 | 0.1 | 0.0 | 11.7 | 12.6 |
| storage-library | 120 | 0.4 | 0.1 | 14.5 | 14.4 |
| storage-modules | 215 | 1.1 | 0.1 | 17.7 | 17.5 |
| two-libraries | 352 | 3.0 | 0.3 | 22.0 | 19.5 |
| dense-two-libraries | 1397 | 38.3 | 0.8 | 87.1 | 57.8 |
| focus-expanded | 169 | 0.4 | 0.1 | 16.2 | 15.1 |
| filtered | 19 | 0.0 | 0.0 | 36.9 | 35.3 |

A displayed 0.0 ms is timer/rounding resolution, not zero work. The dense route median is about 48× lower and its full-render median about 34% lower in this run. Exact output checks support behavioral equivalence; timings support this optimization's benefit on the measured selection, not a general frame-rate guarantee. Projection, DOM work and crowded layout remain separate concerns. No navigation choice, source-evidence reduction, or new feature acceptance is involved in this internal optimization.

## Reproduce

From this item revision (or the integrated checkout containing it):

```sh
cargo build --offline --target-dir /tmp/overarcher-build-b04c
node tests/edge_routing.mjs
node tests/projection_conformance.mjs /tmp/overarcher-build-b04c/debug/overarcher
python3 - <<'PYTHON'
from pathlib import Path
import subprocess
out = Path('/tmp/overarcher-b04c-artifacts')
out.mkdir(parents=True, exist_ok=True)
baseline = subprocess.check_output(['git', 'show',
    'e09d7729b55e655f4e78ed22e99bb9344f146558:src/html_explorer.js'], text=True)
candidate = Path('src/html_explorer.js').read_text()
for name, project in [('catalog', str(Path('fixtures/catalog').resolve())),
                      ('glassdb', '/home/mbrt/priv/glassdb-rs')]:
    html = subprocess.check_output(['/tmp/overarcher-build-b04c/debug/overarcher',
        project, '--format', 'html'], text=True)
    assert html.count(candidate) == 1
    (out / (name + '-candidate.html')).write_text(html)
    (out / (name + '-baseline.html')).write_text(html.replace(candidate, baseline))
PYTHON
node scripts/compare-html-routing.cjs \
  /tmp/overarcher-b04c-artifacts/glassdb-baseline.html \
  /tmp/overarcher-b04c-artifacts/glassdb-candidate.html \
  /tmp/overarcher-b04c-artifacts/glassdb-routes.json \
  /home/mbrt/.cache/uv/archive-v0/7uFqsjwMKmd5LsArqANg9/lib/python3.13/site-packages/playwright/driver/package \
  /opt/google/chrome/chrome
```

Replace `glassdb` with `catalog` in the three artifact arguments for the catalog comparison. The final two arguments locate this machine's existing Playwright package and Chrome; substitute installed locations elsewhere. The comparison uses local files and blocks non-file page requests. Chrome is launched without its sandbox, as in the existing HTML benchmark; this environment required tool sandbox escalation for browser and Node child-process checks.

The existing [HTML benchmark](../../scripts/benchmark-html.cjs) still accepts both old and optimized snapshots. Its isolated route batch now constructs the index once per batch when the page exposes it and passes the indexed slots to `edgePath`. Thus the indexed setup cost is included, and historical four-argument pages remain callable. The complete nine-scenario benchmark was exercised on the candidate; its extra generated screenshots/exports remain under `/tmp/overarcher-b04c-artifacts/full-benchmark` and can be regenerated.
