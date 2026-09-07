#!/usr/bin/env node
// Compare actual generated baseline/candidate pages, including complete SVG and evidence.
// Usage: node scripts/compare-html-routing.cjs BASELINE_HTML CANDIDATE_HTML REPORT PLAYWRIGHT CHROME
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {pathToFileURL} = require('node:url');
const {createHash} = require('node:crypto');
const os = require('node:os');
const [beforeFile, afterFile, reportFile, playwrightPath, chrome] = process.argv.slice(2);
assert.ok(beforeFile && afterFile && reportFile && playwrightPath && chrome, 'Pass baseline, candidate, report, Playwright package, and Chrome paths');
const {chromium} = require(path.resolve(playwrightPath));
const payload = file => JSON.parse(fs.readFileSync(file, 'utf8').match(/<script id="snapshot" type="application\/json">([\s\S]*?)<\/script>/)[1]);
const before = payload(beforeFile), after = payload(afterFile);
assert.deepEqual(after, before, 'the embedded snapshot, evidence, and initial selection are identical');
const elements = before.snapshot.elements;
const byName = (name, kind) => {
  const matches = Object.values(elements).filter(e => e.name === name && (!kind || e.kind === kind));
  assert.equal(matches.length, 1, `unique scenario selector ${name}`); return matches[0].id;
};
const scenarios = [{name:'workspace',scope:'workspace',expanded:[],patterns:[]}];
if (elements['package:glassdb-storage']) {
  const storage=byName('glassdb_storage'), trans=byName('glassdb_trans');
  scenarios.push(
    {name:'storage-package',scope:'workspace',expanded:['package:glassdb-storage'],patterns:[]},
    {name:'storage-library',scope:'workspace',expanded:[storage],patterns:[]},
    {name:'storage-modules',scope:'workspace',expanded:[byName('node_store'),byName('tree_router')],patterns:[]},
    {name:'two-libraries',scope:'workspace',expanded:[storage,trans],patterns:[]},
    {name:'dense-two-libraries',scope:'workspace',expanded:Object.values(elements).filter(e=>[storage,trans].includes(e.parent)&&e.kind==='module').map(e=>e.id),patterns:[]},
    {name:'focus-storage',scope:storage,expanded:[],patterns:[]},
    {name:'focus-expanded',scope:storage,expanded:[byName('node_store'),byName('tree_router')],patterns:[]},
    {name:'filtered',scope:'workspace',expanded:[],patterns:['glassdb-bench-*']},
  );
} else {
  const root=byName('catalog','crate'), storage=byName('storage');
  scenarios.push(
    {name:'catalog-expanded',scope:'workspace',expanded:[storage],patterns:[]},
    {name:'catalog-focus',scope:root,expanded:[storage],patterns:[]},
    {name:'catalog-filtered',scope:root,expanded:[storage],patterns:['*btree*']},
  );
}
scenarios.push({name:'empty',scope:'workspace',expanded:[],patterns:['*']}, scenarios[0]);
const hash = file => createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const report = {environment:{timestamp:new Date().toISOString(),node:process.version,cpu:os.cpus()[0].model,
  viewport:{width:1600,height:1050},samples:15,warmups:3},
  baseline_sha256:hash(beforeFile),candidate_sha256:hash(afterFile),script_sha256:hash(__filename),scenarios:[]};

(async()=>{
  const browser=await chromium.launch({executablePath:chrome,headless:true,args:['--no-sandbox'],chromiumSandbox:false});
  try {
    report.environment.browser=browser.version();
    const pages=[],errors=[];
    for (const file of [beforeFile,afterFile]) {
      const page=await browser.newPage({viewport:report.environment.viewport,deviceScaleFactor:1});
      page.on('pageerror',e=>errors.push(e.message));
      await page.route('**/*',r=>r.request().url().startsWith('file:')?r.continue():r.abort());
      await page.goto(pathToFileURL(path.resolve(file)).href);pages.push(page);
    }
    for (const scenario of scenarios) {
      const outputs=[];
      for (const page of pages) outputs.push(await page.evaluate(s=>{
        state={scope:s.scope,expanded:new Set(s.expanded),patterns:s.patterns};selection=null;
        document.getElementById('filters').value=state.patterns.join('\n');render();
        const graph=document.getElementById('graph');
        return {graph:graph.outerHTML,legend:document.getElementById('legend').outerHTML,camera:{...camera},bounds:{...bounds},
          pairs:view.pairs,links:view.links,hidden:view.hidden,unresolved:view.unresolved,
          scope:view.scope,expanded:[...view.expanded],visible:[...view.visible],
          components:graph.querySelectorAll('.node').length,edges:graph.querySelectorAll('.relationship').length};
      },scenario));
      assert.deepEqual(outputs[1],outputs[0],`${scenario.name}: SVG paths/order/widths, camera, layout, selection, and evidence`);
      const samples=[{route_ms:[],render_ms:[]},{route_ms:[],render_ms:[]}];
      // Alternate which page runs first to reduce directional scheduling/JIT bias.
      for(let i=-3;i<15;i++) for(const index of i%2===0?[0,1]:[1,0]) {
        const timing=await pages[index].evaluate(async()=>{
          const arranged=layout();
          const start=performance.now();
          const routes=typeof indexEdgeRoutes==='function'?indexEdgeRoutes(view.pairs):null;
          let bytes=0;
          for(const [i,pair] of view.pairs.entries()) {
            const from=arranged.positions.get(pair.from),to=arranged.positions.get(pair.to);
            if(from&&to) bytes+=edgePath(from,to,pair,i,routes?.get(pair)).length;
          }
          const routed=performance.now();render();const rendered=performance.now();
          await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
          return {route_ms:routed-start,render_ms:rendered-routed,route_characters:bytes};
        });
        if(i>=0) {samples[index].route_ms.push(timing.route_ms);samples[index].render_ms.push(timing.render_ms);}
      }
      report.scenarios.push({selection:scenario,components:outputs[0].components,edges:outputs[0].edges,
        equality:'exact',baseline:samples[0],candidate:samples[1]});
      console.log(`PASS ${scenario.name}: ${outputs[0].components} nodes / ${outputs[0].edges} edges; exact SVG, layout, camera and evidence`);
    }
    // Exercise real handlers after repeated projection replacement and a custom zoom.
    const interactions=[];
    for(const page of pages) interactions.push(await page.evaluate(()=>{
      state=initialState();selection=null;render();zoom(.5);
      const first=document.querySelector('[data-node][aria-expanded="false"]');
      first?.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));
      const edge=document.querySelector('[data-edge]');
      edge?.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));
      return {graph:document.getElementById('graph').outerHTML,camera:{...camera},inspector:document.getElementById('inspector').textContent};
    }));
    assert.deepEqual(interactions[1],interactions[0],'real expansion, custom camera reset, and evidence inspection remain equivalent');
    assert.deepEqual(errors,[],'no page errors');report.interaction_equality='exact';report.browser_errors=errors;
    fs.mkdirSync(path.dirname(path.resolve(reportFile)),{recursive:true});
    fs.writeFileSync(reportFile,JSON.stringify(report,null,2)+'\n');
  }finally{await browser.close();}
})().catch(error=>{console.error(error);process.exitCode=1});
