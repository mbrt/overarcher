// Run the prepared reports through the actual explorer without opening editors.
const assert = require('node:assert/strict');
const {existsSync, readFileSync} = require('node:fs');
const {join} = require('node:path');
const {pathToFileURL} = require('node:url');
const {gunzipSync} = require('node:zlib');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

(async () => {
  const expected = Object.fromEntries(['native', 'sim'].map(profile => {
    const {snapshot} = JSON.parse(gunzipSync(readFileSync(join(__dirname, `${profile}.json.gz`))));
    return [profile, {observations: snapshot.uses.length, targets: snapshot.analysis.targets.length}];
  }));
  const browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/opt/google/chrome/chrome', headless: true, args: ['--no-sandbox']});
  try {
    for (const width of [1280, 390]) {
      const page = await browser.newPage({viewport: {width, height: 1000}});
      await page.goto(pathToFileURL(join(__dirname, 'index.html')).href);
      assert.equal(await page.locator('a.launch').count(), 2);
      for (const [index, profile] of ['native', 'sim'].entries()) {
        const href = await page.locator('a.launch').nth(index).getAttribute('href');
        assert.equal(href, `${profile}.html`);
        assert.ok(existsSync(join(__dirname, href)));
        assert.equal(await page.locator('.report .count').nth(index).innerText(),
          `${expected[profile].observations.toLocaleString('en-US')} observations`);
      }
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
      await page.close();
      console.log(`PASS landing ${width}px: snapshot counts, report links, no horizontal overflow`);
    }
    if (process.argv.includes('--landing-only')) return;
    for (const [profile, width] of [
      ['native', 1280], ['sim', 1280], ['native', 390],
    ]) {
      const {observations, targets} = expected[profile];
      const page = await browser.newPage({viewport: {width, height: 1000}}), errors = [];
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(pathToFileURL(join(__dirname, `${profile}.html`)).href);
      await page.locator('#coverage').waitFor({state: 'visible', timeout: 60000});
      const facts = await page.evaluate(() => ({
        observations: payload.snapshot.uses.length, targets: payload.snapshot.analysis.targets.length,
        complete: analysis.complete, gaps: payload.snapshot.limitations.length,
        unresolved: payload.snapshot.analysis.unresolved_observations, patches: payload.snapshot.analysis.patches,
      }));
      assert.deepEqual(facts, {observations, targets, complete: true, gaps: 0, unresolved: 0, patches: ['local-derived-bodies']});
      assert.match(await page.locator('#coverage').innerText(), /Complete for the recorded configuration/);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);

      await page.locator('#search').fill('structural_intent::StructuralIntent');
      await page.locator('#search-results button').filter({hasText: 'glassdb-storage::lib::glassdb_storage::structural_intent::StructuralIntent'}).first().click();
      assert.equal(await page.locator('#inspector h2').innerText(), 'StructuralIntent');
      await page.getByRole('button', {name: 'Focus here', exact: true}).click();
      await page.locator('[data-node="@outgoing"]').click();
      await page.locator('.relationship').first().focus();
      await page.keyboard.press('Enter');
      assert.ok(await page.locator('#inspector .evidence').count());
      assert.ok(await page.locator('#inspector .source-link').count());
      assert.match(await page.locator('#inspector').innerText(), /Resolution:/);

      // Render one audited generated-body use through the real evidence UI.
      const derived = await page.evaluate(() => {
        const index = payload.snapshot.uses.findIndex(use =>
          use.source.file.endsWith('/collection_store.rs') && use.spelling === 'records.clone()' && use.source_precision === 'macro_callsite');
        if (index < 0) return null;
        const use = payload.snapshot.uses[index];
        evidenceList(document.getElementById('inspector'), [index]);
        return {resolution: use.resolution, target: payload.snapshot.elements[use.target_member]?.name};
      });
      assert.deepEqual(derived, {resolution: 'semantic', target: 'clone'});
      assert.match(await page.locator('#inspector').innerText(), /macro call site \(expanded code\)/);
      await page.locator('#struct-kinds').click();
      assert.match(await page.locator('#coverage').innerText(), /Complete for the recorded configuration/);
      assert.deepEqual(errors, []);
      await page.close();
      console.log(`PASS ${profile} ${width}px: full data, coverage, real navigation, source evidence, generated body, filters`);
    }
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
