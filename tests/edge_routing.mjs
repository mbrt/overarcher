// Exact route conformance against the pre-indexing implementation. No DOM needed.
// Run: node tests/edge_routing.mjs
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';

const source = readFileSync(new URL('../src/html_explorer.js', import.meta.url), 'utf8');
const start = source.indexOf('function indexEdgeRoutes('), end = source.indexOf('\nfunction draw()', start);
assert.ok(start >= 0 && end > start, 'locate actual routing implementation');
const indexed = runInNewContext(`${source.slice(start, end)}\n({indexEdgeRoutes, edgePath});`);
const legacyContext = {view: {pairs: []}};
const legacy = runInNewContext(`${readFileSync(new URL('./fixtures/edge-routing-baseline.js', import.meta.url), 'utf8')}\nedgePath;`, legacyContext);
const positions = [
  {id: 'upper', x: 100, y: 0, width: 230, height: 74},
  {id: 'lower', x: 100, y: 400, width: 230, height: 74},
  {id: 'left', x: -450, y: 100, width: 230, height: 74},
  {id: 'right', x: 600, y: 100, width: 300, height: 74},
  {id: 'near', x: 200, y: 100, width: 230, height: 74},
  {id: 'close', x: 480, y: 100, width: 80, height: 74},
  {id: 'group', x: 50, y: 50, width: 800, height: 600, inside: {}},
  {id: '@outside', x: -50, y: 450, width: 230, height: 74},
];
const pairs = positions.flatMap(from => positions.map(to => ({from: from.id, to: to.id, evidence: [1, 1, 2]})));
const variants = [[], pairs, [...pairs].reverse(), pairs.filter((_, i) => i % 3 !== 0),
  [pairs[0]], [pairs[1], pairs[2], pairs[1], pairs[8]],
  [{from: 'group', to: 'upper'}, {from: 'group', to: 'lower'}, {from: 'left', to: 'lower'}],
];
let comparisons = 0;
for (const variant of variants) {
  const before = JSON.stringify(variant);
  legacyContext.view.pairs = variant;
  const routes = indexed.indexEdgeRoutes(variant);
  for (const [route, pair] of variant.entries()) {
    const from = positions.find(p => p.id === pair.from), to = positions.find(p => p.id === pair.to);
    assert.equal(indexed.edgePath(from, to, pair, route, routes.get(pair)), legacy(from, to, pair, route), `${pair.from} → ${pair.to}, route ${route}`);
    comparisons++;
  }
  assert.equal(JSON.stringify(variant), before, 'routing must not mutate pair order or evidence');
}
console.log(`${comparisons} exact legacy/indexed route comparisons passed (all geometry branches, reciprocal/self edges, empty and repeated pairs).`);
