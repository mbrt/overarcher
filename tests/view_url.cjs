// Pure codec checks; optionally also check fresh CLI fingerprint/HTML embedding.
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {resolve} = require('node:path');
const {runInNewContext} = require('node:vm');
const {execFileSync} = require('node:child_process');
const root = resolve(__dirname, '..');
const codec = runInNewContext(readFileSync(resolve(root, 'src/html_view_url.js'), 'utf8') + '\nOverarcherViewUrl;', {TextEncoder, TextDecoder, atob, btoa});
const plain = value => JSON.parse(JSON.stringify(value, (_, value) => Object.prototype.toString.call(value) === '[object Set]' ? [...value] : value));
const snapshot = {elements: Object.fromEntries(['workspace', 'focus', 'inside', 'neighbor', 'nested ü#?%&='].map(id => [id, {id}])), uses: [], limitations: []};
const payload = {snapshot, snapshot_id: 'a'.repeat(64)}, model = {snapshot};
const state = {
  scope: 'focus', expanded: new Set(['neighbor', 'inside']), patterns: ['*ü#?%&=*', 'a\\b', '</script>', ''], kinds: ['struct', 'field'],
  context: {scope: 'focus', boundary_nodes: ['neighbor', 'inside', 'nested ü#?%&='], incoming: ['neighbor'], outgoing: ['nested ü#?%&='], open: ['outgoing', 'incoming']},
  viewRemoved: new Set(['nested ü#?%&=']),
};
const selection = {edge: JSON.stringify(['inside', '@outgoing'])};
const camera = {x: -543.5, y: 928.125, width: 1729.375, height: 811.5};
const hash = codec.write('#section%20name&other=a%26b', payload, state, selection, camera);
assert.ok(hash.startsWith('#section%20name&other=a%26b&overarcher='), 'Preserve unrelated anchor and raw fragment values');
const saved = codec.read(hash, payload, model);
assert.deepEqual(plain(saved), {
  state: {...plain(state), expanded: ['inside', 'neighbor'], kinds: ['field', 'struct'], context: {...state.context, boundary_nodes: ['inside', 'neighbor', 'nested ü#?%&='], open: ['incoming', 'outgoing']}},
  selection, camera,
}, 'Round-trip full context, exclusions, removals, Unicode and camera');
assert.equal(Object.prototype.toString.call(saved.state.expanded), '[object Set]');
assert.equal(Object.prototype.toString.call(saved.state.viewRemoved), '[object Set]');
assert.equal(codec.write(hash, payload, saved.state, saved.selection, saved.camera), hash, 'Canonical encoding is stable');
assert.equal(codec.read('', payload, model), null);
assert.equal(codec.read('#section%broken&another=value', payload, model), null, 'Unrelated fragments do not attempt view loading');
assert.equal(codec.read('#overarcher-other=anything', payload, model), null);
for (const kinds of [null, []]) {
  const restored = codec.read(codec.write('', payload, {...state, kinds}, null, camera), payload, model);
  assert.deepEqual(plain(restored.state.kinds), kinds, 'All kinds and hierarchy-only remain distinct');
}
for (const inspected of [null, {node: 'nested ü#?%&='}, {node: '@self'}, {unresolved: true}]) {
  assert.deepEqual(plain(codec.read(codec.write('', payload, state, inspected, camera), payload, model).selection), inspected);
}
const parts = hash.split('&'), encoded = parts.at(-1).slice('overarcher='.length);
const original = JSON.parse(Buffer.from(encoded, 'base64url').toString());
const forged = mutate => {
  const value = structuredClone(original);
  mutate(value);
  return '#overarcher=' + Buffer.from(JSON.stringify(value)).toString('base64url');
};
const rejects = (value, label, expected = /saved view/) => assert.throws(() => codec.read(value, payload, model), expected, label);
rejects('#overarcher=' + encoded + '&overarcher=' + encoded, 'Duplicate state rejected');
rejects('#overarcher', 'Bare state field rejected');
rejects('#overarcher=%ZZ', 'Malformed percent encoding rejected');
rejects('#overarcher=a', 'Malformed base64 length rejected');
rejects('#overarcher=_w', 'Invalid UTF-8 rejected');
rejects('#overarcher=' + Buffer.from('not JSON').toString('base64url'), 'Invalid JSON rejected');
rejects('#overarcher=' + 'a'.repeat(1024 * 1024), 'Oversized URL rejected', /too large/);
rejects(forged(v => v.version = 99), 'Unknown future version rejected', /unsupported/);
rejects(forged(v => v.snapshot = 'b'.repeat(64)), 'Different snapshot rejected', /different source snapshot/);
for (const [label, mutation] of [
  ['unknown top-level fields', v => v.token = 'never stored'],
  ['missing state field', v => delete v.state.expanded],
  ['unknown scope', v => v.state.scope = 'constructor'],
  ['unknown expanded ID', v => v.state.expanded = ['__proto__']],
  ['non-array expansion', v => v.state.expanded = {}],
  ['unknown removal', v => v.state.viewRemoved = ['gone']],
  ['invalid pattern', v => v.state.patterns = [123]],
  ['invalid kind', v => v.state.kinds = ['not-a-kind']],
  ['missing context', v => v.state.context = null],
  ['wrong context owner', v => v.state.context.scope = 'neighbor'],
  ['unknown context boundary', v => v.state.context.boundary_nodes = ['gone']],
  ['unknown incoming ID', v => v.state.context.incoming = ['gone']],
  ['invalid context direction', v => v.state.context.open = ['sideways']],
  ['unknown selection', v => v.selection = {node: 'constructor'}],
  ['extra selection key', v => v.selection = {node: 'inside', edge: '[]'}],
  ['malformed edge', v => v.selection = {edge: '['}],
  ['unknown edge endpoint', v => v.selection = {edge: '["inside","gone"]'}],
  ['invalid unresolved selection', v => v.selection = {unresolved: false}],
  ['nonfinite camera', v => v.camera.x = Infinity],
  ['camera string', v => v.camera.x = '1'],
  ['zero width', v => v.camera.width = 0],
  ['negative height', v => v.camera.height = -1],
  ['camera arithmetic overflow', v => {v.camera.x = Number.MAX_VALUE; v.camera.width = Number.MAX_VALUE;}],
  ['camera ratio overflow', v => {v.camera.width = Number.MAX_VALUE; v.camera.height = Number.MIN_VALUE;}],
  ['SVG coordinate overflow', v => v.camera.x = 1e39],
  ['SVG negative coordinate overflow', v => v.camera.y = -1e39],
  ['SVG width overflow', v => v.camera.width = 1e39],
  ['SVG height underflow', v => v.camera.height = 1e-50],
  ['SVG width underflow', v => v.camera.width = 1e-50],
  ['SVG horizontal span overflow', v => {v.camera.x = 2e38; v.camera.width = 2e38;}],
  ['SVG vertical span overflow', v => {v.camera.y = -2e38; v.camera.height = 2e38;}],
  ['SVG ratio overflow', v => {v.camera.width = 1e30; v.camera.height = 1e-30;}],
]) rejects(forged(mutation), label);
for (const validCamera of [
  {x: -Math.PI, y: Math.E, width: 1234.567890123, height: 987.654321098},
  {x: -1e30, y: 1e30, width: 1e30, height: 1e30},
  {x: 0, y: 0, width: 1e-30, height: 1e-30},
]) {
  const restored = codec.read(codec.write('', payload, state, selection, validCamera), payload, model);
  assert.deepEqual(plain(restored.camera), validCamera, 'Valid SVG camera values retain exact original doubles');
}
assert.throws(() => codec.write('', payload, state, selection, {...camera, width: 1e39}), /SVG display range/, 'Writes also reject cameras that SVG cannot represent');
const authPayload = {...payload, source_navigation: {endpoint: '/secret/open-source', token: 'session-credential'}, initial: {scope: 'elsewhere'}};
assert.equal(codec.write(hash, authPayload, state, selection, camera), hash, 'Credentials and initial options never enter a saved view');
assert.equal(codec.write('#overarcher=bad&keep=%FF&overarcher=duplicate', payload, state, selection, camera), '#overarcher=' + encoded + '&keep=%FF', 'New saves replace invalid/duplicate state while preserving unrelated values');

