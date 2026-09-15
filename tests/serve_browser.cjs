// Exercise the real local server and editor handoff without launching desktop applications.
const assert = require('node:assert/strict');
const {spawn, execFileSync} = require('node:child_process');
const {accessSync, constants, cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync} = require('node:fs');
const {tmpdir} = require('node:os');
const {delimiter, join, resolve} = require('node:path');
const {pathToFileURL} = require('node:url');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

assert.ok(process.argv[2], 'Usage: node tests/serve_browser.cjs PATH_TO_BINARY');
const root = resolve(__dirname, '..'), binary = resolve(process.argv[2]);
const base = 'dep_demo:lib:dep_demo', query = base + '::search::Query', storage = base + '::storage';
const viewArgs = ['--level', base, '--focus', 'search', '--context', 'both'];

function executable(name) {
  for (const directory of (process.env.PATH || '').split(delimiter)) {
    const candidate = resolve(directory, name);
    try { accessSync(candidate, constants.X_OK); return candidate; } catch {}
  }
  throw new Error(`Required executable is not on PATH: ${name}`);
}

function startServer(project, env) {
  const child = spawn(binary, [project, ...viewArgs, '--serve'], {cwd: root, env, detached: true, stdio: ['ignore', 'pipe', 'pipe']});
  let stdout = '', stderr = '';
  child.stderr.on('data', chunk => { stderr += chunk; });
  const ready = new Promise((resolveReady, reject) => {
    const timer = setTimeout(() => reject(new Error(`Server did not print its URL.\n${stdout}\n${stderr}`)), 60000);
    const fail = error => { clearTimeout(timer); reject(error); };
    child.once('error', fail);
    child.once('exit', (code, signal) => fail(new Error(`Server exited before startup (${code ?? signal}).\n${stderr}`)));
    child.stdout.on('data', chunk => {
      stdout += chunk;
      const match = stdout.match(/http:\/\/127\.0\.0\.1:\d+\/[^\s]*\//);
      if (match) { clearTimeout(timer); resolveReady(match[0]); }
    });
  });
  return {child, ready, diagnostics: () => stderr};
}

async function stopServer(child) {
  if (!child.pid || child.exitCode !== null || child.signalCode !== null) return;
  const stopped = new Promise(resolveStopped => child.once('exit', resolveStopped));
  const kill = signal => { try { process.kill(-child.pid, signal); } catch (error) { if (error.code !== 'ESRCH') throw error; } };
  kill('SIGTERM');
  const timer = setTimeout(() => kill('SIGKILL'), 2000);
  try { await stopped; } finally { clearTimeout(timer); }
}

(async () => {
  const scratch = realpathSync(mkdtempSync(join(tmpdir(), 'overarcher-serve-browser-')));
  let browser, server;
  try {
    const project = join(scratch, "project # ü & ' space"), bin = join(scratch, 'bin');
    const log = join(scratch, 'editor-arguments.jsonl'), modes = join(scratch, 'editor-modes.json');
    cpSync(join(root, 'docs/examples/explorer/fixture'), project, {recursive: true, filter: path => !/(?:^|\/)target(?:\/|$)/.test(path)});
    mkdirSync(bin);
    // The server sees only these shims. Removing fake code cannot fall through to a real editor.
    for (const name of ['cargo', 'rustc', 'rustup']) symlinkSync(executable(name), join(bin, name));
    writeFileSync(log, '');
    writeFileSync(modes, '{}');
    const fakeEditor = `#!${process.execPath}
const fs = require('node:fs');
const editor = require('node:path').basename(process.argv[1]);
fs.appendFileSync(process.env.OVERARCHER_EDITOR_LOG, JSON.stringify({editor, args: process.argv.slice(2)}) + '\\n');
const modes = JSON.parse(fs.readFileSync(process.env.OVERARCHER_EDITOR_MODES, 'utf8'));
if (modes[editor] === 'fail') { process.stderr.write('Simulated editor failure\\n'); process.exitCode = 7; }
`;
    const installEditor = name => writeFileSync(join(bin, name), fakeEditor, {mode: 0o755});
    installEditor('zed'); installEditor('code');
    const environment = {...process.env, PATH: bin, CARGO_TARGET_DIR: join(scratch, 'cargo-target'), OVERARCHER_EDITOR_LOG: log, OVERARCHER_EDITOR_MODES: modes};
    server = startServer(project, environment);
    const url = await server.ready;
    const launches = () => readFileSync(log, 'utf8').trim().split('\n').filter(Boolean).map(line => JSON.parse(line));
    browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/opt/google/chrome/chrome', headless: true, args: ['--no-sandbox']});

    for (const width of [1600, 390]) {
      const page = await browser.newPage({viewport: {width, height: 1000}}), errors = [];
      page.setDefaultTimeout(10000);
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(url);
      assert.equal(await page.locator('#source-status').getAttribute('role'), 'status');
      assert.equal(await page.evaluate(() => payload.source_root), project, 'The served report knows the actual project root');
      const navigation = await page.evaluate(() => payload.source_navigation);
      assert.ok(navigation.endpoint.startsWith('/'));
      assert.ok(navigation.token);
      const endpoint = new URL(navigation.endpoint, url).href;
      const viewState = () => page.evaluate(() => JSON.stringify({state, selection, camera, undoHistory}, (_, value) => value instanceof Set ? [...value] : value));
      const initial = await viewState();
      await page.locator('#source-editor').selectOption('vscode');
      assert.equal(await viewState(), initial, 'Changing editor preserves the initial diagram');
      const selectArrow = async () => {
        await page.locator(`.relationship[data-from="${query}"][data-to="${storage}"]`).focus();
        await page.keyboard.press('Enter');
      };
      await selectArrow();
      const source = line => page.locator('#inspector button.source-link').filter({hasText: `src/search.rs:${line}`});
      assert.equal(await source(6).count(), 1);
      assert.equal(await source(11).count(), 1);
      assert.equal(await page.locator('#inspector a.source-link').count(), 0, 'Served actions do not use external editor protocols');
      // Make preserving the camera observable after real zoom interaction, as well as preserving selection/history.
      const originalCamera = await page.evaluate(() => JSON.stringify(camera));
      await page.locator('#graph').hover();
      await page.mouse.wheel(0, -120);
      await page.waitForFunction(before => JSON.stringify(camera) !== before, originalCamera);
      const selected = await viewState();

      async function activate(editor, line, keyboard = false, expectedSuccess = true) {
        await page.locator('#source-editor').selectOption(editor);
        const beforeLaunches = launches().length;
        const responsePromise = page.waitForResponse(response => response.url() === endpoint && response.request().method() === 'POST');
        if (keyboard) { await source(line).focus(); await page.keyboard.press('Enter'); }
        else await source(line).click();
        const response = await responsePromise, request = response.request(), result = await response.json();
        assert.equal(request.headers()['content-type'], 'application/json');
        assert.equal(request.headers()['x-overarcher-token'], navigation.token);
        const body = request.postDataJSON();
        assert.deepEqual(Object.keys(body).sort(), ['editor', 'use']);
        assert.equal(body.editor, editor);
        assert.ok(Number.isInteger(body.use));
        const evidence = await page.evaluate(index => payload.snapshot.uses[index], body.use);
        assert.equal(evidence.source.file, 'src/search.rs');
        assert.equal(evidence.source.line, line, 'Request uses the original snapshot evidence identity');
        assert.equal(result.ok, expectedSuccess);
        if (expectedSuccess) {
          assert.equal(response.status(), 200);
          const recorded = launches();
          assert.equal(recorded.length, beforeLaunches + 1, 'One user activation launches exactly one editor');
          assert.deepEqual(recorded.at(-1), {
            editor: editor === 'vscode' ? 'code' : 'zed',
            args: editor === 'vscode' ? [project, '--goto', `${project}/src/search.rs:${line}:1`] : ['--existing', project, `${project}/src/search.rs:${line}:1`]
          }, 'Editor receives whole-project context and the precise source location as separate arguments');
          await page.waitForFunction(editorName => {
            const status = document.getElementById('source-status');
            return !status.classList.contains('error') && status.textContent.startsWith('Sent ') && status.textContent.includes(editorName);
          }, editor === 'vscode' ? 'VS Code' : 'Zed');
        } else {
          assert.ok(response.status() >= 400);
          assert.ok(result.error, 'A failed launch explains the error');
          await page.waitForFunction(message => document.getElementById('source-status').textContent.includes(message), result.error);
          assert.equal(await page.locator('#source-status').evaluate(status => status.classList.contains('error')), true);
        }
        assert.equal(await page.locator('#source-status').isVisible(), true);
        if (keyboard) assert.equal(await source(line).evaluate(button => document.activeElement === button), true, 'Keyboard activation keeps focus on the source action');
        assert.equal(await viewState(), selected, 'Source activation and editor choice preserve diagram state, selection, camera and history');
        return result;
      }

      await activate('zed', 6);
      await activate('vscode', 11, true);
      writeFileSync(modes, JSON.stringify({code: 'fail'}));
      const failed = await activate('vscode', 11, false, false);
      assert.match(failed.error, /fail|exit|status/i, 'Nonzero editor exit is distinguishable from successful launch');
      writeFileSync(modes, '{}');
      await activate('vscode', 11);
      await page.waitForFunction(message => !document.getElementById('source-status').textContent.includes(message), failed.error);

      rmSync(join(bin, 'code'));
      const beforeMissing = launches().length;
      const missing = await activate('vscode', 6, true, false);
      assert.equal(launches().length, beforeMissing, 'A missing fake executable never launches a real editor');
      assert.match(missing.error, /code|VS Code/i, 'Missing-editor error identifies the selected editor');
      installEditor('code');
      await activate('vscode', 6, true);
      await page.waitForFunction(message => !document.getElementById('source-status').textContent.includes(message), missing.error);

      await page.locator(`[data-node="${storage}"]`).click();
      await page.locator('#undo').click();
      assert.equal(await page.locator('#source-editor').inputValue(), 'vscode', 'Undo keeps the editor choice');
      assert.equal(await source(6).count(), 1);
      await page.locator('#reset').click();
      assert.equal(await page.locator('#source-editor').inputValue(), 'vscode', 'Reset keeps the editor choice');
      await selectArrow();
      assert.equal(await source(11).count(), 1, 'Source actions survive Reset and reselection');
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
      assert.deepEqual(errors, []);
      await page.close();
    }

    assert.equal(server.child.exitCode, null, `Server remains available after recoverable errors.\n${server.diagnostics()}`);
    const disconnected = await browser.newPage(), disconnectedErrors = [];
    disconnected.setDefaultTimeout(10000);
    disconnected.on('pageerror', error => disconnectedErrors.push(error.message));
    await disconnected.goto(url);
    await disconnected.locator(`.relationship[data-from="${query}"][data-to="${storage}"]`).focus();
    await disconnected.keyboard.press('Enter');
    const disconnectedState = () => disconnected.evaluate(() => JSON.stringify({state, selection, camera, undoHistory}, (_, value) => value instanceof Set ? [...value] : value));
    const beforeDisconnect = await disconnectedState(), beforeDisconnectedLaunches = launches().length;
    await stopServer(server.child);
    const disconnectedSource = disconnected.locator('#inspector button.source-link').filter({hasText: 'src/search.rs:6'});
    await disconnectedSource.focus(); await disconnected.keyboard.press('Enter');
    await disconnected.waitForFunction(() => {
      const status = document.getElementById('source-status');
      return status.classList.contains('error') && /restart/i.test(status.textContent);
    });
    assert.equal(await disconnected.locator('#source-status').isVisible(), true, 'A stopped server gives visible restart guidance');
    assert.equal(await disconnectedSource.evaluate(button => document.activeElement === button), true);
    assert.equal(await disconnectedState(), beforeDisconnect, 'A disconnected server leaves the graph available');
    assert.equal(launches().length, beforeDisconnectedLaunches);
    assert.deepEqual(disconnectedErrors, []);
    await disconnected.close();

    const staticReport = join(scratch, 'static.html');
    writeFileSync(staticReport, execFileSync(binary, [project, ...viewArgs, '--format', 'html'], {cwd: root, env: environment}));
    const page = await browser.newPage();
    await page.goto(pathToFileURL(staticReport).href);
    assert.equal(await page.evaluate(() => payload.source_navigation == null), true, 'Static reports need no running server');
    await page.locator(`.relationship[data-from="${query}"][data-to="${storage}"]`).focus();
    await page.keyboard.press('Enter');
    assert.ok(await page.locator('#inspector a.source-link').count(), 'Static reports retain ordinary editor links');
    assert.equal(await page.locator('#inspector button.source-link').count(), 0);
    await page.close();
    process.stdout.write('Serve browser checks passed: real HTTP requests and fake editor processes, whole-project source locations, mouse/keyboard activation, unchanged diagram/camera/history, Undo/Reset, visible launch errors and recovery, stopped-server guidance, desktop/narrow layouts, and static-report fallback.\n');
  } finally {
    try { if (browser) await browser.close(); }
    finally { try { if (server) await stopServer(server.child); } finally { rmSync(scratch, {recursive: true, force: true}); } }
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
