// Interactive snapshot prototype; source extraction stays in Rust.
const payload = JSON.parse(document.getElementById('snapshot').textContent);
const model = OverarcherModel.index(payload.snapshot), elements = payload.snapshot.elements;
const analysis = payload.analysis_status;
const initialState = () => ({scope: payload.initial.scope, expanded: new Set(payload.initial.expanded), patterns: [...payload.initial.patterns], kinds: payload.initial.kinds == null ? null : [...payload.initial.kinds], context: payload.initial.context ? structuredClone(payload.initial.context) : null, viewRemoved: new Set(payload.initial.view_removed || [])});
let state = initialState(), view, selection = null, camera, bounds;
const undoHistory = [];
let hoveredNode = null, focusedNode = null, contextHighlights = {};
const $ = id => document.getElementById(id);
const name = id => id === '@incoming' ? 'Incoming context' : id === '@outgoing' ? 'Outgoing context' : id === '@self' ? 'This component' : elements[id]?.name || id;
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

function change(message, action) {
  const previous = {state: structuredClone(state), selection: structuredClone(selection), camera: camera && {...camera}};
  action();
  undoHistory.push(previous);
  render(message);
  saveViewUrl();
}
function undo() {
  const previous = undoHistory.pop();
  if (!previous) return;
  state = previous.state; selection = previous.selection;
  $('search').value = '';
  render('Previous view restored.');
  if (previous.camera) { camera = previous.camera; applyCamera(false); }
  saveViewUrl();
}
function canRemoveComponent(id) {
  return view.visible.has(id) && !model.ancestors.get(view.scope)?.includes(id);
}
function removeComponent(id) {
  if (!canRemoveComponent(id)) return;
  change(`${name(id)} removed from view; its uses remain in surrounding boxes or context.`, () => {
    state.viewRemoved.add(id); selection = null;
  });
}
function contextDetails(side) {
  const boundaries = new Set(state.context[side]);
  const parents = new Set([...boundaries].flatMap(id => model.ancestors.get(id) || []));
  const inside = id => id === '@self' || model.ancestors.get(id)?.includes(view.scope);
  const nodes = new Set(state.context.open.includes(side) ? [...view.visible].filter(id => !inside(id) && (parents.has(id) || model.ancestors.get(id)?.some(parent => boundaries.has(parent)))) : []);
  const neighbors = [...nodes].filter(id => !model.ancestors.get(id).slice(1).some(parent => nodes.has(parent)));
  const edges = new Set(view.pairs.filter(pair => side === 'incoming' ? pair.from === '@incoming' || (inside(pair.to) && !inside(pair.from)) : pair.to === '@outgoing' || (inside(pair.from) && !inside(pair.to))).map(pair => pair.key));
  return {nodes, edges, count: neighbors.length};
}
function toggleContext(side, collapse = false) {
  const removed = OverarcherModel.contextRemovalRoots(model, state, side);
  const reveal = !collapse && (!state.context.open.includes(side) || removed.length > 0);
  change(`${name('@' + side)} ${reveal ? 'revealed' : 'collapsed'}.`, () => {
    if (reveal) {
      for (const id of removed) state.viewRemoved.delete(id);
      state.context.open = [...new Set([...state.context.open, side])].sort();
    } else state.context.open = state.context.open.filter(value => value !== side);
    selection = {node: '@' + side};
  });
}
function ownRemovalRoots() {
  return view.removalRoots.filter(id => model.ancestors.get(id)?.includes(view.scope));
}
function restoreContents() {
  change('Removed contents restored; observations retained.', () => {
    for (const id of ownRemovalRoots()) state.viewRemoved.delete(id);
    selection = null;
  });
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
  const defs = svg('defs');
  for (const [id, fill] of [['arrow', '#477d6e'], ['arrow-highlight', '#075f54'], ['arrow-context', '#425c8d']]) {
    const marker = svg('marker', {id, viewBox: '0 0 10 10', refX: 9, refY: 5, markerWidth: 8, markerHeight: 8, orient: 'auto', markerUnits: 'userSpaceOnUse'});
    marker.append(svg('path', {d: 'M 0 0 L 10 5 L 0 10 z', fill})); defs.append(marker);
  }
  graph.append(defs);
  const arranged = layout(), scale = OverarcherModel.scale(view.pairs);
  bounds = {x: 0, y: 0, width: Math.max(400, arranged.width + 60), height: Math.max(230, arranged.height)};
  for (const box of arranged.positions.values()) if (box.inside) {
    graph.append(svg('rect', {x: box.x, y: box.y, width: box.width, height: box.height, rx: 10, fill: box.depth % 2 ? '#edf3ef' : '#f5f8f6', stroke: '#b7c9c0'}));
  }
  const routes = indexEdgeRoutes(view.pairs);
  for (const [route, pair] of view.pairs.entries()) {
    const from = arranged.positions.get(pair.from), to = arranged.positions.get(pair.to);
    if (!from || !to) continue;
    const group = svg('g', {class: 'relationship', 'data-edge': pair.key, 'data-from': pair.from, 'data-to': pair.to, 'aria-label': `${name(pair.from)} uses ${name(pair.to)}, ${pair.evidence.length} observations`});
    const d = edgePath(from, to, pair, route, routes.get(pair));
    group.append(svg('path', {d, class: 'edge', 'stroke-width': scale.width(pair.evidence.length), 'marker-end': 'url(#arrow)'}), svg('path', {d, class: 'edge-hit'}));
    group.append(svg('title', {}, `${name(pair.from)} → ${name(pair.to)} · ${pair.evidence.length} uses`));
    accessibleClick(group, () => { select({edge: pair.key}); }); graph.append(group);
  }
  for (const box of arranged.positions.values()) {
    const contextNode = box.id.startsWith('@');
    const contextSide = box.id === '@incoming' ? 'incoming' : box.id === '@outgoing' ? 'outgoing' : null;
    const removedNeighbors = contextSide && OverarcherModel.contextRemovalRoots(model, state, contextSide).length > 0;
    const removedContents = box.id === '@self' && ownRemovalRoots().length > 0;
    const expandable = Boolean(contextSide) || removedContents || view.activeChildren(box.id).length > 0;
    const opened = contextSide ? state.context.open.includes(contextSide) : box.inside;
    const label = `${name(box.id)}${contextNode ? ' for ' + name(view.scope) : ''}${removedNeighbors || removedContents ? ', reveal removed components' : expandable ? (opened ? ', collapse' : ', expand') : ', inspect'}`;
    const group = svg('g', {class: `node${contextNode ? ' context' : ''}${box.inside ? ' group' : ''}`, 'data-node': box.id, 'aria-label': label, transform: `translate(${box.x},${box.y})`});
    if (expandable) group.setAttribute('aria-expanded', Boolean(opened));
    group.append(svg('rect', {width: box.width, height: box.inside ? 46 : box.height, rx: contextNode ? 18 : 7}));
    const kind = contextNode ? `CONTEXT FOR ${name(view.scope)}` : elements[box.id].kind.replaceAll('_', ' ').toUpperCase();
    const maxKindChars = Math.floor((box.width - (contextNode ? 28 : 52)) / 6.5);
    group.append(svg('text', {x: 13, y: 18, class: 'kind'}, kind.length > maxKindChars ? kind.slice(0, maxKindChars - 1) + '…' : kind));
    const maxChars = Math.floor((box.width - 50) / 8.5), title = name(box.id);
    group.append(svg('text', {x: 13, y: 37, class: 'name'}, title.length > maxChars ? title.slice(0, maxChars - 1) + '…' : title));
    if (expandable) group.append(svg('text', {x: box.width - 24, y: 36}, opened && !removedNeighbors ? '−' : '+'));
    const contextSummary = contextSide ? opened ? `${contextHighlights[contextSide].count} shown · ${removedNeighbors ? '+ reveal hidden' : '− collapse'}` : 'Collapsed · + reveal neighbors' : removedContents ? '+ reveal removed contents' : null;
    if (!box.inside) group.append(svg('text', {x: 13, y: 59, class: 'kind'}, contextSummary || (expandable ? `${view.activeChildren(box.id).length} components · click to open` : 'Click to inspect')));
    group.append(svg('title', {}, elements[box.id]?.id || `${title} for ${name(view.scope)} (${view.scope}). Hover or focus to highlight its neighbors and crossing uses.`));
    highlightOnInteraction(group, box.id);
    accessibleClick(group, () => {
      if (contextSide) {
        toggleContext(contextSide);
      } else if (removedContents) {
        restoreContents();
      } else if (expandable) {
        change(`${name(box.id)} ${box.inside ? 'collapsed' : 'expanded'}.`, () => {
          selection = {node: box.id};
          if (view.expanded.has(box.id)) for (const id of [...state.expanded]) {
            const chain = model.ancestors.get(id) || [], at = chain.indexOf(box.id);
            if (at >= 0 && !chain.slice(0, at).some(id => view.roots.includes(id))) state.expanded.delete(id);
          } else state.expanded.add(box.id);
        });
      } else { select({node: box.id}); }
    }); graph.append(group);
    if (!contextNode) {
      const removable = canRemoveComponent(box.id);
      const remove = svg('g', {class: 'component-remove', 'data-remove-node': box.id, 'aria-label': `Remove ${name(box.id)} from view`, 'aria-disabled': String(!removable), transform: `translate(${box.x + box.width - 22},${box.y + 14})`});
      remove.append(svg('rect', {x: -12, y: -10, width: 24, height: 20, rx: 4}), svg('text', {x: 0, y: 5, 'text-anchor': 'middle'}, '×'), svg('title', {}, removable ? 'Remove from view · Undo to restore' : 'Contains the current focus; focus its parent to remove it.'));
      accessibleClick(remove, () => removeComponent(box.id));
      highlightOnInteraction(remove, box.id);
      graph.append(remove);
    }
  }
  if (!arranged.positions.size) graph.append(svg('text', {x: 30, y: 90, fill: '#61736e'}, 'No components in this view. Undo, restore removed, or choose a parent scope.'));
  $('legend').replaceChildren();
  if (!view.pairs.length) $('legend').append(element('span', 'No matched uses cross the displayed components.', 'muted'));
  else for (const [label, value] of [['Minimum', scale.min], ['Median', scale.median], ['Maximum', scale.max]]) {
    const sample = element('span', undefined, 'legend-item'), line = svg('svg', {viewBox: '0 0 42 16', 'aria-hidden': 'true'});
    line.append(svg('path', {d: 'M 1 8 L 35 8', stroke: '#668b80', 'stroke-width': scale.width(value), 'marker-end': 'url(#arrow)'}));
    sample.append(line, element('span', `${label} ${value} ${value === 1 ? 'use' : 'uses'}`)); $('legend').append(sample);
  }
  const extent = graph.getBBox();
  bounds = {x: extent.x - 40, y: extent.y - 40, width: Math.max(400, extent.width + 80), height: Math.max(230, extent.height + 80)};
  fit(false); highlight();
}

