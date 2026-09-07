// Interactive snapshot prototype; source extraction stays in Rust.
const payload = JSON.parse(document.getElementById('snapshot').textContent);
const model = OverarcherModel.index(payload.snapshot), elements = payload.snapshot.elements;
const initialState = () => ({scope: payload.initial.scope, expanded: new Set(payload.initial.expanded), patterns: [...payload.initial.patterns], kinds: payload.initial.kinds == null ? null : [...payload.initial.kinds], dependencies: payload.initial.dependencies ? structuredClone(payload.initial.dependencies) : null});
let state = initialState(), view, selection = null, camera, bounds;
const $ = id => document.getElementById(id);
const name = id => id === '@outside' ? 'Surrounding context' : id === '@self' ? 'This component' : elements[id]?.name || id;
const count = n => n.toLocaleString();

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}
function button(text, action, className) {
  const node = element('button', text, className);
  node.onclick = action;
  return node;
}
function svg(tag, attributes = {}, text) {
  const node = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
  if (text !== undefined) node.textContent = text;
  return node;
}
function accessibleClick(node, action) {
  node.setAttribute('role', 'button');
  node.setAttribute('tabindex', '0');
  node.onclick = event => { if (!dragged) { event.stopPropagation(); action(); } };
  node.onkeydown = event => {
    if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); action(); }
  };
}

// Rank sibling components by uses; strongly connected components share a band.
function ranks(ids, edges) {
  const adjacency = new Map(ids.map(id => [id, new Set()]));
  for (const [from, to] of edges) if (from !== to && adjacency.has(from) && adjacency.has(to)) adjacency.get(from).add(to);
  let next = 0;
  const indices = new Map(), low = new Map(), stack = [], active = new Set(), groups = [], groupOf = new Map();
  function visit(id) {
    indices.set(id, next); low.set(id, next++); stack.push(id); active.add(id);
    for (const to of adjacency.get(id)) {
      if (!indices.has(to)) { visit(to); low.set(id, Math.min(low.get(id), low.get(to))); }
      else if (active.has(to)) low.set(id, Math.min(low.get(id), indices.get(to)));
    }
    if (indices.get(id) === low.get(id)) {
      const group = [];
      let child;
      do { child = stack.pop(); active.delete(child); groupOf.set(child, groups.length); group.push(child); } while (child !== id);
      groups.push(group);
    }
  }
  for (const id of ids) if (!indices.has(id)) visit(id);
  const nextGroups = groups.map(() => new Set()), incoming = groups.map(() => 0), rank = groups.map(() => 0);
  for (const [from, targets] of adjacency) for (const to of targets) {
    const a = groupOf.get(from), b = groupOf.get(to);
    if (a !== b && !nextGroups[a].has(b)) { nextGroups[a].add(b); incoming[b]++; }
  }
  const queue = incoming.flatMap((n, i) => n === 0 ? [i] : []);
  for (let i = 0; i < queue.length; i++) for (const to of nextGroups[queue[i]]) {
    rank[to] = Math.max(rank[to], rank[queue[i]] + 1);
    if (--incoming[to] === 0) queue.push(to);
  }
  return new Map(ids.map(id => [id, rank[groupOf.get(id)]]));
}

