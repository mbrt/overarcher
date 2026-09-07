// Run against a freshly built CLI; see docs/projection-conformance.md.
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {cpSync, mkdtempSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';

assert.equal(process.argv.length, 3, 'Usage: node tests/projection_conformance.mjs PATH_TO_OVERARCHER_BINARY');
const binary = resolve(process.argv[2]);
const fixture = mkdtempSync(join(tmpdir(), 'overarcher-projection-'));
const here = dirname(fileURLToPath(import.meta.url));

// Object key and collection order are irrelevant; evidence multiplicity is not.
function canonical(value) {
  if (Array.isArray(value)) return Array.from(value, canonical);
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.keys(value).sort().map(key => [key, canonical(value[key])]));
  }
  return value;
}
const key = value => JSON.stringify(canonical(value));
const sorted = values => [...values].map(canonical).sort((a, b) => key(a) < key(b) ? -1 : key(a) > key(b) ? 1 : 0);
const equal = (actual, expected, label) => assert.deepEqual(canonical(actual), canonical(expected), label);

function command(args, succeeds = true) {
  const result = spawnSync(binary, [fixture, ...args], {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
  assert.ifError(result.error);
  if (succeeds) assert.equal(result.status, 0, `${args.join(' ')}: ${result.stderr}`);
  else assert.notEqual(result.status, 0, `Expected CLI rejection: ${args.join(' ')}`);
  return result;
}

function json(args = []) {
  return JSON.parse(command(['--format', 'json', ...args]).stdout);
}

function html(args = []) {
  const page = command(['--format', 'html', ...args]).stdout;
  const payload = page.match(/<script id="snapshot" type="application\/json">([\s\S]*?)<\/script>/);
  assert.ok(payload, 'HTML embeds the JSON snapshot');
  const scripts = [...page.matchAll(/<script>([\s\S]*?)<\/script>/g)];
  const modelScript = scripts.find(([, script]) => script.includes('const OverarcherModel ='));
  assert.ok(modelScript, 'HTML embeds the real pure projection module');
  return {
    payload: JSON.parse(payload[1]),
    model: runInNewContext(`${modelScript[1]}\nOverarcherModel;`, {}, {timeout: 5000}),
  };
}

function observations(ids, evidence) {
  return sorted(ids.map(id => {
    assert.ok(Object.hasOwn(evidence, id), `Missing evidence ${id}`);
    return evidence[id];
  }));
}

function relationships(links, evidence) {
  return sorted(links.map(link => ({
    from: link.from, to: link.to, kind: link.kind,
    evidence: observations(link.evidence, evidence),
  })));
}

function compare(cli, projection, snapshot, patterns, label) {
  equal(snapshot.elements[projection.scope], cli.scope, `${label}: scope and source`);
  if (cli.dependencies) {
    equal(projection.dependencies, cli.dependencies, `${label}: captured dependency selection`);
    equal(projection.roots, cli.roots, `${label}: projection roots preserve element parents`);
  }
  equal(sorted([...projection.visible].map(id => snapshot.elements[id])), sorted(cli.blocks), `${label}: blocks and source`);
  equal(sorted(projection.expanded), sorted(cli.expanded), `${label}: expanded ancestors`);
  equal(relationships(projection.links, snapshot.uses), relationships(cli.relationships, cli.evidence), `${label}: relationship evidence`);
  const ids = new Set([...projection.links.flatMap(link => link.evidence), ...projection.unresolved]);
  equal(sorted([...ids].map(id => snapshot.uses[id])), sorted(Object.values(cli.evidence)), `${label}: selected evidence`);
  equal({
    internal_observations: projection.hidden.length,
    unresolved_observations: projection.unresolved.length,
    notes: snapshot.limitations.length,
    complete: false,
  }, cli.coverage, `${label}: coverage`);
  equal(snapshot.limitations, cli.limitations, `${label}: extraction limitations`);
  equal({
    patterns, matched_roots: projection.matchedRoots,
    removed_elements: projection.removed.size, removed_observations: projection.removedObservations,
  }, cli.exclusions || {patterns: [], matched_roots: [], removed_elements: 0, removed_observations: 0}, `${label}: exclusions`);

  // Browser pairs combine kinds and supply the arrow inspector's evidence.
  // Compare the complete observation multiset, not only its length.
  const pairs = new Map();
  for (const link of cli.relationships) {
    const id = key([link.from, link.to]);
    if (!pairs.has(id)) pairs.set(id, {from: link.from, to: link.to, kinds: {}, evidence: []});
    pairs.get(id).kinds[link.kind] = link.evidence.length;
    pairs.get(id).evidence.push(...observations(link.evidence, cli.evidence));
  }
  equal(
    sorted(projection.pairs.map(pair => ({from: pair.from, to: pair.to, kinds: pair.kinds, evidence: observations(pair.evidence, snapshot.uses)}))),
    sorted([...pairs.values()].map(pair => ({...pair, evidence: sorted(pair.evidence)}))),
    `${label}: diagram pair evidence`,
  );
}

const reader = 'reader:lib:reader';
const provider = 'provider:lib:provider';
const record = `${provider}::api::Record`;
const run = `${reader}::Reader::run`;
const scenarios = [
  {name: 'initial collapsed'},
  {name: 'package expansion', expand: ['package:reader']},
  {name: 'deep expansion opens ancestors', expand: [`${reader}::Reader`]},
  {name: 'multiple expansions and target members', expand: [`${reader}::Reader`, record]},
  {name: 'focused crate with surrounding context', scope: reader},
  {name: 'focused module with incoming and outgoing uses', scope: `${provider}::api`},
  {name: 'focused type with source members', scope: `${reader}::Reader`},
  {name: 'focused method with self endpoint', scope: run},
  {name: 'focused target method with incoming uses', scope: `${record}::read`},
  {name: 'package name exclusion', patterns: ['provider']},
  {name: 'source field exclusion', patterns: [`${reader}::Reader::record`]},
  {name: 'source method exclusion', patterns: [run]},
  {name: 'target method exclusion', patterns: [`${record}::read`]},
  {name: 'module suffix exclusion', patterns: ['api::Record']},
  {name: 'wildcard spanning paths', patterns: ['*::detail*']},
  {name: 'single Unicode character wildcard', patterns: ['?elta']},
  {name: 'case-sensitive unmatched pattern', patterns: ['record']},
  {name: 'literal brackets do not form a character class', patterns: ['[R]ecord']},
  {name: 'unmatched pattern', patterns: ['absent*']},
  {name: 'union and duplicate patterns', patterns: ['unrelated', `${record}::read`, 'unrelated']},
  {name: 'overlapping roots', patterns: [`${provider}::api`, record]},
  {name: 'exclusions after expansion', expand: [`${reader}::Reader`, record], patterns: ['detail', 'nested']},
  {name: 'focused filtered view', scope: reader, patterns: [`${record}::read`]},
  {name: 'workspace root preserved', patterns: ['workspace']},
  {name: 'all contents excluded', patterns: ['*']},
];

try {
  cpSync(join(here, 'fixtures', 'projection'), fixture, {recursive: true});
  const snapshot = json(['--all']).snapshot;
  const initial = html();
  equal(initial.payload.snapshot, snapshot, 'HTML and CLI use the same complete snapshot');
  const indexed = initial.model.index(snapshot);
  const state = (scope = 'workspace', expanded = [], patterns = []) => ({scope, expanded: new Set(expanded), patterns});

  // Guard against a vacuous fixture when extraction changes.
  assert.ok(snapshot.uses.some(use => use.target_member && use.member), 'Fixture has source and target members');
  assert.ok(snapshot.uses.some(use => !use.to), 'Fixture has unresolved observations');
  const duplicates = snapshot.uses.filter(use => use.kind === 'call' && use.spelling === 'Record::read');
  assert.equal(duplicates.length, 2, 'Fixture retains two same-line calls');
  equal(duplicates[0], duplicates[1], 'Duplicate calls have identical evidence records');
  const base = initial.model.project(indexed, state());
  assert.ok(base.hidden.length > 0 && base.links.length > 0 && base.unresolved.length > 0, 'Collapsed fixture exercises hidden, crossing, and unresolved observations');

  for (const scenario of scenarios) {
    const {name, scope = 'workspace', expand = [], patterns = []} = scenario;
    const args = ['--level', scope];
    for (const id of expand) args.push('--expand', id);
    for (const pattern of patterns) args.push('--exclude', pattern);
    const detailed = json([...args, '--details']);
    const compact = json(args);
    const page = html(args);
    equal(page.payload.snapshot, snapshot, `${name}: exclusions retain the embedded snapshot`);
    equal(page.payload.initial.patterns, patterns, `${name}: initial filters`);
    equal(page.payload.initial.scope, scope, `${name}: initial scope`);
    const browser = page.model.project(page.model.index(page.payload.snapshot), {
      ...page.payload.initial, expanded: new Set(page.payload.initial.expanded),
    });
    compare(detailed, browser, snapshot, patterns, name);
    // Also exercise direct interaction state, including deep IDs without expanded ancestors.
    compare(detailed, initial.model.project(indexed, state(scope, expand, patterns)), snapshot, patterns, `${name}, direct state`);
    equal(sorted(compact.relationships), sorted(detailed.relationships.map(link => ({from: link.from, to: link.to, kind: link.kind, observations: link.evidence.length}))), `${name}: compact counts`);
    equal(compact.coverage, detailed.coverage, `${name}: compact coverage`);
    assert.ok(!Object.hasOwn(compact, 'evidence'), `${name}: CLI evidence is opt-in`);
    console.log(`PASS ${name}`);
  }

  const dependencyScenarios = [
    {name: 'outgoing packages ignore unused imports and declarations', selected: 'package:reader', roots: ['package:provider', 'package:reader']},
    {name: 'package expansion adds no dependency hop', selected: 'package:reader', later: [reader, provider], roots: ['package:provider', 'package:reader']},
    {name: 'selected source already expanded', selected: 'package:reader', expand: [reader], roots: ['package:provider', 'package:reader']},
    {name: 'types keep their displayed boundary', selected: `${reader}::Reader`, expand: [reader, `${provider}::api`], roots: [record, `${reader}::Reader`]},
    {name: 'mixed expanded targets retain nested boundaries', selected: `${reader}::Reader`, expand: [reader, record], later: [record, `${reader}::Reader`], roots: [record, `${record}::read`, `${reader}::Reader`]},
    {name: 'self boundary keeps the original scope identity', selected: `${reader}::nested`, scope: reader, kinds: [], later: [reader], roots: ['@outside', reader, `${reader}::nested`]},
    {name: 'focused source keeps surrounding context', selected: `${reader}::Reader`, scope: reader, roots: ['@outside', `${reader}::Reader`]},
    {name: 'focused scope can select its own subtree', selected: reader, scope: reader, roots: ['@outside', reader]},
    {name: 'hidden members retain outgoing evidence', selected: 'package:reader', kinds: ['struct'], later: [reader, record], roots: ['package:provider', 'package:reader']},
    {name: 'excluded source member removes evidence', selected: 'package:reader', patterns: [run], roots: ['package:provider', 'package:reader']},
    {name: 'excluded target leaves selected component only', selected: 'package:reader', patterns: ['provider'], roots: ['package:reader']},
    {name: 'unresolved source without dependencies', selected: 'package:unrelated', roots: ['package:unrelated']},
  ];
  for (const scenario of dependencyScenarios) {
    const {name, selected, scope = 'workspace', expand = [], later = [], patterns = [], kinds = null, roots} = scenario;
    const args = ['--level', scope, '--dependencies', selected];
    if (expand.length) args.push('--expand', ...expand);
    if (later.length) args.push('--dependency-expand', ...later);
    if (patterns.length) args.push('--exclude', ...patterns);
    if (kinds) args.push('--kinds', ...(kinds.length ? kinds : ['none']));
    const cli = json([...args, '--details']), page = html(args);
    const browser = page.model.project(page.model.index(snapshot), {...page.payload.initial, expanded: new Set(page.payload.initial.expanded)});
    compare(cli, browser, snapshot, patterns, name);
    equal(cli.dependencies.components, roots, `${name}: selected and actual outgoing boundaries`);
    equal(sorted(cli.dependencies.starting_expanded), sorted(initial.model.project(indexed, {...state(scope, expand, patterns), kinds}).expanded), `${name}: starting projection captured before collapse`);
    equal(page.payload.snapshot, snapshot, `${name}: full snapshot remains immutable`);
    const starting = {...state(scope, expand, patterns), kinds};
    const captured = initial.model.captureDependencies(indexed, starting, selected);
    compare(cli, initial.model.project(indexed, {...starting, dependencies: captured, expanded: new Set(later)}), snapshot, patterns, `${name}, browser action`);
    const compact = json(args);
    equal(compact.dependencies, cli.dependencies, `${name}: compact selection metadata`);
    equal(sorted(compact.relationships), sorted(cli.relationships.map(link => ({from: link.from, to: link.to, kind: link.kind, observations: link.evidence.length}))), `${name}: compact counts`);
    for (const format of ['text', 'mermaid']) {
      const rendered = command([...args, '--format', format]).stdout;
      for (const block of cli.blocks) assert.ok(rendered.includes(block.name), `${name}: ${format} includes ${block.id}`);
      if (format === 'mermaid') for (const id of cli.roots.filter(id => !id.startsWith('@'))) {
        const node = snapshot.elements[id];
        assert.equal(rendered.split(node.name + ' (' + node.kind + ')').length - 1, 1, `${name}: ${id} drawn exactly once`);
      }
    }
    console.log(`PASS dependency ${name}`);
  }
  // A later filter changes observations, but never follows another dependency hop.
  const captured = initial.model.captureDependencies(indexed, state(), 'package:reader');
  const frozen = { ...state(), dependencies: captured };
  const hiddenTarget = initial.model.project(indexed, {...frozen, patterns: ['provider']});
  equal(hiddenTarget.roots, ['package:reader'], 'excluded captured component disappears');
  equal(hiddenTarget.dependencies, captured, 'filters retain the capture for restoration');
  equal(initial.model.project(indexed, frozen).roots, ['package:provider', 'package:reader'], 'clearing filters restores captured components');
  const typeStarting = state('workspace', [reader, `${provider}::api`]);
  const typeCapture = initial.model.captureDependencies(indexed, typeStarting, `${reader}::Reader`);
  const typeState = {...typeStarting, expanded: new Set(), dependencies: typeCapture};
  const typeView = initial.model.project(indexed, typeState);
  const hiddenTypes = initial.model.project(indexed, {...typeState, kinds: [], expanded: new Set([reader, `${provider}::api`])});
  equal(hiddenTypes.roots, [`${provider}::api`, reader], 'hiding captured types maps boxes to their containing hierarchy');
  equal(sorted(hiddenTypes.visible), sorted(hiddenTypes.roots), 'hidden captured roots do not expose unrelated siblings');
  equal(hiddenTypes.dependencies, typeCapture, 'kind changes preserve component membership');
  const selectedEvidence = view => sorted([...new Set([...view.links.flatMap(link => link.evidence), ...view.unresolved, ...view.hidden])].map(id => snapshot.uses[id]));
  equal(selectedEvidence(hiddenTypes), selectedEvidence(typeView), 'hiding captured kinds retains every selected observation');
  const normalKindsArgs = ['--level', 'workspace', '--expand', record, '--kinds', 'struct', '--details'];
  compare(json(normalKindsArgs), initial.model.project(indexed, {...state('workspace', [record]), kinds: ['struct']}), snapshot, [], 'deep expansion opens ancestors when requested member boxes are hidden');
  assert.throws(() => initial.model.captureDependencies(indexed, state(), record), /displayed/, 'hidden source must first be displayed');
  console.log(`${dependencyScenarios.length} dependency conformance scenarios passed.`);

  // Interactive state deliberately recovers where strict CLI selection rejects.
  for (const hidden of [record, `${provider}::api`]) {
    const args = ['--level', record, '--exclude', hidden];
    assert.match(command(['--format', 'json', ...args], false).stderr, /was excluded/);
    const page = html(args);
    const browser = page.model.project(page.model.index(page.payload.snapshot), {...page.payload.initial, expanded: new Set()});
    const parent = hidden === record ? `${provider}::api` : provider;
    assert.equal(browser.scope, parent, 'Browser falls back to nearest surviving ancestor');
    compare(json(['--level', parent, '--exclude', hidden, '--details']), browser, snapshot, [hidden], 'excluded focus fallback');
  }
  const excludedExpansion = ['--expand', record, '--exclude', record];
  assert.match(command(['--format', 'json', ...excludedExpansion], false).stderr, /no element/);
  const page = html(excludedExpansion);
  const browser = page.model.project(page.model.index(page.payload.snapshot), {...page.payload.initial, expanded: new Set(page.payload.initial.expanded)});
  // HTML's validated initial state already includes ancestors. Surviving ancestors
  // with children remain open; api becomes empty when its only child is excluded.
  compare(json(['--expand', provider, '--exclude', record, '--details']), browser, snapshot, [record], 'excluded expansion retains initialized ancestors');

  const leaf = `${reader}::Reader::record`;
  for (const format of ['json', 'html']) {
    assert.match(command(['--format', format, '--expand', leaf], false).stderr, /no children/);
    assert.match(command(['--format', format, '--level', 'missing-id'], false).stderr, /no element/);
  }
  compare(json(['--details']), initial.model.project(indexed, state('missing-id', [leaf, 'missing-id'])), snapshot, [], 'stale dynamic state recovers');
  // Filtering is reversible and must not mutate the indexed snapshot.
  initial.model.project(indexed, state('workspace', [], ['*']));
  compare(json(['--details']), initial.model.project(indexed, state()), snapshot, [], 'clearing filters restores evidence');
  equal(initial.payload.snapshot, snapshot, 'Projection leaves snapshot immutable');
  console.log(`PASS intentional selection differences and reversible filters\n${scenarios.length} conformance scenarios passed; no projection drift detected.`);
} finally {
  rmSync(fixture, {recursive: true, force: true});
}