function highlightOnInteraction(node, id) {
  node.onmouseenter = () => { hoveredNode = id; highlight(); };
  node.onmouseleave = () => { hoveredNode = null; highlight(); };
  node.onfocus = () => { hoveredNode = null; focusedNode = id; highlight(); };
  node.onblur = () => { focusedNode = null; highlight(); };
}
function highlight() {
  const activeNode = hoveredNode || focusedNode;
  const selectedSide = ['@incoming', '@outgoing'].includes(selection?.node) ? selection.node.slice(1) : null;
  const contextSide = activeNode ? (['@incoming', '@outgoing'].includes(activeNode) ? activeNode.slice(1) : null) : selectedSide;
  const related = contextHighlights[contextSide];
  for (const node of $('graph').querySelectorAll('.node')) {
    node.classList.toggle('selected', node.dataset.node === selection?.node);
    node.classList.toggle('context-related', related?.nodes.has(node.dataset.node) || false);
  }
  for (const edge of $('graph').querySelectorAll('.relationship')) {
    edge.classList.toggle('selected', edge.dataset.edge === selection?.edge);
    edge.classList.toggle('context-related', related?.edges.has(edge.dataset.edge) || false);
    edge.classList.toggle('component-related', Boolean(activeNode && !contextSide && (edge.dataset.from === activeNode || edge.dataset.to === activeNode)));
  }
}
function focus(id) {
  change(`Focused on ${name(id)}.`, () => {
    state.context = OverarcherModel.captureContext(model, state, id); state.scope = id; state.viewRemoved.clear(); selection = null;
  });
}
function sourceUrl(source, editor) {
  if (!['zed', 'vscode'].includes(editor) || typeof source?.file !== 'string' || !source.file || !Number.isSafeInteger(source.line) || source.line < 1) return null;
  const windows = payload.source_path_style === 'windows';
  const normalize = path => {
    if (!windows) return path;
    path = path.replaceAll('\\', '/');
    if (path.startsWith('//?/UNC/')) return '//' + path.slice(8);
    return path.startsWith('//?/') ? path.slice(4) : path;
  };
  const file = normalize(source.file), root = typeof payload.source_root === 'string' ? normalize(payload.source_root) : '';
  const absolute = path => path.startsWith('/') || (windows && /^[a-z]:\//i.test(path));
  if (!absolute(file) && !absolute(root)) return null;
  const path = absolute(file) ? file : root.replace(/\/$/, '') + '/' + file;
  // Encode each path component so #, ?, %, spaces and Unix backslashes stay in the file name.
  const encoded = path.split('/').map(encodeURIComponent).join('/').replace(/^([a-z])%3A\//i, '$1:/');
  return `${editor}://file${encoded.startsWith('/') ? '' : '/'}${encoded}:${source.line}:1`;
}
let sourceRequest = 0;
async function openSource(useId, control) {
  if (control.getAttribute('aria-disabled') === 'true') return;
  const request = ++sourceRequest, editor = $('source-editor').value;
  const editorName = $('source-editor').selectedOptions[0].textContent;
  const source = payload.snapshot.uses[useId].source, label = `${source.file}:${source.line}`;
  const status = $('source-status'), controller = new AbortController();
  status.hidden = false; status.classList.remove('error');
  status.textContent = `Opening ${label} in ${editorName} with its project…`;
  control.setAttribute('aria-disabled', 'true');
  const timeout = setTimeout(() => controller.abort(), 10000);
  try {
    const response = await fetch(payload.source_navigation.endpoint, {
      method: 'POST', mode: 'same-origin', credentials: 'omit', redirect: 'error',
      headers: {'Content-Type': 'application/json', 'X-Overarcher-Token': payload.source_navigation.token},
      body: JSON.stringify({editor, use: useId}), signal: controller.signal,
    });
    const result = await response.json();
    if (!response.ok || !result.ok) throw new Error(result.error || `Could not open the source in ${editorName}.`);
    if (request === sourceRequest) status.textContent = `Sent ${label} to ${editorName} with its project.`;
  } catch (error) {
    if (request === sourceRequest) {
      status.classList.add('error');
      status.textContent = error.name === 'AbortError'
        ? `Opening ${editorName} timed out. Check the editor and try again.`
        : error instanceof TypeError
          ? 'Cannot reach Overarcher. Keep the serving command running, or restart it and open its new URL.'
          : error.message;
    }
  } finally {
    clearTimeout(timeout); control.removeAttribute('aria-disabled');
  }
}
function sourceLink(source, useId) {
  const label = `${source.file}:${source.line}`;
  const editorName = $('source-editor').selectedOptions[0].textContent;
  if (payload.source_navigation) {
    const control = button(label, () => openSource(useId, control), 'path source-link');
    control.type = 'button';
    control.title = `Open ${label} with its project in ${editorName}`;
    return control;
  }
  const href = sourceUrl(source, $('source-editor').value);
  if (!href) return element('div', label, 'path');
  const link = element('a', label, 'path source-link');
  link.href = href;
  link.title = `Open ${label} in ${editorName}`;
  return link;
}
function evidenceList(container, ids) {
  const limit = 50;
  for (const id of ids.slice(0, limit)) {
    const use = payload.snapshot.uses[id], row = element('div', undefined, 'evidence');
    row.append(element('strong', use.kind.replaceAll('_', ' ')), element('div', use.spelling), sourceLink(use.source, id), element('div', `${use.member || use.from} → ${use.target_member || use.to || 'unresolved'}`, 'path'));
    if (use.source_precision) {
      const precision = use.source_precision === 'exact' ? 'exact source location'
        : use.source_precision === 'macro_callsite' ? 'macro call site (expanded code)' : use.source_precision;
      row.append(element('div', `Resolution: ${use.resolution.replaceAll('_', ' ')}; source: ${precision}.`, 'muted'));
    }
    if (use.reason) row.append(element('div', use.reason, 'muted'));
    container.append(row);
  }
  if (ids.length > limit) container.append(element('p', `Showing the first ${limit} of ${count(ids.length)} observations. Export view JSON for all evidence.`, 'muted'));
}
function select(value) {
  selection = value; inspect(); highlight(); saveViewUrl();
}
function validSelection(value, projected) {
  if (value === null || value.unresolved === true) return true;
  if (value.edge) return projected.pairs.some(pair => pair.key === value.edge);
  return ['@incoming', '@outgoing', '@self'].includes(value.node) || projected.allowed.has(value.node);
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
    panel.append(element('h2', `${name(id)} for ${name(view.scope)}`), element('p', id === '@incoming' ? `Components outside ${name(view.scope)} that use its contents.` : id === '@outgoing' ? `Components outside ${name(view.scope)} used by its contents.` : `Uses owned by ${name(view.scope)}, including contents removed from view.`));
    panel.append(element('p', 'This pair belongs to the focused scope. Expanding a neighbor opens its code contents; Focus here on that neighbor switches to its context.', 'muted'));
    const actions = element('div', undefined, 'actions');
    if (id === '@incoming' || id === '@outgoing') {
      const side = id.slice(1);
      if (state.context.open.includes(side)) actions.append(button('Collapse context', () => toggleContext(side, true)));
      if (!state.context.open.includes(side) || OverarcherModel.contextRemovalRoots(model, state, side).length) actions.append(button('Reveal components', () => toggleContext(side), 'primary'));
    } else if (ownRemovalRoots().length) actions.append(button('Restore removed contents', restoreContents, 'primary'));
    panel.append(actions);
    for (const link of view.pairs.filter(p => p.from === id || p.to === id)) {
      panel.append(button(`${name(link.from)} → ${name(link.to)} · ${count(link.evidence.length)}`, () => { select({edge: link.key}); }, 'result'));
    }
  } else if (selection?.node && elements[selection.node] && view.allowed.has(selection.node)) {
    const node = elements[selection.node];
    panel.append(element('h2', node.name), element('div', node.kind.replaceAll('_', ' '), 'muted'), element('p', node.id, 'path'));
    if (node.source) panel.append(element('p', `${node.source.file}:${node.source.line}`, 'path'));
    const actions = element('div', undefined, 'actions');
    actions.append(button('Focus here', () => focus(node.id), 'primary'));
    if (view.visible.has(node.id)) panel.append(element('p', canRemoveComponent(node.id) ? 'Use × on this box to fold it back into the surrounding boxes or context.' : 'This box contains the current focus. Focus on its parent to remove it from that view.', 'muted'));
    panel.append(actions);
    panel.append(element('p', `${view.activeChildren(node.id).length} immediate components.`, 'muted'));
    const related = view.pairs.filter(p => p.from === node.id || p.to === node.id);
    for (const link of related) panel.append(button(`${name(link.from)} → ${name(link.to)} · ${count(link.evidence.length)}`, () => { select({edge: link.key}); }, 'result'));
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
      change(`Located ${node.name}.`, () => {
        const parent = node.parent || 'workspace';
        state.context = OverarcherModel.captureContext(model, state, parent); state.scope = parent; state.viewRemoved.clear(); selection = {node: node.id};
        $('search').value = '';
      });
    }, 'result');
    result.append(element('small', node.id)); results.append(result);
  }
  results.append(element('small', matches.length ? `${matches.length} matches${matches.length > 15 ? ' · showing first 15' : ''}` : 'No matches. Try all element kinds or restore excluded components.'));
}
function renderCoverage() {
  const coverage = $('coverage'), metadata = payload.snapshot.analysis;
  coverage.replaceChildren(element('p', analysis.label));
  coverage.append(element('p', `${count(view.hidden.length)} observations inside collapsed components.`));
  coverage.append(button(`${count(view.unresolved.length)} unresolved observations in this view`, () => { select({unresolved: true}); }));
  if (!metadata) {
    coverage.append(element('p', 'Partial syntax analysis. Counts include scanned targets and conditional alternatives; they do not establish purity.', 'muted'));
    return;
  }
  coverage.append(element('p', analysis.summary));
  coverage.append(element('p', `${count(metadata.unresolved_observations)} unresolved observations in the full snapshot; ${count(payload.snapshot.limitations.length)} coverage notes.`, 'muted'));
  if (metadata.tests === false) coverage.append(element('p', 'Integration tests and cfg(test) code excluded.', 'muted'));
  const configuration = element('details');
  configuration.append(element('summary', `Recorded configuration (${count(metadata.targets.length)} Cargo targets)`));
  for (const entry of metadata.configuration) configuration.append(element('p', entry, 'path'));
  for (const target of metadata.targets) {
    const details = element('details');
    details.append(element('summary', target.id), element('p', `Features: ${target.features.join(', ') || '(none)'}`, 'path'), element('p', `cfg: ${target.cfg.join(', ') || '(none)'}`, 'path'));
    configuration.append(details);
  }
  coverage.append(configuration);
}

