// Exercise the real saved demo with Playwright and an installed Chrome.
const assert = require('node:assert/strict');
const {resolve, join} = require('node:path');
const {pathToFileURL} = require('node:url');
const {execFileSync} = require('node:child_process');
const {mkdtempSync, writeFileSync, rmSync} = require('node:fs');
const {tmpdir} = require('node:os');
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
assert.ok(process.argv[2], 'Usage: node tests/diagram_actions_browser.cjs PATH_TO_BINARY [PATH_TO_DEMO]');
const root = resolve(__dirname, '..'), binary = resolve(process.argv[2]);
const demo = resolve(process.argv[3] || resolve(root, 'docs/examples/explorer/index.html'));
const base = 'dep_demo:lib:dep_demo', scope = base+'::search';
const query = scope+'::Query', storage = base+'::storage', consumer = base+'::consumer';
const node = id => '[data-node="'+id+'"]', remove = id => '[data-remove-node="'+id+'"]';

(async () => {
  const scratch = mkdtempSync(join(tmpdir(),'overarcher-diagram-actions-'));
  for (const [file,options] of [['exclusions.html',['--exclude','storage']],['initial-removals.html',['--remove','Query']]]) {
    writeFileSync(join(scratch,file),execFileSync(binary,['docs/examples/explorer/fixture','--level',base,'--focus','search','--context','both',...options,'--format','html'],{cwd:root}));
  }
  writeFileSync(join(scratch,'ancestor.html'),execFileSync(binary,['tests/fixtures/projection','--level','reader:lib:reader::nested','--context','both','--kinds','none','--format','html'],{cwd:root}));
  const browser = await chromium.launch({executablePath:process.env.CHROME_PATH || '/opt/google/chrome/chrome',headless:true,args:['--no-sandbox']});
  try {
    for (const width of [1600,390]) {
      const page=await browser.newPage({viewport:{width,height:1000}}), errors=[];
      page.on('pageerror',e=>errors.push(e.message));
      await page.goto(pathToFileURL(demo).href);
      const project=()=>page.evaluate(()=>({scope:state.scope,expanded:[...state.expanded].sort(),removed:[...state.viewRemoved].sort(),context:state.context,pairs:view.pairs.map(p=>({from:p.from,to:p.to,evidence:p.evidence})),visible:[...view.visible].sort()}));
      assert.equal(await page.locator('#filters').count(),0);
      assert.equal(await page.locator('#kinds input').count(),7);
      assert.equal(await page.locator('[data-remove-context]').count(),0);
      assert.equal(await page.locator(remove('@incoming')).count(),0);
      assert.equal(await page.locator('#undo').isDisabled(),true);
      assert.ok((await page.locator('#context-owner').textContent()).includes('search'));
      assert.ok((await page.locator(node('@incoming')).textContent()).includes('CONTEXT FOR search'));
      assert.ok((await page.locator(node('@incoming')).textContent()).includes('2 shown'));
      assert.ok((await page.locator(node('@outgoing')).textContent()).includes('1 shown'));
      await page.locator(node('@incoming')).hover();
      assert.equal(await page.locator(node(storage)).evaluate(n=>n.classList.contains('context-related')),true);
      assert.equal(await page.locator(node(consumer)).evaluate(n=>n.classList.contains('context-related')),true);
      await page.locator(node('@outgoing')).focus();
      assert.equal(await page.locator(node(storage)).evaluate(n=>n.classList.contains('context-related')),true);
      assert.equal(await page.locator(node(consumer)).evaluate(n=>n.classList.contains('context-related')),false,'Keyboard focus overrides earlier hover');
      const initial=await project();
      await page.locator(remove(storage)).focus();
      await page.keyboard.press('Enter');
      const removed=await project();
      assert.deepEqual(removed.removed,[storage]);
      assert.ok(!removed.visible.includes(storage));
      assert.ok(removed.pairs.some(p=>p.to==='@outgoing') && removed.pairs.some(p=>p.from==='@incoming'));
      assert.equal(await page.evaluate(()=>view.removedObservations),0);
      assert.equal(await page.evaluate(()=>document.activeElement.id),'restore-removed','Direct × has recovery focus');
      assert.ok((await page.locator(node('@outgoing')).textContent()).includes('0 shown'));
      await page.screenshot({path:'/tmp/overarcher-explorer-removed-'+width+'.png',fullPage:true});
      await page.locator('#undo').click();
      assert.deepEqual(await project(),initial,'Undo restores direct removal without expanding first');
      await page.locator(remove(storage)).click();
      await page.locator(node('@outgoing')).click();
      assert.equal(await page.locator(node(storage)).count(),1,'Partial context reveals shared neighbor once');
      assert.equal((await project()).removed.length,0);
      await page.locator('#undo').click();
      assert.deepEqual(await project(),removed);
      await page.locator('#restore-removed').focus(); await page.keyboard.press('Enter');
      assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs');
      await page.locator(node('@incoming')).click();
      const contracted=await project();
      assert.ok(contracted.visible.includes(storage) && !contracted.visible.includes(consumer));
      assert.ok(contracted.pairs.some(p=>p.from==='@incoming'&&p.to===query));
      assert.equal(await page.locator(node('@incoming')).count(),1,'Contracted context remains available');
      assert.equal(await page.locator('#inspector').getByRole('button',{name:'Remove from view',exact:true}).count(),0);
      await page.locator(node('@incoming')).click();
      await page.locator(node(storage)).click();
      assert.equal(await page.locator(node(storage+'::Store')).count(),1);
      assert.ok((await page.locator('#context-owner').textContent()).includes('search'),'Opening code contents keeps search context');
      assert.equal(await page.locator('.node.context').count(),2,'Multiple expanded components do not create extra context pairs');
      await page.locator(node('@outgoing')).hover();
      assert.equal(await page.locator(node(storage+'::Store')).evaluate(n=>n.classList.contains('context-related')),true);
      assert.ok((await page.locator(node('@outgoing')).textContent()).includes('1 shown'),'Expanded contents count as one neighbor');
      await page.locator(remove(storage+'::Store')).click();
      assert.equal(await page.locator(node(storage)).count(),1);
      assert.ok((await project()).pairs.some(p=>p.from===query&&p.to===storage));
      await page.locator('#struct-kinds').click();
      assert.ok((await project()).pairs.some(p=>p.from===query&&p.to===storage));
      await page.locator('#reset').click();
      await page.locator(remove(query)).click();
      assert.equal(await page.locator(node('@self')).count(),1);
      assert.equal(await page.locator(remove('@self')).count(),0);
      await page.locator(node('@self')).click();
      assert.equal(await page.locator(node(query)).count(),1);
      await page.locator('#reset').click();
      await page.locator(node(storage)).click();
      await page.locator('#inspector').getByRole('button',{name:'Focus here',exact:true}).click();
      assert.ok((await page.locator('#context-owner').textContent()).includes('storage'));
      assert.ok((await page.locator(node('@outgoing')).textContent()).includes('CONTEXT FOR storage'));
      assert.equal((await project()).context.open.length,0);
      await page.locator(node('@outgoing')).click();
      assert.equal(await page.locator(node(base+'::telemetry')).count(),1,'Refocus establishes storage neighborhood');
      await page.locator('#undo').click(); await page.locator('#undo').click();
      assert.equal((await project()).scope,scope);
      await page.locator('#reset').click();
      await page.locator(node(storage)).click();
      await page.locator(remove(consumer)).focus(); await page.keyboard.press('Control+z');
      assert.equal(await page.evaluate(()=>document.activeElement.dataset.removeNode),consumer,'Undo preserves a surviving component ×');
      await page.locator(remove(storage)).click();
      const current=await page.evaluate(()=>({context:state.context,removed:[...state.viewRemoved],links:view.links,evidence:payload.snapshot.uses}));
      const cli=JSON.parse(execFileSync(binary,['docs/examples/explorer/fixture','--level',base,'--focus','search','--context','both','--remove','storage','--format','json','--details'],{cwd:root,encoding:'utf8'}));
      const evidenceLinks=(links,evidence)=>links.map(l=>({from:l.from,to:l.to,kind:l.kind,evidence:l.evidence.map(i=>evidence[i])})).sort((a,b)=>JSON.stringify(a).localeCompare(JSON.stringify(b)));
      assert.deepEqual(evidenceLinks(current.links,current.evidence),evidenceLinks(cli.relationships,cli.evidence));
      const downloadPromise=page.waitForEvent('download'); await page.locator('#export').click();
      const stream=await (await downloadPromise).createReadStream(),chunks=[];for await(const chunk of stream)chunks.push(chunk);
      const exported=JSON.parse(Buffer.concat(chunks));
      assert.deepEqual(exported.view_removed,current.removed);assert.deepEqual(exported.context,current.context);
      assert.equal('dismissed' in exported.context,false);
      assert.ok(Object.values(exported.evidence).some(u=>u.source.file.endsWith('search.rs')&&u.source.line===6));
      await page.locator('#search').fill('storage');
      await page.locator('#search-results button').filter({hasText:storage}).first().click();
      assert.equal((await project()).removed.length,0);
      await page.locator('#undo').click();assert.deepEqual((await project()).removed,[storage]);
      await page.locator('#reset').click();
      await page.locator(node('@outgoing')).hover();
      await page.screenshot({path:'/tmp/overarcher-explorer-context-owner-'+width+'.png',fullPage:true});
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
      assert.deepEqual(errors,[]);await page.close();
    }
    for(const [file,check] of [
      ['exclusions.html',async page=>{
        assert.equal(await page.locator('#initial-exclusions').isVisible(),true);
        await page.locator('#restore-excluded').focus();await page.keyboard.press('Enter');
        assert.equal(await page.locator(node(storage)).count(),1);
        assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs');
        await page.locator('#undo').click();assert.equal(await page.locator(node(storage)).count(),0);
      }],
      ['initial-removals.html',async page=>{
        assert.equal(await page.locator(node(query)).count(),0);
        await page.locator('#restore-removed').click();assert.equal(await page.locator(node(query)).count(),1);
        await page.locator('#reset').click();assert.equal(await page.locator(node(query)).count(),0);
      }],
      ['ancestor.html',async page=>{
        const ancestor='reader:lib:reader';
        assert.equal(await page.locator(remove(ancestor)).getAttribute('aria-disabled'),'true');
        await page.locator(remove(ancestor)).focus();await page.keyboard.press('Enter');
        assert.equal(await page.locator('#undo').isDisabled(),true);
        assert.equal(await page.locator(node(ancestor)).count(),1);
        await page.locator(node(ancestor)).click();
        assert.ok((await page.locator('#inspector').textContent()).includes('contains the current focus'));
        await page.locator(node('@outgoing')).click();
        await page.locator('#undo').focus();await page.keyboard.press('Enter');
        assert.equal(await page.locator('#undo').isDisabled(),true);
        assert.equal(await page.evaluate(()=>document.activeElement.parentElement.id),'breadcrumbs');
      }]
    ]) {const page=await browser.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(pathToFileURL(join(scratch,file)).href);await check(page);assert.deepEqual(errors,[]);await page.close();}
    process.stdout.write('Browser checks passed: component ×, non-removable contexts, owner labels/highlights, expand/contract/shared identity, remove/reveal/Undo, kinds/search/refocus, CLI/export evidence, initial selections, ancestor protection, keyboard and desktop/narrow layouts.\n');
  } finally {await browser.close();rmSync(scratch,{recursive:true,force:true});}
})().catch(error=>{console.error(error);process.exitCode=1;});