function layout() {
  const positions = new Map();
  function siblings(ids) {
    const idSet = new Set(ids), boxes = new Map();
    function ancestor(id) { return idSet.has(id) ? id : (model.ancestors.get(id) || []).find(a => idSet.has(a)); }
    const edges = view.pairs.map(p => [ancestor(p.from), ancestor(p.to)]);
    const rank = ranks(ids, edges), columns = new Map();
    for (const id of ids) {
      const inside = view.expanded.has(id) ? siblings(view.activeChildren(id)) : null;
      const box = {id, width: inside ? Math.max(250, inside.width + 36) : Math.max(230, Math.min(370, name(id).length * 7.5 + 48)), height: inside ? inside.height + 76 : 74, inside};
      boxes.set(id, box);
      if (!columns.has(rank.get(id))) columns.set(rank.get(id), []);
      columns.get(rank.get(id)).push(box);
    }
    let y = 0, width = 0;
    for (const [, band] of [...columns].sort((a, b) => a[0] - b[0])) {
      // Wrap large cycles instead of shrinking a single long column to fit the screen.
      const perRow = Math.min(4, Math.max(1, Math.ceil(Math.sqrt(band.length * 1.4))));
      for (let start = 0; start < band.length; start += perRow) {
        const row = band.slice(start, start + perRow);
        let x = 0;
        for (const box of row) { box.x = x; box.y = y; x += box.width + 48; }
        width = Math.max(width, x - 48);
        y += Math.max(...row.map(b => b.height)) + 72;
      }
    }
    return {boxes, width, height: Math.max(0, y - 72)};
  }
  const ids = [...view.roots];
  for (const special of ['@self', '@outside']) if (!ids.includes(special) && view.pairs.some(p => p.from === special || p.to === special)) ids.push(special);
  const root = siblings(ids);
  function place(group, x, y, depth) {
    for (const box of group.boxes.values()) {
      positions.set(box.id, {...box, x: x + box.x, y: y + box.y, depth});
      if (box.inside) place(box.inside, x + box.x + 18, y + box.y + 58, depth + 1);
    }
  }
  place(root, 40, 40, 0);
  return {positions, width: root.width + 80, height: root.height + 80};
}

// Compute endpoint slots in pair order once per draw. Keep this index local to
// that draw: projection replaces pairs when selection or filters change.
function indexEdgeRoutes(pairs) {
  const outgoing = new Map(), incoming = new Map(), destinations = new Map(), routes = new Map();
  for (const pair of pairs) {
    outgoing.set(pair.from, (outgoing.get(pair.from) || 0) + 1);
    incoming.set(pair.to, (incoming.get(pair.to) || 0) + 1);
    if (!destinations.has(pair.from)) destinations.set(pair.from, new Set());
    destinations.get(pair.from).add(pair.to);
    // Match indexOf's first occurrence even if the same pair object is repeated.
    if (!routes.has(pair)) routes.set(pair, {sourceIndex: outgoing.get(pair.from), targetIndex: incoming.get(pair.to)});
  }
  for (const [pair, indices] of routes) routes.set(pair, {
    sourceSlot: indices.sourceIndex / (outgoing.get(pair.from) + 1),
    targetSlot: indices.targetIndex / (incoming.get(pair.to) + 1),
    reciprocal: destinations.get(pair.to)?.has(pair.from) || false,
  });
  return routes;
}