if (process.argv[2]) {
  const binary = resolve(process.argv[2]);
  const page = options => execFileSync(binary, ['docs/examples/explorer/fixture', '--format', 'html', ...options], {cwd: root, encoding: 'utf8'});
  const embedded = html => JSON.parse(html.match(/<script id="snapshot" type="application\/json">([\s\S]*?)<\/script>/)[1]);
  const first = page([]), second = page(['--level', 'dep_demo:lib:dep_demo', '--focus', 'search', '--context', 'both', '--kinds', 'struct']);
  const a = embedded(first), b = embedded(second);
  assert.match(a.snapshot_id, /^[a-f0-9]{64}$/, 'HTML includes SHA-256 source-snapshot identity');
  assert.equal(a.snapshot_id, b.snapshot_id, 'Generated initial view does not change snapshot identity');
  const other = embedded(execFileSync(binary, ['tests/fixtures/dependencies/lib.rs', '--format', 'html'], {cwd: root, encoding: 'utf8'}));
  assert.notEqual(a.snapshot_id, other.snapshot_id, 'Different source facts produce a different snapshot identity');
  assert.ok(first.includes('const OverarcherViewUrl ='), 'HTML embeds the real view codec');
  assert.equal(first.includes('/* VIEW_URL */'), false);
  const json = JSON.parse(execFileSync(binary, ['docs/examples/explorer/fixture', '--format', 'json', '--all'], {cwd: root, encoding: 'utf8'}));
  assert.equal(Object.hasOwn(json, 'snapshot_id'), false, 'HTML-private identity does not change JSON contract');
}
process.stdout.write('View URL codec checks passed: exact state round trips, Unicode, stable fragments, malformed/stale payloads, camera validation and private snapshot identity.\n');
