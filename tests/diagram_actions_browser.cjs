// Exercise the real saved demo with Playwright and an installed Chrome.
// PLAYWRIGHT_MODULE can point to an existing installation; see the demo README.
const assert = require('node:assert/strict');
const {resolve, join} = require('node:path');
const {mkdtempSync, writeFileSync, rmSync} = require('node:fs');
const {tmpdir} = require('node:os');
const {pathToFileURL} = require('node:url');
const {execFileSync} = require('node:child_process');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
assert.ok(process.argv[2], 'Usage: node tests/diagram_actions_browser.cjs PATH_TO_BINARY [PATH_TO_DEMO]');
const root = resolve(__dirname, '..');
const binary = resolve(process.argv[2]);
const demo = resolve(process.argv[3] || resolve(root, 'artifacts/demos/b16/index.html'));
const base = 'dep_demo:lib:dep_demo';
const query = base + '::search::Query', storage = base + '::storage', consumer = base + '::consumer';
const node = id => '[data-node="' + id + '"]';
const canonical = value => JSON.parse(JSON.stringify(value));

(async () => {
  const scratch = mkdtempSync(join(tmpdir(), 'overarcher-diagram-actions-'));
  const auxiliary = [['exclusions.html', ['--exclude', 'storage']], ['initial-removals.html', ['--remove', 'Query', '--dismiss-context', 'incoming']]];
  for (const [file, options] of auxiliary) writeFileSync(join(scratch, file), execFileSync(binary, ['artifacts/demos/b16/fixture', '--level', base, '--focus', 'search', '--context', 'both', ...options, '--format', 'html'], {cwd:root}));
  writeFileSync(join(scratch, 'ancestor.html'), execFileSync(binary, ['tests/fixtures/projection', '--level', 'reader:lib:reader::nested', '--context', 'both', '--kinds', 'none', '--format', 'html'], {cwd:root}));
  const browser = await chromium.launch({executablePath: process.env.CHROME_PATH || '/opt/google/chrome/chrome', headless:true, args:['--no-sandbox']});
  try {
    for (const width of [1600, 390]) {
      const page = await browser.newPage({viewport:{width,height:1000}});
      const errors = [];
      page.on('pageerror', error => errors.push(error.message));
      await page.goto(pathToFileURL(demo).href);
      const project = () => page.evaluate(() => ({scope:state.scope, expanded:[...state.expanded].sort(), removed:[...state.viewRemoved].sort(), context:state.context, pairs:view.pairs.map(p=>({from:p.from,to:p.to,evidence:[...p.evidence]})), visible:[...view.visible].sort()}));
      const clickNode = async id => page.locator(node(id)).click();
      const removeSelected = async () => page.locator('#inspector').getByRole('button',{name:'Remove from view',exact:true}).click();
      assert.equal(await page.locator('#filters').count(),0);
      assert.equal(await page.locator('#kinds input').count(),7);
      assert.equal(await page.locator('#undo').isDisabled(),true);
      assert.equal(await page.locator(node(storage)).count(),1);
      const colors = await page.evaluate(() => ({context:getComputedStyle(document.querySelector('[data-node="@outgoing"] rect')).fill,real:getComputedStyle(document.querySelector('[data-node="'+state.scope+'::Query"] rect')).fill,dash:getComputedStyle(document.querySelector('[data-node="@outgoing"] rect')).strokeDasharray}));
      assert.notEqual(colors.context, colors.real); assert.notEqual(colors.dash,'none');
      await clickNode(storage);
      const before = await project();
      await removeSelected();
      const removed = await project();
      assert.ok(!removed.visible.includes(storage));
      assert.deepEqual(removed.removed,[storage]);
      assert.ok(removed.pairs.some(p=>p.to==='@outgoing'));
      assert.ok(removed.pairs.some(p=>p.from==='@incoming'));
      assert.equal(await page.evaluate(()=>view.removedObservations),0);
      await page.screenshot({path:'/tmp/overarcher-b16-removed-'+width+'.png',fullPage:true});
      await page.locator('#undo').click();
      assert.deepEqual(await project(),before,'Undo restores full expanded diagram');
      await removeSelected();
      await clickNode('@outgoing');
      assert.equal(await page.locator(node(storage)).count(),1,'Partly open context restores shared storage once');
      assert.equal((await project()).removed.length,0);
      await page.locator('#undo').click();
      assert.deepEqual(await project(),removed,'Undo context reveal restores removed state');
      await page.locator('#restore-removed').click();
      await page.locator('[data-remove-context="incoming"]').focus();
      await page.keyboard.press('Enter');
      assert.equal(await page.evaluate(()=>document.activeElement.id),'restore-removed','Context dismissal keeps keyboard focus on recovery');
      const dismissed = await project();
      assert.deepEqual(dismissed.context.dismissed,['incoming']);
      assert.equal(await page.locator(node('@incoming')).count(),0);
      assert.ok(!dismissed.visible.includes(consumer));
      assert.ok(dismissed.visible.includes(storage));
      assert.ok(!dismissed.pairs.some(p=>p.from===storage && p.to===query),'Dismissal hides incoming arrow even for shared neighbor');
      assert.ok(dismissed.pairs.some(p=>p.from===query && p.to===storage));
      await page.locator('[data-remove-context="outgoing"]').click();
      assert.equal(await page.locator('.context-remove').count(),0);
      await page.locator('#restore-removed').click();
      assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs','Hidden restore control returns focus to scope');
      assert.deepEqual((await project()).context.open,[]);
      assert.equal(await page.locator('.context-remove').count(),2);
      await page.locator('#undo').click();
      assert.equal(await page.locator('.context-remove').count(),0);
      await page.locator('#reset').click();
      await clickNode(query);
      await removeSelected();
      assert.equal(await page.locator(node(query)).count(),0);
      assert.equal(await page.locator(node('@self')).count(),1);
      await clickNode('@self');
      assert.equal(await page.locator(node(query)).count(),1);
      await page.locator('#undo').click();
      assert.equal(await page.locator(node(query)).count(),0);
      await page.locator('#restore-removed').click();
      await clickNode(storage);
      await clickNode(storage+'::Store');
      await removeSelected();
      assert.equal(await page.locator(node(storage)).count(),1);
      assert.equal(await page.locator(node(storage+'::Store')).count(),0);
      assert.ok((await project()).pairs.some(p=>p.from===query && p.to===storage),'Removed child observations remain on containing storage');
      await page.locator('#struct-kinds').click();
      assert.ok((await project()).pairs.some(p=>p.from===query && p.to===storage));
      await page.locator('#restore-removed').click();
      await page.locator('#reset').click();
      await clickNode(storage);
      await removeSelected();
      await page.locator('#search').fill('storage');
      await page.locator('#search-results button').filter({hasText:base+'::storage'}).first().click();
      assert.equal((await project()).removed.length,0);
      await page.locator('#undo').click();
      assert.deepEqual((await project()).removed,[storage]);
      await page.locator('#reset').click();
      const initial = await project();
      await page.locator('[data-remove-context="incoming"]').click();
      await page.locator('#struct-kinds').click();
      const current = await page.evaluate(() => ({context:state.context,expanded:[...state.expanded],removed:[...state.viewRemoved],kinds:state.kinds,links:view.links,evidence:payload.snapshot.uses}));
      const args=['artifacts/demos/b16/fixture','--level',base,'--focus','search','--context','both','--dismiss-context','incoming','--kinds','struct','--format','json','--details'];
      const cli=JSON.parse(execFileSync(binary,args,{cwd:root,encoding:'utf8'}));
      const evidenceLinks=(links,evidence)=>links.map(l=>({from:l.from,to:l.to,kind:l.kind,evidence:l.evidence.map(i=>evidence[i])})).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b)));
      assert.deepEqual(canonical(evidenceLinks(current.links,current.evidence)),canonical(evidenceLinks(cli.relationships,cli.evidence)),'Browser state matches CLI source evidence');
      const downloadPromise=page.waitForEvent('download');
      await page.locator('#export').click();
      const download=await downloadPromise;
      const stream=await download.createReadStream(), chunks=[];
      for await (const chunk of stream) chunks.push(chunk);
      const exported=JSON.parse(Buffer.concat(chunks));
      assert.deepEqual(exported.context,current.context);
      assert.deepEqual(exported.view_removed,current.removed);
      assert.ok(Object.values(exported.evidence).some(u=>u.source.file.endsWith('search.rs')&&u.source.line===6));
      await page.locator('#reset').click();
      assert.deepEqual(await project(),initial);
      await page.locator('[data-remove-context="outgoing"]').click();
      await page.locator('#graph').focus();
      await page.keyboard.press('Control+z');
      assert.deepEqual(await project(),initial,'Keyboard Undo recovers direction');
      const overflow=await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth);
      assert.equal(overflow,false,'No horizontal page overflow');
      await page.screenshot({path:'/tmp/overarcher-b16-restored-'+width+'.png',fullPage:true});
      assert.deepEqual(errors,[]);
      await page.close();
    }
    for (const [path,check] of [
      [join(scratch, 'exclusions.html'),async page=>{
        assert.equal(await page.locator('#initial-exclusions').isVisible(),true);
        assert.equal(await page.locator(node(storage)).count(),0);
        await page.locator('#restore-excluded').focus();
        await page.keyboard.press('Enter');
        assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs','Exclusion recovery keeps keyboard navigation usable');
        assert.equal(await page.locator(node(storage)).count(),1);
        await page.locator('#undo').click();
        assert.equal(await page.locator(node(storage)).count(),0);
        await page.locator('#reset').click();
        assert.equal(await page.locator('#initial-exclusions').isVisible(),true);
      }],
      [join(scratch, 'ancestor.html'),async page=>{
        await page.locator(node('reader:lib:reader')).click();
        const remove=page.locator('#inspector').getByRole('button',{name:'Remove from view',exact:true});
        assert.equal(await remove.isDisabled(),true,'Containing focus ancestor cannot offer a no-op removal');
        assert.ok((await page.locator('#inspector').textContent()).includes('contains the current focus'));
        assert.equal(await page.locator(node('reader:lib:reader')).count(),1);
        await page.locator('[data-remove-context="outgoing"]').focus();
        await page.keyboard.press('Enter');
        await page.locator('#undo').focus();
        await page.keyboard.press('Enter');
        assert.equal(await page.locator('#undo').isDisabled(),true);
        assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs','Last Undo preserves keyboard focus');
      }],
      [join(scratch, 'initial-removals.html'),async page=>{
        assert.equal(await page.locator(node(query)).count(),0);
        assert.equal(await page.locator(node('@incoming')).count(),0);
        await page.locator('#restore-removed').click();
        assert.equal(await page.locator(node(query)).count(),1);
        assert.equal(await page.locator(node('@incoming')).count(),1);
        await page.locator('#reset').click();
        assert.equal(await page.locator(node(query)).count(),0);
        assert.equal(await page.locator(node('@incoming')).count(),0);
      }]
    ]) {
      const page=await browser.newPage();
      const errors=[];page.on('pageerror',e=>errors.push(e.message));
      await page.goto(pathToFileURL(path).href);await check(page);assert.deepEqual(errors,[]);await page.close();
    }
    process.stdout.write('Browser actions passed: remove/reveal, Undo, dismissal/restoration, shared identity, own/child contents, kinds/search/reset, CLI/export evidence, initial exclusions/removals, keyboard, desktop/narrow.\n');
  } finally { await browser.close(); rmSync(scratch, {recursive:true, force:true}); }
})().catch(error=>{console.error(error);process.exitCode=1;});