function edgePath(from, to, pair, route, slots) {
  const {sourceSlot, targetSlot, reciprocal} = slots;
  const separation = reciprocal ? (pair.from < pair.to ? 8 : -8) : 0;
  const sy = from.y + (from.inside ? 26 : 16 + (from.height - 32) * sourceSlot) + separation;
  const ty = to.y + (to.inside ? 26 : 16 + (to.height - 32) * targetSlot) + separation;
  if (from.id === to.id) {
    const x = from.x + from.width, y = sy;
    return `M ${x - 24} ${from.y} C ${x + 55} ${from.y - 38}, ${x + 55} ${y}, ${x + 3} ${y}`;
  }
  if (!from.inside && !to.inside && to.y > from.y + from.height) {
    const sx = from.x + 16 + (from.width - 32) * sourceSlot + separation;
    const tx = to.x + 16 + (to.width - 32) * targetSlot + separation;
    const sy = from.y + from.height, ty = to.y - 4, bend = Math.max(36, (ty - sy) / 2);
    // Long dependencies bow away from intervening nodes and shorter aligned arrows.
    const offset = Math.abs(tx - sx) < from.width && ty - sy > 120 ? 80 + (route % 7) * 19 : 0;
    return `M ${sx} ${sy} C ${sx + offset} ${sy + bend}, ${tx + offset} ${ty - bend}, ${tx} ${ty}`;
  }
  if (!from.inside && !to.inside && from.y > to.y + to.height) {
    const sx = from.x + 16 + (from.width - 32) * sourceSlot + separation;
    const tx = to.x + 16 + (to.width - 32) * targetSlot + separation;
    const sy = from.y, ty = to.y + to.height + 4, bend = Math.max(36, (sy - ty) / 2);
    const offset = Math.abs(tx - sx) < from.width && sy - ty > 120 ? -80 - (route % 7) * 19 : 0;
    return `M ${sx} ${sy} C ${sx + offset} ${sy - bend}, ${tx + offset} ${ty + bend}, ${tx} ${ty}`;
  }
  if (to.x > from.x + from.width) {
    const sx = from.x + from.width, tx = to.x - 4, bend = Math.max(40, (tx - sx) / 2);
    const offset = tx - sx > 100 ? 75 + (route % 5) * 17 : 18 + (route % 3) * 9;
    return `M ${sx} ${sy} C ${sx + bend} ${sy + offset}, ${tx - bend} ${ty + offset}, ${tx} ${ty}`;
  }
  if (from.x > to.x + to.width) {
    const sx = from.x, tx = to.x + to.width + 4, bend = Math.max(40, (sx - tx) / 2);
    const offset = sx - tx > 100 ? -75 - (route % 5) * 17 : -18 - (route % 3) * 9;
    return `M ${sx} ${sy} C ${sx - bend} ${sy + offset}, ${tx + bend} ${ty + offset}, ${tx} ${ty}`;
  }
  const sx = from.x + from.width, tx = to.x + to.width + 4, bend = Math.max(sx, tx) + 60;
  return `M ${sx} ${sy} C ${bend} ${sy}, ${bend} ${ty}, ${tx} ${ty}`;
}

