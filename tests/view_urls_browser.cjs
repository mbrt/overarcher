// Exercise saved views through real browser interactions and the actual local server.
const assert = require('node:assert/strict');
const {spawn, execFileSync} = require('node:child_process');
const {accessSync, constants, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync} = require('node:fs');
const {tmpdir} = require('node:os');
const {delimiter, join, resolve} = require('node:path');
const {pathToFileURL} = require('node:url');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

assert.ok(process.argv[2], 'Usage: node tests/view_urls_browser.cjs PATH_TO_BINARY [PATH_TO_DEMO]');
const root = resolve(__dirname, '..'), binary = resolve(process.argv[2]);
const base = 'dep_demo:lib:dep_demo', scope = base + '::search';
const query = scope + '::Query', storage = base + '::storage', consumer = base + '::consumer';
const node = id => `[data-node="${id}"]`, remove = id => `[data-remove-node="${id}"]`;
const viewArgs = ['--level', base, '--focus', 'search', '--context', 'both'];

function executable(name) {
  for (const directory of (process.env.PATH || '').split(delimiter)) {
    const candidate = resolve(directory, name);
    try { accessSync(candidate, constants.X_OK); return candidate; } catch {}
  }
  throw new Error(`Required executable is not on PATH: ${name}`);
}

