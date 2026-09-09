#!/usr/bin/env node
// Historical GlassDB baseline harness, not compatible with the current explorer UI.
// See docs/research/html-performance.md for pinned source/input reproduction.
// Usage: node scripts/benchmark-html.cjs HTML OUTPUT_DIR PLAYWRIGHT_PACKAGE CHROME
const fs = require('node:fs');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const {gzipSync} = require('node:zlib');
const {createHash} = require('node:crypto');
const os = require('node:os');
const assert = require('node:assert/strict');

const [htmlPath, outputPath, playwrightPackage, chromePath] = process.argv.slice(2);
if (!htmlPath || !outputPath || !playwrightPackage || !chromePath) {
  console.error('Usage: node scripts/benchmark-html.cjs HTML OUTPUT_DIR PLAYWRIGHT_PACKAGE CHROME');
  process.exit(2);
}
const {chromium} = require(path.resolve(playwrightPackage));
const output = path.resolve(outputPath);
fs.mkdirSync(output, {recursive: true});
const html = fs.readFileSync(htmlPath);
const embedded = html.toString().match(/<script id="snapshot" type="application\/json">([\s\S]*?)<\/script>/)?.[1];
assert.ok(embedded, 'expected generated snapshot script');
const payload = JSON.parse(embedded), snapshot = payload.snapshot;
const bytes = value => Buffer.byteLength(JSON.stringify(value));
const byName = name => {
  const matches = Object.values(snapshot.elements).filter(e => e.name === name);
  assert.equal(matches.length, 1, `scenario selector ${name} must be unique`);
  return matches[0].id;
};
const storage = byName('glassdb_storage'), trans = byName('glassdb_trans');
const nodeStore = byName('node_store'), treeRouter = byName('tree_router');
const scenarios = [
  {name: '01-workspace', scope: 'workspace', expanded: [], patterns: []},
  {name: '02-storage-package', scope: 'workspace', expanded: ['package:glassdb-storage'], patterns: []},
  {name: '03-storage-library', scope: 'workspace', expanded: [storage], patterns: []},
  {name: '04-storage-modules', scope: 'workspace', expanded: [nodeStore, treeRouter], patterns: []},
  {name: '05-two-libraries', scope: 'workspace', expanded: [storage, trans], patterns: []},
  {name: '06-dense-two-libraries', scope: 'workspace', expanded: Object.values(snapshot.elements)
    .filter(e => [storage, trans].includes(e.parent) && e.kind === 'module').map(e => e.id), patterns: []},
  {name: '07-focused-storage', scope: storage, expanded: [], patterns: []},
  {name: '08-focused-modules', scope: storage, expanded: [nodeStore, treeRouter], patterns: []},
  {name: '09-workspace-filtered', scope: 'workspace', expanded: [], patterns: ['glassdb-bench-*']},
];
const report = {
  environment: {timestamp: new Date().toISOString(), node: process.version, platform: `${os.platform()} ${os.release()}`,
    benchmark_sha256: createHash('sha256').update(fs.readFileSync(__filename)).digest('hex'),
    cpu: os.cpus()[0].model, logical_cpus: os.cpus().length, viewport: {width: 1600, height: 1050}, samples: 15, warmups: 3},
  input: {project: payload.project, sha256: createHash('sha256').update(html).digest('hex'),
    html_bytes: html.length, gzip_html_bytes: gzipSync(html, {level: 9}).length,
    embedded_json_bytes: Buffer.byteLength(embedded), elements_bytes: bytes(snapshot.elements),
    observations_bytes: bytes(snapshot.uses), observation_source_fields_bytes: snapshot.uses.reduce((n, use) => n + bytes(use.source), 0),
    limitations_bytes: bytes(snapshot.limitations), elements: Object.keys(snapshot.elements).length,
    observations: snapshot.uses.length, unresolved_observations: snapshot.uses.filter(use => !use.to).length,
    limitations: snapshot.limitations.length},
  scenarios: [],
};