function draw() {
  const graph = $('graph'); graph.replaceChildren();
  const defs = svg('defs'), marker = svg('marker', {id: 'arrow', viewBox: '0 0 10 10', refX: 9, refY: 5, markerWidth: 8, markerHeight: 8, orient: 'auto', markerUnits: 'userSpaceOnUse'});
  marker.append(svg('path', {d: 'M 0 0 L 10 5 L 0 10 z', fill: '#477d6e'})); defs.append(marker); graph.append(defs);
  const arranged = layout(), scale = OverarcherModel.scale(view.pairs);
  bounds = {x: 0, y: 0, width: Math.max(400, arranged.width + 60), height: Math.max(230, arranged.height)};
  for (const box of arranged.positions.values()) if (box.inside) {
    graph.append(svg('rect', {x: box.x, y: box.y, width: box.width, height: box.height, rx: 10, fill: box.depth % 2 ? '#edf3ef' : '#f5f8f6', stroke: '#b7c9c0'}));
  }
  const routes = indexEdgeRoutes(view.pairs);
  for (const [route, pair] of view.pairs.entries()) {
    const from = arranged.positions.get(pair.from), to = arranged.positions.get(pair.to);
    if (!from || !to) continue;
    const group = svg('g', {class: 'relationship', 'data-edge': pair.key, 'aria-label': `${name(pair.from)} uses ${name(pair.to)}, ${pair.evidence.length} observations`});
    const d = edgePath(from, to, pair, route, routes.get(pair));
    group.append(svg('path', {d, class: 'edge', 'stroke-width': scale.width(pair.evidence.length), 'marker-end': 'url(#arrow)'}), svg('path', {d, class: 'edge-hit'}));
    group.append(svg('title', {}, `${name(pair.from)} → ${name(pair.to)} · ${pair.evidence.length} uses`));
    accessibleClick(group, () => { selection = {edge: pair.key}; inspect(); highlight(); }); graph.append(group);
  }
  for (const box of arranged.positions.values()) {
    const expandable = view.activeChildren(box.id).length > 0;
    const label = `${name(box.id)}${expandable ? (box.inside ? ', collapse' : ', expand') : ', inspect'}`;
    const group = svg('g', {class: `node${box.inside ? ' group' : ''}`, 'data-node': box.id, 'aria-label': label, transform: `translate(${box.x},${box.y})`});
    if (expandable) group.setAttribute('aria-expanded', Boolean(box.inside));
    group.append(svg('rect', {width: box.width, height: box.inside ? 46 : box.height, rx: 7}));
    group.append(svg('text', {x: 13, y: 18, class: 'kind'}, (elements[box.id]?.kind || 'context').replaceAll('_', ' ').toUpperCase()));
    const maxChars = Math.floor((box.width - 50) / 8.5), title = name(box.id);
    group.append(svg('text', {x: 13, y: 37, class: 'name'}, title.length > maxChars ? title.slice(0, maxChars - 1) + '…' : title));
    if (expandable) group.append(svg('text', {x: box.width - 24, y: 31}, box.inside ? '−' : '+'));
    if (!box.inside) group.append(svg('text', {x: 13, y: 59, class: 'kind'}, expandable ? `${view.activeChildren(box.id).length} components · click to open` : 'Click to inspect'));
    group.append(svg('title', {}, elements[box.id]?.id || title));
    accessibleClick(group, () => {
      selection = {node: box.id};
      if (expandable) {
        if (view.expanded.has(box.id)) for (const id of [...state.expanded]) {
          const chain = model.ancestors.get(id) || [], at = chain.indexOf(box.id);
          if (at >= 0 && (!state.dependencies || !chain.slice(0, at).some(id => view.roots.includes(id)))) state.expanded.delete(id);
        } else state.expanded.add(box.id);
        render(`${name(box.id)} ${box.inside ? 'collapsed' : 'expanded'}.`);
      } else { inspect(); highlight(); }
    }); graph.append(group);
  }
  if (!arranged.positions.size) graph.append(svg('text', {x: 30, y: 90, fill: '#61736e'}, 'No components in this view. Clear filters or choose a parent scope.'));
  $('legend').replaceChildren();
  if (!view.pairs.length) $('legend').append(element('span', 'No matched uses cross the displayed components.', 'muted'));
  else for (const [label, value] of [['Minimum', scale.min], ['Median', scale.median], ['Maximum', scale.max]]) {
    const sample = element('span', undefined, 'legend-item'), line = svg('svg', {viewBox: '0 0 42 16', 'aria-hidden': 'true'});
    line.append(svg('path', {d: 'M 1 8 L 35 8', stroke: '#668b80', 'stroke-width': scale.width(value), 'marker-end': 'url(#arrow)'}));
    sample.append(line, element('span', `${label} ${value} ${value === 1 ? 'use' : 'uses'}`)); $('legend').append(sample);
  }
  const extent = graph.getBBox();
  bounds = {x: extent.x - 40, y: extent.y - 40, width: Math.max(400, extent.width + 80), height: Math.max(230, extent.height + 80)};
  fit(); highlight();
}

