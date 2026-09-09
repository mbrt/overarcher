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
let fixtureInput = fixture;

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
  const result = spawnSync(binary, [fixtureInput, ...args], {encoding: 'utf8', maxBuffer: 8 * 1024 * 1024});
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
  equal(projection.roots, cli.roots, `${label}: projection roots`);
  equal(projection.removalRoots, cli.view_removed, `${label}: view-only removal roots`);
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

  const contextScenarios = [
    {name: 'package focus, contexts collapsed', focus: 'package:reader'},
    {name: 'outgoing package boundaries', focus: 'package:reader', open: 'outgoing', outgoing: ['package:provider']},
    {name: 'package contents expansion adds no hop', focus: 'package:reader', open: 'outgoing', later: [provider]},
    {name: 'source already expanded', focus: 'package:reader', expand: [reader], open: 'both'},
    {name: 'displayed type boundary', focus: `${reader}::Reader`, expand: [reader, `${provider}::api`], open: 'outgoing', outgoing: [record]},
    {name: 'overlapping target roots', focus: `${reader}::Reader`, expand: [reader, record], open: 'both', later: [record], outgoing: [record, `${record}::read`]},
    {name: 'direct level uses real containing boundaries', scope: reader, open: 'outgoing', outgoing: ['package:provider']},
    {name: 'incoming users', scope: `${provider}::api`, open: 'incoming'},
    {name: 'both directions', scope: `${provider}::api`, open: 'both'},
    {name: 'hidden kinds retain uses', focus: 'package:reader', open: 'outgoing', kinds: ['struct'], later: [record]},
    {name: 'source exclusion', focus: 'package:reader', open: 'both', patterns: [run]},
    {name: 'target exclusion', focus: 'package:reader', open: 'both', patterns: ['provider']},
    {name: 'unresolved source', focus: 'package:unrelated', open: 'both'},
  ];
  for (const scenario of contextScenarios) {
    const {name, focus, scope = 'workspace', expand = [], later = [], patterns = [], kinds = null, open} = scenario;
    const args = ['--level', scope];
    if (focus) args.push('--focus', focus);
    if (expand.length) args.push('--expand', ...expand);
    if (later.length) args.push('--context-expand', ...later);
    if (patterns.length) args.push('--exclude', ...patterns);
    if (kinds) args.push('--kinds', ...(kinds.length ? kinds : ['none']));
    if (open) args.push('--context', open);
    const cli = json([...args, '--details']), page = html(args);
    const browser = page.model.project(page.model.index(snapshot), {...page.payload.initial, expanded: new Set(page.payload.initial.expanded)});
    compare(cli, browser, snapshot, patterns, name);
    equal(cli.context, browser.context, `${name}: full capture metadata`);
    if (scenario.outgoing) equal(cli.context.outgoing, scenario.outgoing, `${name}: exact outgoing boundaries`);
    const starting = {...state(scope, expand, patterns), kinds};
    const before = initial.model.project(indexed, starting);
    const captured = focus ? initial.model.captureContext(indexed, starting, focus) : before.context;
    captured.open = !open ? [] : open === 'both' ? ['incoming', 'outgoing'] : [open];
    const selectedScope = focus || scope;
    const sourceExpansion = [...before.expanded].filter(id => indexed.ancestors.get(id)?.includes(selectedScope));
    const interaction = initial.model.project(indexed, {...starting, scope: selectedScope, context: captured, expanded: new Set([...sourceExpansion, ...later])});
    compare(cli, interaction, snapshot, patterns, `${name}, browser action`);
    equal(page.payload.snapshot, snapshot, `${name}: embedded snapshot unchanged`);
    const compact = json(args);
    equal(compact.context, cli.context, `${name}: compact capture`);
    equal(sorted(compact.relationships), sorted(cli.relationships.map(link => ({from: link.from, to: link.to, kind: link.kind, observations: link.evidence.length}))), `${name}: compact counts`);
    for (const format of ['text', 'mermaid']) {
      const rendered = command([...args, '--format', format]).stdout;
      for (const block of cli.blocks) assert.ok(rendered.includes(block.name), `${name}: ${format} includes ${block.id}`);
      if (format === 'mermaid') for (const id of cli.roots.filter(id => !id.startsWith('@'))) {
        const node = snapshot.elements[id];
        assert.equal(rendered.split(node.name + ' (' + node.kind + ')').length - 1, 1, `${name}: ${id} rendered once`);
      }
    }
    console.log(`PASS context ${name}`);
  }
  const captured = initial.model.captureContext(indexed, state(), 'package:reader');
  captured.open = ['outgoing'];
  const frozen = {...state('package:reader'), context: captured};
  const hidden = initial.model.project(indexed, {...frozen, patterns: ['provider']});
  assert.ok(!hidden.visible.has('package:provider'));
  equal(hidden.context, captured, 'exclusion preserves capture for restoration');
  assert.ok(initial.model.project(indexed, frozen).visible.has('package:provider'));
  const normalKindsArgs = ['--level', 'workspace', '--expand', record, '--kinds', 'struct', '--details'];
  compare(json(normalKindsArgs), initial.model.project(indexed, {...state('workspace', [record]), kinds: ['struct']}), snapshot, [], 'deep expansion opens ancestors when member boxes are hidden');
  console.log(`${contextScenarios.length} focused-context conformance scenarios passed.`);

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
  // A second source fixture exercises a component that participates in both
  // directions, plus an incoming-only user and a transitive-only dependency.
  fixtureInput = join(here, 'fixtures', 'dependencies', 'lib.rs');
  const sharedPage = html(['--level', 'crate']);
  const sharedSnapshot = sharedPage.payload.snapshot, sharedModel = sharedPage.model, sharedIndex = sharedModel.index(sharedSnapshot);
  const seed = {...sharedPage.payload.initial, expanded: new Set(sharedPage.payload.initial.expanded)};
  const selected = 'crate::selected', dependency = 'crate::dependency';
  const context = sharedModel.captureContext(sharedIndex, seed, selected);
  equal(context.incoming, ['crate::consumer', dependency], 'shared neighbor appears in incoming capture');
  equal(context.outgoing, [dependency], 'only observed direct outgoing neighbor is captured');
  for (const open of [[], ['incoming'], ['outgoing'], ['incoming', 'outgoing']]) {
    const current = {...seed, scope: selected, context: {...context, open}, expanded: new Set()};
    const projected = sharedModel.project(sharedIndex, current);
    const args = ['--level', 'crate', '--focus', selected, '--details'];
    for (const side of open) args.push('--context', side);
    compare(json(args), projected, sharedSnapshot, [], `shared neighbor, ${open.join('+') || 'collapsed'}`);
    assert.equal([...projected.visible].filter(id => id === dependency).length, open.length ? 1 : 0);
    if (!open.includes('incoming')) assert.ok(projected.links.some(link => link.from === '@incoming'));
    if (!open.includes('outgoing')) assert.ok(projected.links.some(link => link.to === '@outgoing'));
    if (open.includes('incoming')) assert.ok(projected.links.some(link => link.from === dependency && link.to === `${selected}::Selected`));
    if (open.includes('outgoing')) assert.ok(projected.links.some(link => link.from === `${selected}::Selected` && link.to === dependency));
  }
  const bothState = {...seed, scope: selected, context: {...context, open: ['incoming', 'outgoing']}, expanded: new Set([dependency])};
  const beforeCollapse = sharedModel.project(sharedIndex, bothState);
  const regrouped = sharedModel.project(sharedIndex, {...bothState, context: {...context, open: ['outgoing']}});
  assert.ok(regrouped.visible.has(dependency) && regrouped.expanded.has(dependency), 'closing incoming preserves shared outgoing component and its expansion');
  assert.ok(regrouped.links.some(link => link.from === '@incoming'));
  assert.ok(!regrouped.visible.has('crate::consumer') && !regrouped.visible.has('crate::transitive'));
  const selectedEvidence = view => sorted([...new Set([...view.links.flatMap(link => link.evidence), ...view.unresolved, ...view.hidden])].map(id => sharedSnapshot.uses[id]));
  // Closing incoming removes only the incoming-only component's internal detail;
  // each original crossing observation still has exactly one displayed owner.
  const crossings = view => sorted(view.links.flatMap(link => link.evidence).filter(id => sharedIndex.ancestors.get(sharedSnapshot.uses[id].member || sharedSnapshot.uses[id].from)?.includes(selected) || sharedIndex.ancestors.get(sharedSnapshot.uses[id].target_member || sharedSnapshot.uses[id].to)?.includes(selected)).map(id => sharedSnapshot.uses[id]));
  equal(crossings(regrouped), crossings(beforeCollapse), 'independent collapse preserves crossing evidence multiplicity');
  const hiddenKinds = sharedModel.project(sharedIndex, {...bothState, kinds: ['struct']});
  equal(selectedEvidence(hiddenKinds), selectedEvidence(beforeCollapse), 'hidden functions retain full evidence');
  const hiddenRoot = sharedModel.project(sharedIndex, {...bothState, patterns: ['dependency']});
  assert.ok(!hiddenRoot.visible.has(dependency));
  equal(hiddenRoot.context, bothState.context, 'filters do not recapture');
  assert.ok(sharedModel.project(sharedIndex, bothState).visible.has(dependency), 'clearing filters restores shared neighbor');
  const storageContext = sharedModel.captureContext(sharedIndex, bothState, dependency);
  assert.ok(storageContext.outgoing.includes('crate::transitive'), 'explicit refocus captures the next scope neighborhood');
  const storageView = sharedModel.project(sharedIndex, {...bothState, scope: dependency, context: {...storageContext, open: ['outgoing']}});
  assert.ok(storageView.visible.has('crate::transitive'), 'next neighbor appears only after explicit refocus and context disclosure');
  const typeContext = sharedModel.captureContext(sharedIndex, {...seed, expanded: new Set([dependency])}, selected);
  const typeState = {...seed, scope: selected, context: {...typeContext, open: ['outgoing']}, expanded: new Set()};
  assert.ok(sharedModel.project(sharedIndex, typeState).visible.has(`${dependency}::Dependency`));
  const hiddenTypeRoot = sharedModel.project(sharedIndex, {...typeState, kinds: []});
  assert.ok(hiddenTypeRoot.visible.has(dependency) && !hiddenTypeRoot.visible.has(`${dependency}::Dependency`));
  equal(hiddenTypeRoot.context, typeState.context, 'hiding a captured type changes its containing box, not membership');
  assert.ok(!hiddenTypeRoot.visible.has('crate::unrelated'));
  const removalCases = [
    {name: 'shared whole neighbor', remove: [dependency]},
    {name: 'focused child', remove: [`${selected}::Selected`]},
    {name: 'focused expanded member', remove: [`${selected}::Selected::value`], expand: [`${selected}::Selected`]},
    {name: 'expanded neighbor contents', remove: [`${dependency}::Dependency`], later: [dependency]},
    {name: 'overlapping removals', remove: [dependency, `${dependency}::Dependency`, `${selected}::helper`]},
    {name: 'all focused contents', remove: [`${selected}::Selected`, `${selected}::helper`, `${selected}::unresolved`]},
    {name: 'hidden function kinds', remove: [`${selected}::Selected`], kinds: ['struct']},
    {name: 'exclusion remains separate', remove: [dependency], patterns: [`${selected}::helper`]},
    {name: 'excluded removed root', remove: [dependency], patterns: [dependency]},
  ];
  for (const scenario of removalCases) for (const dismissed of [[], ['incoming'], ['outgoing'], ['incoming', 'outgoing']]) {
    const {name, remove, expand = [], later = [], kinds = null, patterns = []} = scenario;
    const args = ['--level', 'crate', '--focus', selected, '--context', 'both', '--remove', ...remove];
    if (expand.length) args.push('--expand', ...expand);
    if (later.length) args.push('--context-expand', ...later);
    if (kinds) args.push('--kinds', ...kinds);
    if (patterns.length) args.push('--exclude', ...patterns);
    for (const side of dismissed) args.push('--dismiss-context', side);
    const label = `${name}, dismissed ${dismissed.join('+') || 'none'}`;
    const cli = json([...args, '--details']), generated = html(args);
    const pageState = {...generated.payload.initial, expanded: new Set(generated.payload.initial.expanded)};
    compare(cli, generated.model.project(sharedIndex, pageState), sharedSnapshot, patterns, label);
    equal(generated.payload.snapshot, sharedSnapshot, `${label}: view actions retain snapshot`);
    const start = {...seed, expanded: new Set(expand), patterns, kinds};
    const captured = sharedModel.captureContext(sharedIndex, start, selected);
    const interaction = {...start, scope: selected, context: {...captured, open: ['incoming', 'outgoing'], dismissed}, expanded: new Set([...expand, ...later]), viewRemoved: new Set(remove)};
    const projected = sharedModel.project(sharedIndex, interaction);
    compare(cli, projected, sharedSnapshot, patterns, `${label}, direct interaction`);
    equal(projected.context, cli.context, `${label}: dismissal metadata`);
    equal(json(args).view_removed, cli.view_removed, `${label}: compact removal metadata`);
    for (const side of dismissed) assert.ok(!projected.roots.includes(`@${side}`), `${label}: dismissed direction has no node`);
    assert.ok(!projected.visible.has('crate::transitive'), `${label}: removal follows no extra hop`);
  }
  const partial = {...bothState, viewRemoved: new Set([dependency, `${selected}::Selected::value`])};
  const beforeReveal = sharedModel.project(sharedIndex, partial);
  equal(crossings(beforeReveal), crossings(beforeCollapse), 'removing shared neighbor preserves every crossing observation once');
  for (const side of ['incoming', 'outgoing']) {
    const restore = sharedModel.contextRemovalRoots(sharedIndex, partial, side);
    equal(restore, [dependency], `${side} restores its neighbor, leaving focused contents removed`);
    const revealed = sharedModel.project(sharedIndex, {...partial, viewRemoved: new Set([...partial.viewRemoved].filter(id => !restore.includes(id)))});
    assert.ok(revealed.visible.has(dependency), 'opening partial context restores the shared real neighbor');
    equal(crossings(revealed), crossings(beforeCollapse), 'reveal preserves crossing evidence');
  }
  const removedKindAncestor = {...typeState, kinds: [], viewRemoved: new Set([dependency])};
  assert.ok(!sharedModel.project(sharedIndex, removedKindAncestor).visible.has(dependency), 'removal prevents kind-fallback ancestor resurrection');
  equal(sharedModel.contextRemovalRoots(sharedIndex, removedKindAncestor, 'outgoing'), [dependency], 'context restoration reaches kind-fallback ancestor');
  const removedNested = {...typeState, context: {...typeContext, open: ['outgoing']}, viewRemoved: new Set([`${dependency}::Dependency::read`])};
  equal(sharedModel.contextRemovalRoots(sharedIndex, removedNested, 'outgoing'), [`${dependency}::Dependency::read`], 'context can restore removed disclosed contents');
  const newFocus = sharedModel.captureContext(sharedIndex, {...partial, context: {...partial.context, dismissed: ['incoming']}}, dependency);
  equal(newFocus.dismissed, [], 'fresh focus starts with both contexts available');
  equal(newFocus.open, [], 'fresh focus starts with collapsed context');
  const restoredAll = {...bothState, viewRemoved: new Set(), context: {...bothState.context, dismissed: []}};
  compare(json(['--level', 'crate', '--focus', selected, '--context', 'both', '--context-expand', dependency, '--details']), sharedModel.project(sharedIndex, restoredAll), sharedSnapshot, [], 'restoring view state returns original projection');
  equal(sharedSnapshot, sharedPage.payload.snapshot, 'all direct actions leave indexed snapshot unchanged');
  console.log(`${removalCases.length * 4} removal/dismissal conformance scenarios and context restoration checks passed.`);
  console.log('PASS shared neighbor, independent collapse, filters/kinds and focus navigation');
  console.log(`PASS intentional selection differences and reversible filters\n${scenarios.length} conformance scenarios passed; no projection drift detected.`);
} finally {
  rmSync(fixture, {recursive: true, force: true});
}