function render(message = '') {
  const focused = document.activeElement;
  const focusedId = focused?.dataset.node;
  const restoreNavigation = focused?.closest('#breadcrumbs, #inspector');
  view = OverarcherModel.project(model, state);
  if (view.scope !== state.scope) message = 'The focused component was hidden; showing its nearest visible parent.';
  state.scope = view.scope; state.expanded = new Set(view.expanded); state.context = view.context; state.viewRemoved = new Set(view.removalRoots);
  if (!validSelection(selection, view)) selection = null;
  hoveredNode = null; focusedNode = null;
  contextHighlights = Object.fromEntries(['incoming', 'outgoing'].map(side => [side, contextDetails(side)]));
  $('breadcrumbs').replaceChildren();
  const chain = [...(model.ancestors.get(view.scope) || [])].reverse();
  for (const id of chain) {
    if ($('breadcrumbs').childNodes.length) $('breadcrumbs').append(element('span', ' / ', 'muted'));
    const crumb = button(id === 'workspace' ? 'Workspace' : name(id), () => focus(id));
    if (id === view.scope) crumb.setAttribute('aria-current', 'location');
    $('breadcrumbs').append(crumb);
  }
  $('view-summary').textContent = `${view.visible.size} components · ${view.pairs.length} relationships · ${view.expanded.size} expanded`;
  $('context-owner').textContent = `Context for ${name(view.scope)}`;
  $('context-owner').title = view.scope;
  $('undo').disabled = !undoHistory.length;
  $('restore-removed').hidden = !state.viewRemoved.size;
  $('removal-summary').hidden = $('restore-removed').hidden;
  $('removal-summary').textContent = `${count(state.viewRemoved.size)} ${state.viewRemoved.size === 1 ? 'box' : 'boxes'} removed from view. Undo or Restore removed brings them back.`;
  $('initial-exclusions').hidden = !state.patterns.length;
  $('exclusion-summary').textContent = `This file starts with ${count(view.removed.size)} elements and ${count(view.removedObservations)} observations excluded.`;
  for (const input of $('kinds').querySelectorAll('input')) input.checked = state.kinds == null || state.kinds.includes(input.value);
  $('kind-summary').textContent = state.kinds == null ? 'All kinds shown.' : `Selected: ${state.kinds.length ? state.kinds.join(', ') : 'hierarchy only'}. Observations retained.`;
  renderCoverage();
  $('status').textContent = message || 'Snapshot loaded. Focus, context and removal shape this view; run Overarcher again to refresh source analysis.';
  draw(); inspect(); search();
  if (focusedId) {
    const candidates = model.ancestors.get(focusedId) || [focusedId];
    const nodes = [...$('graph').querySelectorAll('[data-node]')];
    const target = candidates.map(id => nodes.find(node => node.dataset.node === id)).find(Boolean);
    (target || $('breadcrumbs').lastElementChild)?.focus({preventScroll: true});
  } else if (focused?.dataset.removeNode) {
    const control = [...$('graph').querySelectorAll('[data-remove-node]')].find(node => node.dataset.removeNode === focused.dataset.removeNode);
    const recovery = !$('restore-removed').hidden ? $('restore-removed') : $('breadcrumbs').lastElementChild;
    (control || recovery)?.focus({preventScroll: true});
  } else if (restoreNavigation || (focused && (focused.disabled || !focused.getClientRects().length))) $('breadcrumbs').lastElementChild?.focus({preventScroll: true});
}