function highlight() {
  for (const node of $('graph').querySelectorAll('.node')) node.classList.toggle('selected', node.dataset.node === selection?.node);
  for (const edge of $('graph').querySelectorAll('.relationship')) edge.classList.toggle('selected', edge.dataset.edge === selection?.edge);
}
function focus(id) {
  state.dependencies = null; state.scope = id; selection = null; render(`Focused on ${name(id)}.`);
}
function evidenceList(container, ids) {
  const limit = 50;
  for (const id of ids.slice(0, limit)) {
    const use = payload.snapshot.uses[id], row = element('div', undefined, 'evidence');
    row.append(element('strong', use.kind.replaceAll('_', ' ')), element('div', use.spelling), element('div', `${use.source.file}:${use.source.line}`, 'path'), element('div', `${use.member || use.from} → ${use.target_member || use.to || 'unresolved'}`, 'path'));
    container.append(row);
  }
  if (ids.length > limit) container.append(element('p', `Showing the first ${limit} of ${count(ids.length)} observations. Export view JSON for all evidence.`, 'muted'));
}
function inspect() {
  const panel = $('inspector'); panel.replaceChildren();
  const pair = view.pairs.find(p => p.key === selection?.edge);
  if (pair) {
    panel.append(element('h2', `${name(pair.from)} → ${name(pair.to)}`), element('p', `${count(pair.evidence.length)} observed uses`));
    for (const [kind, n] of Object.entries(pair.kinds)) panel.append(element('div', `${kind.replaceAll('_', ' ')}: ${count(n)}`, 'muted'));
    evidenceList(panel, pair.evidence);
  } else if (selection?.unresolved) {
    panel.append(element('h2', 'Unresolved observations'));
    evidenceList(panel, view.unresolved);
  } else if (selection?.node?.startsWith('@')) {
    const id = selection.node;
    panel.append(element('h2', name(id)), element('p', id === '@outside' ? 'Uses crossing the focused component’s boundary.' : 'Uses owned directly by the focused component.'));
    for (const link of view.pairs.filter(p => p.from === id || p.to === id)) {
      panel.append(button(`${name(link.from)} → ${name(link.to)} · ${count(link.evidence.length)}`, () => { selection = {edge: link.key}; inspect(); highlight(); }, 'result'));
    }
  } else if (selection?.node && elements[selection.node] && view.allowed.has(selection.node)) {
    const node = elements[selection.node];
    panel.append(element('h2', node.name), element('div', node.kind.replaceAll('_', ' '), 'muted'), element('p', node.id, 'path'));
    if (node.source) panel.append(element('p', `${node.source.file}:${node.source.line}`, 'path'));
    const actions = element('div', undefined, 'actions');
    actions.append(button('Focus here', () => focus(node.id), 'primary'));
    if (!state.dependencies && view.visible.has(node.id)) actions.append(button('Direct dependencies', () => {
      state.dependencies = OverarcherModel.captureDependencies(model, state, node.id); state.expanded.clear(); selection = {node: node.id};
      render(`Showing ${node.name} and its direct outgoing dependencies.`);
    }));
    actions.append(button('Hide', () => {
      state.patterns.push(node.id); $('filters').value = state.patterns.join('\n'); selection = null; render(`${node.name} hidden.`);
    })); panel.append(actions);
    panel.append(element('p', `${view.activeChildren(node.id).length} immediate components.`, 'muted'));
    const related = view.pairs.filter(p => p.from === node.id || p.to === node.id);
    for (const link of related) panel.append(button(`${name(link.from)} → ${name(link.to)} · ${count(link.evidence.length)}`, () => { selection = {edge: link.key}; inspect(); highlight(); }, 'result'));
  } else {
    panel.append(element('h2', 'Explore the structure'), element('p', 'Click a component to expand it. Use “Focus here” to give its contents the full diagram.'), element('p', 'Click an arrow to see which types and source locations contribute to it.', 'muted'));
  }
}