function startServer(environment) {
  const child = spawn(binary, ['docs/examples/explorer/fixture', ...viewArgs, '--serve'], {
    cwd: root, env: environment, detached: true, stdio: ['ignore', 'pipe', 'pipe'],
  });
  let stdout = '', stderr = '';
  child.stderr.on('data', chunk => { stderr += chunk; });
  const ready = new Promise((resolveReady, reject) => {
    const timer = setTimeout(() => reject(new Error(`Server startup timed out.\n${stdout}\n${stderr}`)), 60000);
    const fail = error => { clearTimeout(timer); reject(error); };
    child.once('error', fail);
    child.once('exit', (code, signal) => fail(new Error(`Server exited (${code ?? signal}).\n${stderr}`)));
    child.stdout.on('data', chunk => {
      stdout += chunk;
      const match = stdout.match(/http:\/\/127\.0\.0\.1:\d+\/[^\s]*\//);
      if (match) { clearTimeout(timer); resolveReady(match[0]); }
    });
  });
  return {child, ready};
}

async function stopServer(child) {
  if (!child.pid || child.exitCode !== null || child.signalCode !== null) return;
  const stopped = new Promise(done => child.once('exit', done));
  const kill = signal => { try { process.kill(-child.pid, signal); } catch (error) { if (error.code !== 'ESRCH') throw error; } };
  kill('SIGTERM');
  const timer = setTimeout(() => kill('SIGKILL'), 2000);
  try { await stopped; } finally { clearTimeout(timer); }
}

// These observations are independent of the URL codec, including the rendered evidence and camera.
async function capture(page) {
  return page.evaluate(() => ({
    state: {scope: state.scope, expanded: [...state.expanded].sort(), patterns: [...state.patterns],
      kinds: state.kinds == null ? null : [...state.kinds].sort(), context: structuredClone(state.context),
      viewRemoved: [...state.viewRemoved].sort()},
    selection: structuredClone(selection), camera: {...camera}, viewBox: document.getElementById('graph').getAttribute('viewBox'),
    visible: [...view.visible].sort(), roots: [...view.roots],
    pairs: view.pairs.map(pair => ({from: pair.from, to: pair.to, kinds: pair.kinds, evidence: pair.evidence})),
    unresolved: [...view.unresolved], hidden: [...view.hidden],
    inspector: document.getElementById('inspector').textContent,
  }));
}

function assertGeneratedView(actual, expected, label) {
  const {camera: actualCamera, viewBox: actualBox, ...actualView} = actual;
  const {camera: expectedCamera, viewBox: expectedBox, ...expectedView} = expected;
  assert.deepEqual(actualView, expectedView, label);
  // Chrome can round a text bounding box differently when fitting the graph again.
  // Saved camera roundtrips elsewhere are exact; this comparison is only for fresh fits.
  for (const key of ['x', 'y', 'width', 'height']) {
    assert.ok(Math.abs(actualCamera[key] - expectedCamera[key]) < .1, `${label}: fitted camera ${key}`);
  }
  assert.deepEqual(actualBox.split(' ').map(Number), Object.values(actualCamera));
  assert.ok(expectedBox);
}

async function activate(page, selector) {
  await page.locator(selector).focus();
  await page.keyboard.press('Enter');
}

async function panAndZoom(page) {
  const before = await page.evaluate(() => JSON.stringify(camera));
  await page.locator('#graph').scrollIntoViewIfNeeded();
  const rect = await page.locator('#graph').boundingBox();
  await page.mouse.move(rect.x + rect.width * .48, rect.y + rect.height * .48);
  await page.mouse.wheel(0, -160);
  await page.waitForFunction(previous => JSON.stringify(camera) !== previous, before);
  const zoomed = await page.evaluate(() => JSON.stringify(camera));
  await page.mouse.move(rect.x + rect.width * .5, rect.y + rect.height * .5);
  await page.mouse.down();
  await page.mouse.move(rect.x + rect.width * .6, rect.y + rect.height * .6, {steps: 8});
  await page.mouse.up();
  assert.notEqual(await page.evaluate(() => JSON.stringify(camera)), zoomed, 'A real drag pans the camera');
}

async function wheelBurst(page, events = 24) {
  await page.locator('#graph').hover();
  for (let index = 0; index < events; index++) {
    const before = await page.evaluate(() => JSON.stringify(camera));
    await page.mouse.wheel(0, index % 2 ? 12 : -9);
    await page.waitForFunction(previous => JSON.stringify(camera) !== previous, before);
  }
}

async function assertSavedCamera(page, label) {
  const current = await page.evaluate(() => ({hash: location.hash, camera: {...camera}}));
  const encoded = current.hash.slice(1).split('&').find(part => part.startsWith('overarcher=')).slice('overarcher='.length);
  const saved = JSON.parse(Buffer.from(encoded, 'base64url').toString('utf8'));
  assert.deepEqual(saved.camera, current.camera, label);
}

(async () => {
  const scratch = realpathSync(mkdtempSync(join(tmpdir(), 'overarcher-view-urls-')));
  let browser, server;
  const errors = [];
  try {
    const emit = extra => execFileSync(binary, ['docs/examples/explorer/fixture', ...viewArgs, ...extra, '--format', 'html'], {cwd: root});
    const report = join(scratch, 'report.html'), defaultsReport = join(scratch, 'defaults.html');
    writeFileSync(report, emit([]));
    writeFileSync(defaultsReport, emit(['--exclude', 'storage', '--remove', 'Query', '--kinds', 'struct']));
    const seed = pathToFileURL(report).href + '?review=keep#graph&custom=hello%20world';
    // Playwright otherwise disables the History API flooding limit used in ordinary Chrome.
    browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/opt/google/chrome/chrome', headless: true,
      args: ['--no-sandbox'], ignoreDefaultArgs: ['--disable-ipc-flooding-protection']});
    async function newPage(width = 1600) {
      const page = await browser.newPage({viewport: {width, height: 1000}});
      page.setDefaultTimeout(10000);
      page.on('pageerror', error => errors.push(error.message));
      return page;
    }
    async function roundTrip(page, label, copyWidth = null) {
      const expected = await capture(page), savedUrl = page.url(), historyLength = await page.evaluate(() => history.length);
      assert.match(new URL(savedUrl).hash, /(?:#|&)overarcher=/, `${label}: the view is already in the URL before reload`);
      await page.reload();
      assert.deepEqual(await capture(page), expected, `${label}: reload restores state, context, selection, evidence and camera`);
      assert.equal(await page.evaluate(() => history.length), historyLength, `${label}: reload adds no history entry`);
      assert.equal(await page.locator('#undo').isDisabled(), true, `${label}: reload starts a new Undo history`);
      assert.equal(await page.locator('#view-url-status').isVisible(), false, `${label}: own saved state is valid`);
      if (copyWidth !== null) {
        const copied = await newPage(copyWidth);
        await copied.goto(savedUrl);
        assert.deepEqual(await capture(copied), expected, `${label}: a copied URL restores the same view in a new tab`);
        await copied.close();
      }
      return expected;
    }

    for (const width of [1600, 390]) {
      const page = await newPage(width);
      await page.goto(seed);
      const initial = await capture(page), historyLength = await page.evaluate(() => history.length);
      assert.equal(page.url(), seed, 'Loading a report without saved state keeps its original URL');
      assert.equal(initial.state.scope, scope);
      assert.equal(initial.state.kinds, null);
      assert.deepEqual(initial.state.context.open, ['incoming', 'outgoing']);

      await activate(page, remove(storage));
      assert.deepEqual((await capture(page)).state.viewRemoved, [storage]);
      await roundTrip(page, 'Component removal');
      await page.locator('#restore-removed').click();
      await roundTrip(page, 'Restore removed');

      await activate(page, node(storage));
      await activate(page, node(query));
      await activate(page, remove(consumer));
      await page.locator('#struct-kinds').click();
      assert.deepEqual((await capture(page)).state.kinds, ['struct']);
      await roundTrip(page, 'Expanded external contents and struct filter');
      await page.locator('#kinds input[value="struct"]').uncheck();
      assert.deepEqual((await capture(page)).state.kinds, []);
      await roundTrip(page, 'Empty kind filter is hierarchy only');
      await page.locator('#all-kinds').click();
      assert.equal((await capture(page)).state.kinds, null);
      await roundTrip(page, 'All kinds differs from an empty filter');

      await page.locator('#reset').click();
      await activate(page, node(query));
      await activate(page, node(query + '::store'));
      assert.deepEqual((await capture(page)).selection, {node: query + '::store'});
      await roundTrip(page, 'Leaf selection without a diagram change');
      await page.locator('#collapse').click();
      assert.equal(await page.locator(node(query + '::store')).count(), 0);
      assert.equal(await page.locator('#inspector h2').textContent(), 'store');
      await roundTrip(page, 'Selected allowed component remains inspected after collapse');

      await page.locator('#reset').click();
      await activate(page, node('@incoming'));
      await roundTrip(page, 'Context selection and collapse');
      await page.locator('#inspector button.result').first().click();
      assert.ok((await capture(page)).selection.edge);
      await roundTrip(page, 'Relationship selected from a context inspector');

      await page.locator('#reset').click();
      await activate(page, node(query));
      await page.locator('#inspector button.result').first().click();
      await roundTrip(page, 'Relationship selected from a component inspector');
      await page.locator('#coverage button').click();
      assert.deepEqual((await capture(page)).selection, {unresolved: true});
      await roundTrip(page, 'Unresolved observations inspector');

      await page.locator('#reset').click();
      await activate(page, `.relationship[data-from="${query}"][data-to="${storage}"]`);
      await panAndZoom(page);
      const selected = await capture(page);
      await activate(page, remove(storage));
      await page.locator('#undo').click();
      assert.deepEqual(await capture(page), selected, 'Undo restores the selected arrow and the camera before removal');
      await roundTrip(page, 'Undo with pan and zoom', width === 1600 ? 390 : 1600);
      // Wheel gestures finish after a short idle period, without requiring a pointerup.
      await page.locator('#graph').hover();
      const beforeWheel = await page.evaluate(() => JSON.stringify(camera));
      await page.mouse.wheel(0, 110);
      await page.waitForFunction(previous => JSON.stringify(camera) !== previous, beforeWheel);
      await page.waitForTimeout(180);
      await roundTrip(page, 'Wheel gesture followed by reload');
      await page.locator('#zoom-in').click();
      await roundTrip(page, 'Zoom button');
      await page.locator('#fit').click();
      await roundTrip(page, 'Fit button');

      await page.locator('#reset').click();
      await activate(page, remove(storage));
      await page.locator('#search').fill('storage::Store');
      await page.locator('#search-results button').filter({has: page.locator('small', {hasText: storage + '::Store'})}).first().click();
      assert.equal((await capture(page)).state.scope, storage);
      assert.deepEqual((await capture(page)).state.viewRemoved, []);
      assert.equal(await page.locator('#search').inputValue(), '');
      await roundTrip(page, 'Search restores a removed component and captures its neighborhood');
      await page.locator('#inspector').getByRole('button', {name: 'Focus here', exact: true}).click();
      assert.equal((await capture(page)).state.scope, storage + '::Store');
      await activate(page, node('@outgoing'));
      await roundTrip(page, 'Focus and reveal a newly captured context');

      await page.locator('#reset').click();
      assertGeneratedView(await capture(page), initial, 'Reset returns to the generated initial view');
      await roundTrip(page, 'Reset');
      assert.equal(await page.evaluate(() => history.length), historyLength, 'Diagram interactions and reloads never grow browser history');
      const finalUrl = new URL(page.url());
      assert.equal(finalUrl.search, '?review=keep');
      assert.ok(finalUrl.hash.startsWith('#graph&custom=hello%20world&'), 'Unrelated fragment fields retain their spelling');
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
      await page.close();

      const defaults = await newPage(width);
      await defaults.goto(pathToFileURL(defaultsReport).href);
      const cliInitial = await capture(defaults);
      assert.deepEqual(cliInitial.state.patterns, ['storage']);
      assert.deepEqual(cliInitial.state.viewRemoved, [query]);
      assert.deepEqual(cliInitial.state.kinds, ['struct']);
      assert.equal(new URL(defaults.url()).hash, '');
      await defaults.reload();
      assert.deepEqual(await capture(defaults), cliInitial, 'Bare URL retains CLI exclusions, removals, kinds, scope and context');
      await defaults.locator('#restore-excluded').click();
      await roundTrip(defaults, 'Restore CLI exclusions');
      await defaults.locator('#restore-removed').click();
      await defaults.locator('#all-kinds').click();
      await roundTrip(defaults, 'Override CLI removals and kinds');
      await defaults.locator('#reset').click();
      assertGeneratedView(await capture(defaults), cliInitial, 'Reset restores nondefault generated state');
      await roundTrip(defaults, 'Reset to CLI defaults');
      await defaults.close();
    }

    const gestures = await newPage();
    await gestures.goto(seed);
    await activate(gestures, `.relationship[data-from="${query}"][data-to="${storage}"]`);
    await gestures.locator('#graph').scrollIntoViewIfNeeded();
    const rect = await gestures.locator('#graph').boundingBox();
    await gestures.mouse.move(rect.x + rect.width * .4, rect.y + rect.height * .4);
    await gestures.mouse.down();
    const beforeDrag = await gestures.evaluate(() => JSON.stringify(camera));
    // 360 real pointer moves over animation frames exceed Chrome's historical
    // 200 updates / 10 seconds ceiling if every frame calls replaceState.
    for (let frame = 0; frame < 360; frame++) {
      await gestures.evaluate(() => new Promise(requestAnimationFrame));
      await gestures.mouse.move(rect.x + rect.width * (.4 + .2 * (frame + 1) / 360),
        rect.y + rect.height * (.4 + .1 * (frame + 1) / 360));
    }
    await gestures.mouse.up();
    assert.notEqual(await gestures.evaluate(() => JSON.stringify(camera)), beforeDrag);
    await assertSavedCamera(gestures, 'A sustained drag saves its final camera on pointerup with browser rate limits enabled');
    await roundTrip(gestures, 'Sustained drag followed immediately by reload');

    await wheelBurst(gestures);
    await gestures.waitForTimeout(180);
    await assertSavedCamera(gestures, 'Wheel burst saves its final camera when the gesture becomes idle');
    await roundTrip(gestures, 'Wheel burst followed by reload');

    const resizedFrames = await gestures.evaluate(async () => {
      const graph = document.getElementById('graph');
      let previous = JSON.stringify(camera), changed = 0;
      for (let frame = 0; frame < 360; frame++) {
        await new Promise(requestAnimationFrame);
        graph.style.width = `${700 + frame}px`;
        window.dispatchEvent(new Event('resize'));
        const current = JSON.stringify(camera);
        if (current !== previous) changed++;
        previous = current;
      }
      graph.style.width = '';
      window.dispatchEvent(new Event('resize'));
      return changed;
    });
    assert.equal(resizedFrames, 360, 'Each resize frame fits a different graph size');
    await gestures.waitForTimeout(180);
    await assertSavedCamera(gestures, 'Sustained resize saves its final fitted camera without exhausting browser history updates');
    await roundTrip(gestures, 'Sustained resize followed by reload');

    for (const shortcut of ['Control+l', 'Control+r', 'F5']) {
      // A second wheel event leaves a pending camera inside the coalescing window.
      await wheelBurst(gestures, 2);
      // Prevent headless Chrome's shortcut default, but let the application's normal
      // key handler run; page.reload below checks the flushed URL independently.
      await gestures.evaluate(() => {
        const preventNavigation = event => {
          if (!['l', 'r', 'F5'].includes(event.key)) return;
          event.preventDefault(); window.removeEventListener('keydown', preventNavigation);
        };
        window.addEventListener('keydown', preventNavigation);
      });
      await gestures.keyboard.press(shortcut);
      await assertSavedCamera(gestures, `${shortcut} saves the camera before browser navigation or URL copying`);
      await roundTrip(gestures, `${shortcut} navigation intent`);
    }
    // Chromium may silently ignore replaceState after throttling, without throwing.
    await gestures.evaluate(() => {
      window.realReplaceState = history.replaceState;
      history.replaceState = () => {};
    });
    await gestures.locator('#zoom-in').click();
    assert.equal(await gestures.locator('#view-url-status').isVisible(), true, 'A silently ignored save produces visible feedback');
    assert.match(await gestures.locator('#view-url-status').textContent(), /could not be saved/i);
    await gestures.evaluate(() => { history.replaceState = window.realReplaceState; delete window.realReplaceState; });
    await gestures.waitForFunction(() => document.getElementById('view-url-status').hidden);
    await assertSavedCamera(gestures, 'A throttled save retries the latest camera and clears its warning');
    await roundTrip(gestures, 'Recovery from a silently ignored history write');
    await gestures.close();

    const navigating = await newPage();
    await navigating.goto(seed);
    const navigationInitial = await capture(navigating);
    await activate(navigating, `.relationship[data-from="${query}"][data-to="${storage}"]`);
    await panAndZoom(navigating);
    const navigationSelected = await capture(navigating), chosenHash = new URL(navigating.url()).hash;
    await navigating.evaluate(() => { location.hash = '#graph&custom=hello%20world'; });
    await navigating.waitForFunction(() => selection === null);
    assertGeneratedView(await capture(navigating), navigationInitial, 'Removing saved state in a same-document navigation restores generated defaults');
    await navigating.evaluate(hash => { location.hash = hash; }, chosenHash);
    await navigating.waitForFunction(() => Boolean(selection?.edge));
    assert.deepEqual(await capture(navigating), navigationSelected, 'Same-document navigation to a saved fragment restores the chosen view');
    await navigating.close();

    const invalid = await newPage();
    await invalid.goto(seed);
    const initial = await capture(invalid);
    await activate(invalid, `.relationship[data-from="${query}"][data-to="${storage}"]`);
    const validField = new URL(invalid.url()).hash.slice(1).split('&').find(part => part.startsWith('overarcher=')).slice('overarcher='.length);
    const valid = JSON.parse(Buffer.from(validField, 'base64url').toString('utf8'));
    const malformed = ['%ZZ', 'not-valid-base64!', Buffer.from('{').toString('base64url')];
    for (const alter of [
      saved => { saved.version = 99; },
      saved => { saved.snapshot = 'different-snapshot'; },
      saved => { saved.state.scope = 'constructor'; },
      saved => { saved.state.expanded.push('missing-component'); },
      saved => { saved.state.patterns = [12]; },
      saved => { saved.state.kinds = ['missing-kind']; },
      saved => { saved.state.context.open = ['sideways']; },
      saved => { saved.state.context.scope = storage; },
      saved => { saved.selection = {edge: 'missing-relationship'}; },
      saved => { saved.selection = {node: 'constructor'}; },
      saved => { saved.selection = {node: query, unresolved: true}; },
      saved => { saved.camera.width = 0; },
      saved => { saved.camera.x = null; },
      saved => { saved.camera = {x: 0, y: 0, width: 1e39, height: 1e39}; },
      saved => { saved.camera = {x: 0, y: 0, width: 1e-50, height: 1e-50}; },
      saved => { saved.camera.x = -1e39; },
    ]) {
      const saved = structuredClone(valid); alter(saved);
      malformed.push(Buffer.from(JSON.stringify(saved)).toString('base64url'));
    }
    for (const [index, encoded] of malformed.entries()) {
      await invalid.goto(seed + '&overarcher=' + encoded);
      assertGeneratedView(await capture(invalid), initial, `Invalid saved state ${index}: all-or-nothing fallback to generated defaults`);
      assert.equal(await invalid.locator('#view-url-status').isVisible(), true);
      assert.match(await invalid.locator('#view-url-status').textContent(), /Could not restore.*generated initial view/i);
      assert.equal(await invalid.evaluate(() => {
        const {x, y, width, height} = document.getElementById('graph').viewBox.baseVal;
        return [x, y, width, height].every(Number.isFinite) && width > 0 && height > 0;
      }), true, `Invalid saved state ${index}: SVG's actual float32 camera remains valid`);
    }
    await invalid.close();

    if (process.argv[3]) {
      const demo = await newPage();
      await demo.goto(pathToFileURL(resolve(process.argv[3])).href);
      await activate(demo, `.relationship[data-from="${query}"][data-to="${storage}"]`);
      await demo.locator('#zoom-in').click();
      const demoView = await capture(demo), demoUrl = demo.url();
      await demo.getByRole('link', {name: 'Go to the live diagram ↓', exact: true}).click();
      assert.equal(demo.url(), demoUrl, 'The annotated demo jump link preserves saved state');
      assert.deepEqual(await capture(demo), demoView);
      await roundTrip(demo, 'Annotated acceptance demo', 390);
      await demo.close();
    }

    // A fragment must leave the real HTTP route and source authorization untouched.
    const bin = join(scratch, 'bin'), editorLog = join(scratch, 'editors.jsonl');
    mkdirSync(bin); writeFileSync(editorLog, '');
    for (const name of ['cargo', 'rustc', 'rustup']) symlinkSync(executable(name), join(bin, name));
    const fakeEditor = `#!${process.execPath}\nrequire('node:fs').appendFileSync(process.env.OVERARCHER_EDITOR_LOG, JSON.stringify(process.argv.slice(2)) + '\\n');\n`;
    for (const name of ['zed', 'code']) writeFileSync(join(bin, name), fakeEditor, {mode: 0o755});
    server = startServer({...process.env, PATH: bin, CARGO_TARGET_DIR: join(scratch, 'cargo-target'), OVERARCHER_EDITOR_LOG: editorLog});
    const servedUrl = await server.ready;
    for (const width of [1600, 390]) {
      const page = await newPage(width);
      const requests = [];
      page.on('request', request => requests.push(request.url()));
      await page.goto(servedUrl);
      const navigation = await page.evaluate(() => payload.source_navigation);
      await activate(page, `.relationship[data-from="${query}"][data-to="${storage}"]`);
      await panAndZoom(page);
      await roundTrip(page, 'Live report', width);
      assert.equal(new URL(page.url()).pathname, new URL(servedUrl).pathname);
      const encodedView = JSON.stringify(JSON.parse(Buffer.from(new URL(page.url()).hash.slice(1).split('&').find(part => part.startsWith('overarcher=')).slice('overarcher='.length), 'base64url').toString('utf8')));
      assert.ok(!encodedView.includes(navigation.token) && !encodedView.includes(navigation.endpoint), 'Editor launch credentials are absent from saved views');
      assert.ok(!requests.some(url => url.includes('#')), 'Saved state never changes the HTTP route');
      const beforeSource = await capture(page), beforeUrl = page.url();
      await page.locator('#source-editor').selectOption('vscode');
      const endpoint = new URL(navigation.endpoint, servedUrl).href;
      const responsePromise = page.waitForResponse(response => response.url() === endpoint && response.request().method() === 'POST');
      await page.locator('#inspector button.source-link').filter({hasText: 'src/search.rs:11'}).click();
      const response = await responsePromise;
      assert.equal(response.status(), 200);
      assert.equal(response.request().headers()['x-overarcher-token'], navigation.token);
      assert.equal((await response.json()).ok, true);
      const args = JSON.parse(readFileSync(editorLog, 'utf8').trim().split('\n').at(-1));
      const project = realpathSync(join(root, 'docs/examples/explorer/fixture'));
      assert.deepEqual(args, [project, '--goto', `${project}/src/search.rs:11:1`]);
      assert.deepEqual(await capture(page), beforeSource, 'Source opening preserves the restored view');
      assert.equal(page.url(), beforeUrl, 'Source opening and editor preference do not alter the saved view');
      await page.close();
    }
    assert.deepEqual(errors, [], 'No browser errors during view changes or malformed-state recovery');
    process.stdout.write('View URL browser checks passed: real UI state, captured contexts, selections, sustained pan/wheel/resize under browser rate limits, navigation-intent camera saves, Undo/Reset, CLI defaults, reload/new tabs, history and unrelated URL fields, malformed/float32 state, desktop/narrow layouts, and authenticated served source opening.\n');
  } finally {
    try { if (browser) await browser.close(); }
    finally { try { if (server) await stopServer(server.child); } finally { rmSync(scratch, {recursive: true, force: true}); } }
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