// View links are specific to this snapshot. Keep browser page navigation intact;
// the separate in-page Undo stack remains responsible for diagram actions.
let lastViewHash = location.hash;
let viewSaveTimer = null, cameraSettleTimer = null, viewSavePending = false, lastViewSaveAt = -Infinity;
function viewUrlWarning(message) {
  $('view-url-status').textContent = message;
  $('view-url-status').hidden = !message;
}
function cancelViewSave() {
  clearTimeout(viewSaveTimer); clearTimeout(cameraSettleTimer);
  viewSaveTimer = null; cameraSettleTimer = null; viewSavePending = false;
}
function saveViewUrl() {
  cancelViewSave();
  let retry = false;
  try {
    const hash = OverarcherViewUrl.write(location.hash, payload, state, selection, camera);
    if (hash !== location.hash) {
      const url = new URL(location.href); url.hash = hash;
      lastViewSaveAt = performance.now();
      history.replaceState(history.state, '', url);
      // Chrome can silently suppress history updates under navigation throttling.
      if (location.hash !== hash) {
        retry = true;
        throw new Error('The browser delayed saving the view. Retrying shortly.');
      }
    }
    lastViewHash = location.hash;
    viewUrlWarning('');
  } catch (error) {
    viewUrlWarning('The current view could not be saved in the URL. ' + error.message);
    if (retry || error.name === 'SecurityError') {
      viewSavePending = true;
      viewSaveTimer = setTimeout(flushViewUrl, 500);
    }
  }
}
function flushViewUrl() {
  if (viewSavePending) saveViewUrl();
}
function settleCamera() {
  clearTimeout(cameraSettleTimer);
  cameraSettleTimer = setTimeout(flushViewUrl, 150);
}
function queueViewUrl() {
  viewSavePending = true;
  if (viewSaveTimer !== null) return;
  // Keep the camera smooth while staying below browser history write limits.
  // Completed gestures and navigation intent flush the final position immediately.
  const delay = Math.max(0, 400 - (performance.now() - lastViewSaveAt));
  if (!delay) saveViewUrl();
  else viewSaveTimer = setTimeout(() => { viewSaveTimer = null; flushViewUrl(); }, delay);
}
function restoreViewUrl() {
  cancelViewSave();
  drag = null;
  let restored = null, warning = '';
  try {
    restored = OverarcherViewUrl.read(location.hash, payload, model);
    if (restored) {
      const projected = OverarcherModel.project(model, restored.state);
      const sameIds = (a, b) => JSON.stringify([...a].sort()) === JSON.stringify([...b].sort());
      if (projected.scope !== restored.state.scope ||
          !sameIds(projected.expanded, restored.state.expanded) ||
          !sameIds(projected.removalRoots, restored.state.viewRemoved) ||
          !validSelection(restored.selection, projected)) {
        throw new Error('Its components or selection do not match this view.');
      }
    }
  } catch (error) {
    restored = null;
    warning = 'Could not restore the saved view: ' + error.message + ' Showing the generated initial view.';
  }
  state = restored ? restored.state : initialState();
  selection = restored ? restored.selection : null;
  undoHistory.length = 0;
  $('search').value = '';
  render(restored ? 'Saved view restored. Undo starts with your next diagram change.' : '');
  if (restored) { camera = restored.camera; applyCamera(false); }
  lastViewHash = location.hash;
  viewUrlWarning(warning);
}
function navigateViewUrl() {
  if (location.hash !== lastViewHash) restoreViewUrl();
}
window.addEventListener('hashchange', navigateViewUrl);
window.addEventListener('popstate', navigateViewUrl);