function search() {
  const query = $('search').value.trim().toLowerCase(), results = $('search-results'); results.replaceChildren();
  if (!query) return;
  const matches = Object.values(elements).filter(n => view.allowed.has(n.id) && n.id.toLowerCase().includes(query));
  for (const node of matches.slice(0, 15)) {
    const result = button(node.name, () => {
      state.dependencies = null; state.scope = node.parent || 'workspace'; selection = {node: node.id};
      $('search').value = ''; render(`Located ${node.name}.`);
    }, 'result');
    result.append(element('small', node.id)); results.append(result);
  }
  results.append(element('small', matches.length ? `${matches.length} matches${matches.length > 15 ? ' · showing first 15' : ''}` : 'No visible matches. Try clearing filters.'));
}
function render(message = '') {
  const focused = document.activeElement;
  const focusedId = focused?.dataset.node;
  const restoreNavigation = focused?.closest('#breadcrumbs, #inspector');
  view = OverarcherModel.project(model, state);
  if (view.scope !== state.scope) message = 'The focused component was hidden; showing its nearest visible parent.';
  state.scope = view.scope; state.expanded = new Set(view.expanded);
  $('breadcrumbs').replaceChildren();
  const chain = [...(model.ancestors.get(view.scope) || [])].reverse();
  for (const id of chain) {
    if ($('breadcrumbs').childNodes.length) $('breadcrumbs').append(element('span', ' / ', 'muted'));
    const crumb = button(id === 'workspace' ? 'Workspace' : name(id), () => focus(id));
    if (id === view.scope) crumb.setAttribute('aria-current', 'location');
    $('breadcrumbs').append(crumb);
  }
  $('dependency-summary').hidden = !state.dependencies;
  $('dependency-label').textContent = state.dependencies ? `Direct dependencies of ${name(state.dependencies.selected)} · Expansion keeps the same dependencies.` : '';
  $('view-summary').textContent = `${view.visible.size} components · ${view.pairs.length} relationships · ${view.expanded.size} expanded`;
  $('filter-summary').textContent = `${count(view.removed.size)} elements and ${count(view.removedObservations)} observations hidden.`;
  for (const input of $('kinds').querySelectorAll('input')) input.checked = state.kinds == null || state.kinds.includes(input.value);
  $('kind-summary').textContent = state.kinds == null ? 'All kinds shown.' : `Selected: ${state.kinds.length ? state.kinds.join(', ') : 'hierarchy only'}. Observations retained.`;
  $('coverage').replaceChildren(element('p', `${count(view.hidden.length)} observations inside collapsed components.`));
  $('coverage').append(button(`${count(view.unresolved.length)} unresolved observations`, () => { selection = {unresolved: true}; inspect(); highlight(); }));
  $('coverage').append(element('p', 'Partial syntax analysis. Counts include scanned targets and conditional alternatives; they do not establish purity.', 'muted'));
  $('status').textContent = message || 'Snapshot loaded. Filters and expansion affect this view; regenerate the file to refresh source analysis.';
  draw(); inspect(); search();
  if (focusedId) {
    const candidates = model.ancestors.get(focusedId) || [focusedId];
    const nodes = [...$('graph').querySelectorAll('[data-node]')];
    const target = candidates.map(id => nodes.find(node => node.dataset.node === id)).find(Boolean);
    (target || $('breadcrumbs').lastElementChild)?.focus({preventScroll: true});
  } else if (restoreNavigation) $('breadcrumbs').lastElementChild?.focus({preventScroll: true});
}

