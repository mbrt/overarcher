// Exercise real emitted source links; intercept navigation so checks do not launch desktop apps.
const assert = require('node:assert/strict');
const {execFileSync} = require('node:child_process');
const {mkdtempSync, mkdirSync, writeFileSync, rmSync, realpathSync} = require('node:fs');
const {tmpdir} = require('node:os');
const {join, resolve} = require('node:path');
const {pathToFileURL} = require('node:url');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
assert.ok(process.argv[2], 'Usage: node tests/source_links_browser.cjs PATH_TO_BINARY [PATH_TO_DEMO]');
const root = resolve(__dirname, '..'), binary = resolve(process.argv[2]);
const base = 'dep_demo:lib:dep_demo', query = base + '::search::Query', storage = base + '::storage';

(async () => {
  const scratch = realpathSync(mkdtempSync(join(tmpdir(), 'overarcher-source-browser-')));
  let browser;
  try {
    const emit = (input, args = []) => execFileSync(binary, [input, ...args, '--format', 'html'], {cwd: root, encoding: 'utf8'});
    const demo = process.argv[3] ? resolve(process.argv[3]) : join(scratch, 'example.html');
    if (!process.argv[3]) writeFileSync(demo, emit('docs/examples/explorer/fixture', ['--level', base, '--focus', 'search', '--context', 'both']));
    browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/opt/google/chrome/chrome', headless: true, args: ['--no-sandbox']});
    for (const width of [1600, 390]) {
      const page = await browser.newPage({viewport: {width, height: 1000}}), errors = [];
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(pathToFileURL(demo).href);
      const viewState = () => page.evaluate(() => JSON.stringify({state, selection, camera, undoHistory}, (_, value) => value instanceof Set ? [...value] : value));
      const before = await viewState();
      await page.locator('#source-editor').selectOption('vscode');
      assert.equal(await viewState(), before, 'Changing editor preserves the diagram');
      await page.locator(`.relationship[data-from="${query}"][data-to="${storage}"]`).focus();
      await page.keyboard.press('Enter');
      const sourceRoot = await page.evaluate(() => payload.source_root);
      const href = (editor, line = 6) => `${editor}://file${sourceRoot.split('/').map(encodeURIComponent).join('/')}/src/search.rs:${line}:1`;
      const source = page.locator('#inspector .source-link').filter({hasText: 'src/search.rs:6'});
      const callSource = page.locator('#inspector .source-link').filter({hasText: 'src/search.rs:11'});
      assert.equal(await source.count(), 1);
      assert.equal(await callSource.count(), 1);
      assert.equal(await source.getAttribute('href'), href('vscode'), 'Link points to the concrete use site at line 6');
      assert.equal(await callSource.getAttribute('href'), href('vscode', 11), 'Call use points to its own line 11');
      assert.ok((await source.getAttribute('title')).endsWith('in VS Code'));
      // Listen at the document level: the real anchor receives normal pointer/keyboard activation.
      await page.evaluate(() => {
        window.openedSources = [];
        document.addEventListener('click', event => {
          const link = event.target.closest('a.source-link');
          if (link) { event.preventDefault(); window.openedSources.push(link.href); }
        });
      });
      const selected = await viewState();
      await source.click();
      await page.locator('#source-editor').selectOption('zed');
      assert.equal(await source.getAttribute('href'), href('zed'));
      assert.equal(await callSource.getAttribute('href'), href('zed', 11));
      await callSource.focus(); await page.keyboard.press('Enter');
      assert.deepEqual(await page.evaluate(() => window.openedSources), [href('vscode'), href('zed', 11)]);
      assert.equal(await viewState(), selected, 'Source links and editor changes preserve selection/history/camera');
      await page.locator('#source-editor').selectOption('vscode');
      await page.locator(`[data-node="${storage}"]`).click();
      await page.locator('#undo').click();
      assert.equal(await page.locator('#source-editor').inputValue(), 'vscode');
      assert.equal(await source.getAttribute('href'), href('vscode'), 'Undo keeps editor choice');
      await page.locator('#reset').click();
      assert.equal(await page.locator('#source-editor').inputValue(), 'vscode', 'Reset keeps editor choice');
      await page.locator('.relationship').first().focus(); await page.keyboard.press('Enter');
      assert.ok(await page.locator('#inspector .source-link').count());
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
      assert.deepEqual(errors, []);
      await page.close();
    }

    // Paths that would turn into query/fragment syntax or split a shell command must stay literal.
    const directory = join(scratch, 'source # ? % ü & "');
    mkdirSync(directory);
    const filename = process.platform === 'win32' ? 'entry.rs' : 'entry\\name.rs';
    const outside = join(scratch, 'outside # ü.rs');
    writeFileSync(outside, 'pub fn caller() { crate::target(); }\n');
    writeFileSync(join(directory, filename), `#[path = ${JSON.stringify(outside)}] pub mod external;\npub fn target() {}\npub fn caller() { target(); }\n`);
    const special = join(scratch, 'special.html');
    writeFileSync(special, emit(join(directory, filename)));
    const page = await browser.newPage(), errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(pathToFileURL(special).href);
    const links = await page.evaluate(() => {
      evidenceList(document.getElementById('inspector'), payload.snapshot.uses.map((_, id) => id));
      return [...document.querySelectorAll('.source-link')].map(link => link.href);
    });
    for (const [file, line] of [[join(directory, filename), 3], [outside, 1]]) {
      const matching = links.filter(link => decodeURIComponent(new URL(link).pathname) === `${file}:${line}:1`);
      assert.ok(matching.length, `Correct decoded absolute source path and line: ${file}`);
      for (const link of matching) { assert.equal(new URL(link).search, ''); assert.equal(new URL(link).hash, ''); }
    }
    assert.deepEqual(errors, []);
    await page.close();
    process.stdout.write('Source-link browser checks passed: real evidence locations, Zed/VS Code, mouse and keyboard activation, unchanged diagram, Undo/Reset, desktop/narrow layouts, encoded special characters and absolute external sources.\n');
  } finally { if (browser) await browser.close(); rmSync(scratch, {recursive: true, force: true}); }
})().catch(error => { console.error(error); process.exitCode = 1; });