function applyCamera(save = true) {
  $('graph').setAttribute('viewBox', `${camera.x} ${camera.y} ${camera.width} ${camera.height}`);
  if (save === 'gesture') queueViewUrl();
  else if (save) saveViewUrl();
}
function fit(save = true) {
  const ratio = $('graph').clientWidth / $('graph').clientHeight;
  const width = Math.max(bounds.width, bounds.height * ratio), height = width / ratio;
  camera = {x: bounds.x + (bounds.width - width) / 2, y: bounds.y + (bounds.height - height) / 2, width, height}; applyCamera(save);
}
function zoom(factor, x = .5, y = .5, gesture = false) {
  const width = Math.max(120, Math.min(100000, camera.width * factor)), ratio = width / camera.width;
  camera.x += camera.width * x * (1 - ratio); camera.y += camera.height * y * (1 - ratio);
  camera.width = width; camera.height *= ratio; applyCamera(gesture ? 'gesture' : true);
}
let drag = null, dragged = false;
$('graph').addEventListener('wheel', event => {
  event.preventDefault(); const rect = $('graph').getBoundingClientRect();
  zoom(Math.exp(event.deltaY * .001), (event.clientX - rect.left) / rect.width, (event.clientY - rect.top) / rect.height, true);
  settleCamera();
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
    applyCamera('gesture');
  }
};
window.addEventListener('pointerup', () => { drag = null; flushViewUrl(); });
window.addEventListener('pointercancel', () => { drag = null; flushViewUrl(); });
window.addEventListener('blur', flushViewUrl);
window.addEventListener('mouseout', event => { if (!event.relatedTarget) flushViewUrl(); });
window.addEventListener('pagehide', flushViewUrl);
window.addEventListener('beforeunload', flushViewUrl);
$('fit').onclick = () => fit(); $('zoom-in').onclick = () => zoom(.8); $('zoom-out').onclick = () => zoom(1.25);
$('undo').onclick = undo;
$('undo').title = 'Undo the last diagram change (Ctrl+Z / ⌘Z)';
$('restore-removed').onclick = () => change('Removed components restored.', () => { state.viewRemoved.clear(); selection = null; });
$('collapse').onclick = () => change('All components and contexts collapsed.', () => { state.expanded.clear(); state.context.open = []; });
$('reset').onclick = () => change('Initial view restored.', () => { state = initialState(); selection = null; $('search').value = ''; });
$('restore-excluded').onclick = () => change('Initially excluded components and observations restored.', () => { state.patterns = []; selection = null; });
window.addEventListener('keydown', event => {
  if (event.key === 'F5' || ((event.ctrlKey || event.metaKey) && ['r', 'l'].includes(event.key.toLowerCase()))) flushViewUrl();
  if ((event.ctrlKey || event.metaKey) && !event.shiftKey && event.key.toLowerCase() === 'z' && undoHistory.length && !event.target.closest('input, textarea, [contenteditable]')) {
    event.preventDefault(); undo();
  }
});
$('search').oninput = search;
$('source-editor').onchange = inspect;
$('export').onclick = () => {
  const evidence = [...new Set([...view.links.flatMap(l => l.evidence), ...view.unresolved])].sort((a, b) => a - b);
  const output = {
    schema: 'overarcher-prototype-1', analysis: analysis.mode, scope: elements[view.scope],
    expanded: [...view.expanded].sort(), blocks: [...view.visible].sort().map(id => elements[id]), relationships: view.links,
    evidence: Object.fromEntries(evidence.map(id => [id, payload.snapshot.uses[id]])),
    exclusions: {patterns: state.patterns, matched_roots: view.matchedRoots, removed_elements: view.removed.size, removed_observations: view.removedObservations},
    coverage: {internal_observations: view.hidden.length, unresolved_observations: view.unresolved.length, notes: payload.snapshot.limitations.length, complete: analysis.complete},
    limitations: payload.snapshot.limitations,
  };
  if (payload.snapshot.analysis) output.analysis_metadata = payload.snapshot.analysis;
  output.context = view.context; output.roots = view.roots; output.view_removed = view.removalRoots;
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
    change('Displayed kinds updated; uses retained.', () => {
      state.kinds = [...$('kinds').querySelectorAll('input:checked')].map(input => input.value).sort();
      selection = null;
    });
  };
  label.append(input, document.createTextNode(kind.replaceAll('_', ' '))); $('kinds').append(label);
}
$('all-kinds').onclick = () => change('All element kinds shown.', () => { state.kinds = null; selection = null; });
$('struct-kinds').onclick = () => change('Structs and containing hierarchy shown; uses retained.', () => { state.kinds = ['struct']; selection = null; });
$('project').textContent = payload.project;
document.title = `${payload.project.split('/').filter(Boolean).at(-1) || 'Project'} · Overarcher`;
for (const note of payload.snapshot.limitations) $('limitations').append(element('p', note, 'path'));
window.addEventListener('resize', () => { fit('gesture'); settleCamera(); });
restoreViewUrl();