function applyCamera() { $('graph').setAttribute('viewBox', `${camera.x} ${camera.y} ${camera.width} ${camera.height}`); }
function fit() {
  const ratio = $('graph').clientWidth / $('graph').clientHeight;
  const width = Math.max(bounds.width, bounds.height * ratio), height = width / ratio;
  camera = {x: bounds.x + (bounds.width - width) / 2, y: bounds.y + (bounds.height - height) / 2, width, height}; applyCamera();
}
function zoom(factor, x = .5, y = .5) {
  const width = Math.max(120, Math.min(100000, camera.width * factor)), ratio = width / camera.width;
  camera.x += camera.width * x * (1 - ratio); camera.y += camera.height * y * (1 - ratio);
  camera.width = width; camera.height *= ratio; applyCamera();
}
let drag = null, dragged = false;
$('graph').addEventListener('wheel', event => {
  event.preventDefault(); const rect = $('graph').getBoundingClientRect();
  zoom(Math.exp(event.deltaY * .001), (event.clientX - rect.left) / rect.width, (event.clientY - rect.top) / rect.height);
}, {passive: false});
$('graph').onpointerdown = event => {
  if (event.button !== 0) return;
  dragged = false; drag = {x: event.clientX, y: event.clientY, camera: {...camera}};
};
$('graph').onpointermove = event => {
  if (!drag) return;
  const dx = event.clientX - drag.x, dy = event.clientY - drag.y;
  if (Math.abs(dx) + Math.abs(dy) > 4) { dragged = true; $('graph').setPointerCapture(event.pointerId); }
  if (dragged) {
    camera.x = drag.camera.x - dx * camera.width / $('graph').clientWidth;
    camera.y = drag.camera.y - dy * camera.height / $('graph').clientHeight;
    applyCamera();
  }
};
window.addEventListener('pointerup', () => { drag = null; });
window.addEventListener('pointercancel', () => { drag = null; });
$('fit').onclick = fit; $('zoom-in').onclick = () => zoom(.8); $('zoom-out').onclick = () => zoom(1.25);
$('exit-dependencies').onclick = () => {
  const captured = state.dependencies;
  if (!captured) return;
  state.scope = captured.starting_scope; state.expanded = new Set(captured.starting_expanded); state.dependencies = null; selection = null;
  render('Returned to the starting component view.');
};
$('collapse').onclick = () => { state.expanded.clear(); render('All components collapsed.'); };
$('reset').onclick = () => { state = initialState(); selection = null; $('filters').value = state.patterns.join('\n'); $('search').value = ''; render('Initial view restored.'); };
let filterTimer;
$('filters').oninput = () => {
  clearTimeout(filterTimer);
  filterTimer = setTimeout(() => { state.patterns = $('filters').value.split('\n').map(p => p.trim()).filter(Boolean); render('Filters updated.'); }, 180);
};
$('clear-filters').onclick = () => { clearTimeout(filterTimer); state.patterns = []; $('filters').value = ''; render('All filters cleared.'); };
$('search').oninput = search;
$('export').onclick = () => {
  const evidence = [...new Set([...view.links.flatMap(l => l.evidence), ...view.unresolved])].sort((a, b) => a - b);
  const output = {
    schema: 'overarcher-prototype-1', analysis: 'syntax-only', scope: elements[view.scope],
    expanded: [...view.expanded].sort(), blocks: [...view.visible].sort().map(id => elements[id]), relationships: view.links,
    evidence: Object.fromEntries(evidence.map(id => [id, payload.snapshot.uses[id]])),
    exclusions: {patterns: state.patterns, matched_roots: view.matchedRoots, removed_elements: view.removed.size, removed_observations: view.removedObservations},
    coverage: {internal_observations: view.hidden.length, unresolved_observations: view.unresolved.length, notes: payload.snapshot.limitations.length, complete: false},
    limitations: payload.snapshot.limitations,
  };
  if (state.dependencies) { output.dependencies = state.dependencies; output.roots = view.roots; }
  if (state.kinds != null) output.kinds = [...state.kinds].sort();
  const url = URL.createObjectURL(new Blob([JSON.stringify(output, null, 2)], {type: 'application/json'}));
  const link = element('a'); link.href = url; link.download = 'overarcher-view.json'; link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
};
const selectableKinds = ['struct', 'enum', 'trait', 'type_alias', 'function', 'method', 'field'];
for (const kind of selectableKinds) {
  const label = element('label', undefined, 'kind-option'), input = document.createElement('input');
  input.type = 'checkbox'; input.value = kind;
  input.onchange = () => {
    state.kinds = [...$('kinds').querySelectorAll('input:checked')].map(input => input.value).sort();
    selection = null; render('Displayed kinds updated; uses retained.');
  };
  label.append(input, document.createTextNode(kind.replaceAll('_', ' '))); $('kinds').append(label);
}
$('all-kinds').onclick = () => { state.kinds = null; selection = null; render('All element kinds shown.'); };
$('struct-kinds').onclick = () => { state.kinds = ['struct']; selection = null; render('Structs and containing hierarchy shown; uses retained.'); };
$('project').textContent = payload.project;
document.title = `${payload.project.split('/').filter(Boolean).at(-1) || 'Project'} · Overarcher`;
$('filters').value = state.patterns.join('\n');
for (const note of payload.snapshot.limitations) $('limitations').append(element('p', note, 'path'));
window.addEventListener('resize', fit);
render();