(async () => {
  const browser = await chromium.launch({executablePath: chromePath, headless: true, args: ['--no-sandbox'], chromiumSandbox: false});
  try {
    report.environment.browser = browser.version();
    const page = await browser.newPage({viewport: report.environment.viewport, deviceScaleFactor: 1});
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.route('**/*', route => route.request().url().startsWith('file:') ? route.continue() : route.abort());
    await page.goto(pathToFileURL(path.resolve(htmlPath)).href);
    await page.waitForFunction(() => document.querySelectorAll('.node').length > 0);
    report.initial_load = await page.evaluate(() => {
      const navigation = performance.getEntriesByType('navigation')[0];
      return {dom_content_loaded_ms: navigation.domContentLoadedEventEnd, load_ms: navigation.loadEventEnd,
        heap_used_bytes: performance.memory?.usedJSHeapSize};
    });
    // These are warmed standalone timings, not additive phases of a single render.
    report.payload_cost = await page.evaluate(() => {
      const raw = document.getElementById('snapshot').textContent;
      const measure = action => {
        for (let i = 0; i < 3; i++) action();
        const samples = [];
        for (let i = 0; i < 15; i++) { const start = performance.now(); action(); samples.push(performance.now() - start); }
        return samples;
      };
      return {parse_samples_ms: measure(() => JSON.parse(raw)), index_samples_ms: measure(() => OverarcherModel.index(payload.snapshot))};
    });
    for (const scenario of scenarios) {
      const result = await page.evaluate(async scenario => {
        state = {scope: scenario.scope, expanded: new Set(scenario.expanded), patterns: scenario.patterns};
        selection = null;
        document.getElementById('filters').value = state.patterns.join('\n');
        render();
        const nextFrames = () => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        await nextFrames();
        const measure = action => {
          for (let i = 0; i < 3; i++) action();
          const samples = [];
          for (let i = 0; i < 15; i++) { const start = performance.now(); action(); samples.push(performance.now() - start); }
          return samples;
        };
        const projection = measure(() => OverarcherModel.project(model, state));
        const arrangement = measure(() => layout());
        const arranged = layout();
        const route = measure(() => {
          // Include index construction; old snapshots still use the original four-argument route.
          const routes = typeof indexEdgeRoutes === 'function' ? indexEdgeRoutes(view.pairs) : null;
          for (const [i, pair] of view.pairs.entries()) {
            const from = arranged.positions.get(pair.from), to = arranged.positions.get(pair.to);
            if (from && to) edgePath(from, to, pair, i, routes?.get(pair));
          }
        });
        const redraw = measure(() => draw());
        const synchronous = [], twoFrame = [];
        for (let i = -3; i < 15; i++) {
          const start = performance.now(); render(); const rendered = performance.now();
          await nextFrames();
          if (i >= 0) { synchronous.push(rendered - start); twoFrame.push(performance.now() - start); }
        }
        const graph = document.getElementById('graph'), scale = graph.getScreenCTM().a;
        const topLevel = [...graph.querySelectorAll('.node')].filter(node => elements[node.dataset.node]?.parent === 'workspace').map(node => {
          const rect = node.firstElementChild.getBoundingClientRect();
          return {id: node.dataset.node, center: {x: rect.x + rect.width / 2, y: rect.y + rect.height / 2},
            model: {x: arranged.positions.get(node.dataset.node).x, y: arranged.positions.get(node.dataset.node).y}};
        });
        // Evidence partition checks cover full-workspace views; focused views intentionally omit unrelated uses.
        const accounted = new Set([...view.hidden, ...view.unresolved, ...view.links.flatMap(link => link.evidence)]);
        const sameSnapshot = payload.snapshot.uses.length;
        return {scenario, components: view.visible.size, rendered_nodes: graph.querySelectorAll('.node').length,
          relationships: view.pairs.length, expanded: view.expanded.size, hidden: view.hidden.length,
          unresolved: view.unresolved.length, removed_observations: view.removedObservations,
          accounted_observations: accounted.size, snapshot_observations: sameSnapshot,
          svg_elements: graph.querySelectorAll('*').length, bounds: {...bounds},
          graph_css_pixels: {width: graph.clientWidth, height: graph.clientHeight}, fit_scale: scale,
          label_css_pixels: 16 * scale, top_level_positions: topLevel,
          timings: {project_ms: projection, layout_ms: arrangement, route_batch_ms: route, draw_ms: redraw,
            render_sync_ms: synchronous, render_plus_two_animation_frames_ms: twoFrame}};
      }, scenario);
      if (scenario.scope === 'workspace') assert.equal(result.accounted_observations + result.removed_observations,
        snapshot.uses.length, 'full-workspace observation partition preserves every observation');
      assert.equal(result.snapshot_observations, snapshot.uses.length, 'snapshot evidence remains embedded');
      await page.screenshot({path: path.join(output, `${scenario.name}.png`), fullPage: true});
      report.scenarios.push(result);
      console.log(`${scenario.name}: ${result.components} components, ${result.relationships} edges, labels ${result.label_css_pixels.toFixed(2)}px`);
    }
    // Exercise the real node event handler and show whether expansion retains a manually zoomed camera.
    report.expansion_interaction = await page.evaluate(() => {
      state = initialState(); state.patterns = []; state.expanded.clear(); selection = null; render();
      zoom(.5);
      const before = {...camera};
      document.querySelector('[data-node="package:glassdb-storage"]').dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter', bubbles: true}));
      return {before, after: {...camera}, storage_expanded: view.expanded.has('package:glassdb-storage')};
    });
    assert.ok(report.expansion_interaction.storage_expanded);
    // Keep one export and the actual source-location inspector as reviewable evidence.
    await page.evaluate(storage => { state = {scope: storage, expanded: new Set(), patterns: []}; render(); }, storage);
    await page.locator('.relationship').first().press('Enter');
    report.inspector = {evidence_rows: await page.locator('#inspector .evidence').count(), text: await page.locator('#inspector').innerText()};
    assert.ok(report.inspector.evidence_rows > 0, 'arrow inspector shows source evidence');
    const downloadPromise = page.waitForEvent('download');
    await page.locator('#export').click();
    const download = await downloadPromise;
    await download.saveAs(path.join(output, 'focused-storage-view.json'));
    const exported = JSON.parse(fs.readFileSync(path.join(output, 'focused-storage-view.json')));
    assert.ok(Object.values(exported.evidence).every(use => use.source?.file && Number.isInteger(use.source.line)), 'export retains source locations');
    report.export = {evidence: Object.keys(exported.evidence).length, relationships: exported.relationships.length,
      bytes: fs.statSync(path.join(output, 'focused-storage-view.json')).size};
    await page.setViewportSize({width: 900, height: 800});
    for (const scenario of [scenarios[0], scenarios[5], scenarios[6]]) {
      const metrics = await page.evaluate(scenario => {
        state = {scope: scenario.scope, expanded: new Set(scenario.expanded), patterns: scenario.patterns};
        document.getElementById('filters').value = state.patterns.join('\n'); render();
        return {scenario: scenario.name, label_css_pixels: 16 * document.getElementById('graph').getScreenCTM().a,
          graph_css_pixels: {width: document.getElementById('graph').clientWidth, height: document.getElementById('graph').clientHeight}};
      }, scenario);
      (report.narrow_viewport ||= []).push(metrics);
      await page.screenshot({path: path.join(output, `${scenario.name}-900px.png`), fullPage: true});
    }
    assert.deepEqual(errors, [], 'no browser errors');
    report.browser_errors = errors;
    fs.writeFileSync(path.join(output, 'metrics.json'), JSON.stringify(report, null, 2) + '\n');
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
