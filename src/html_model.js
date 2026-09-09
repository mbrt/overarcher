// Prototype browser projection. Keep these rules aligned with Snapshot in model.rs.
// Pure functions: no DOM, storage, or layout state.
const OverarcherModel = (() => {
  function wildcard(pattern, value) {
    const chars = [...value], matched = Array(chars.length + 1).fill(false);
    matched[0] = true;
    for (const token of pattern) {
      if (token === '*') {
        for (let i = 1; i < matched.length; i++) matched[i] ||= matched[i - 1];
      } else {
        for (let i = chars.length; i > 0; i--) {
          matched[i] = matched[i - 1] && (token === '?' || token === chars[i - 1]);
        }
        matched[0] = false;
      }
    }
    return matched[chars.length];
  }

  function index(snapshot) {
    const children = new Map(), ancestors = new Map();
    for (const element of Object.values(snapshot.elements)) {
      if (!children.has(element.parent)) children.set(element.parent, []);
      children.get(element.parent).push(element.id);
      const chain = [];
      for (let id = element.id; id; id = snapshot.elements[id]?.parent) chain.push(id);
      ancestors.set(element.id, chain);
    }
    return {snapshot, children, ancestors};
  }

  function capture(model, scope, starting) {
    const {snapshot, ancestors} = model;
    const inside = (parent, id) => ancestors.get(id)?.includes(parent) || false;
    const boundaryNodes = new Set((starting.context?.boundary_nodes || []).filter(id => !inside(starting.scope, id) && ![...starting.visible].some(root => inside(root, id))));
    for (const id of starting.visible) boundaryNodes.add(id);
    boundaryNodes.add(starting.scope); boundaryNodes.delete('workspace');
    function boundary(endpoint) {
      const chain = ancestors.get(endpoint) || [];
      const displayed = chain.find(id => boundaryNodes.has(id));
      if (displayed) return displayed;
      return chain.find(id => inside(snapshot.elements[id]?.parent, scope)) || endpoint;
    }
    const incoming = new Set(), outgoing = new Set();
    for (const use of snapshot.uses) {
      const from = snapshot.elements[use.member] ? use.member : use.from, to = use.target_member || use.to;
      if (!to) continue;
      const fromInside = inside(scope, from), toInside = inside(scope, to);
      if (fromInside === toInside) continue;
      (fromInside ? outgoing : incoming).add(boundary(fromInside ? to : from));
    }
    for (const id of [...incoming, ...outgoing]) boundaryNodes.add(id);
    return {scope, boundary_nodes: [...boundaryNodes].sort(), incoming: [...incoming].sort(), outgoing: [...outgoing].sort(), open: [], dismissed: []};
  }

  function removalRoots(model, state) {
    const inside = (scope, id) => model.ancestors.get(id)?.includes(scope) || false;
    return [...new Set(state.viewRemoved || state.view_removed || [])].filter(id => model.snapshot.elements[id] && !inside(id, state.scope)).filter((id, _, ids) => !ids.some(parent => parent !== id && inside(parent, id))).sort();
  }

  function project(model, state) {
    const {snapshot, children, ancestors} = model, elements = snapshot.elements;
    const inside = (scope, id) => ancestors.get(id)?.includes(scope) || false;
    const matched = new Set();
    for (const element of Object.values(elements)) {
      const parts = element.id.split('::');
      const names = [element.name, element.id, ...parts.slice(1).map((_, i) => parts.slice(i + 1).join('::'))];
      if (element.id !== 'workspace' && state.patterns.some(p => names.some(n => wildcard(p, n)))) matched.add(element.id);
    }
    const removed = new Set([...ancestors].filter(([, chain]) => chain.some(id => matched.has(id))).map(([id]) => id));
    const explicitRemovals = removalRoots(model, state);
    const viewRemoved = new Set([...ancestors].filter(([, chain]) => chain.some(id => explicitRemovals.includes(id))).map(([id]) => id));
    const rawAllowed = new Set(), allowed = new Set();
    for (const element of Object.values(elements)) {
      if (state.kinds == null || ['workspace', 'package', 'crate', 'module'].includes(element.kind) || state.kinds.includes(element.kind)) {
        for (const id of ancestors.get(element.id)) {
          rawAllowed.add(id);
          if (!removed.has(element.id)) allowed.add(id);
        }
      }
    }
    const scope = (ancestors.get(state.scope) || ['workspace']).find(id => allowed.has(id));
    const initialVisible = new Set((children.get(scope) || []).filter(id => rawAllowed.has(id)));
    for (const id of state.expanded) {
      const chain = ancestors.get(id) || [];
      if (!rawAllowed.has(id) || !chain.includes(scope)) continue;
      for (const ancestor of chain.slice(0, chain.indexOf(scope))) for (const child of children.get(ancestor) || []) if (rawAllowed.has(child)) initialVisible.add(child);
    }
    const captured = state.context?.scope === scope ? state.context : capture(model, scope, {scope, visible: initialVisible, context: state.context});
    const context = {...captured, dismissed: captured.dismissed || [], open: captured.open.filter(side => !captured.dismissed?.includes(side))};
    const external = new Set(context.open.flatMap(side => context[side]).filter(id => !viewRemoved.has(id)));
    const members = new Set([...ancestors].filter(([id, chain]) => !removed.has(id) && (chain.includes(scope) || chain.some(id => external.has(id)))).map(([id]) => id));
    const navigable = new Set(members), externalRoots = new Set();
    for (const root of external) {
      if (removed.has(root)) continue;
      for (const id of ancestors.get(root) || []) {
        if (id === scope || viewRemoved.has(id)) break;
        navigable.add(id);
        if (allowed.has(id)) { externalRoots.add(id); break; }
      }
    }
    const activeChildren = id => (children.get(id) || []).filter(child => child !== scope && !viewRemoved.has(child) && allowed.has(child) && navigable.has(child) && !externalRoots.has(child));
    const expanded = new Set();
    for (const id of state.expanded) {
      const chain = ancestors.get(id) || [];
      const own = chain.indexOf(scope), boundary = own >= 0 ? own : chain.findIndex(id => externalRoots.has(id));
      if (viewRemoved.has(id) || !allowed.has(id) || !navigable.has(id) || boundary < 0 || !(children.get(id) || []).length) continue;
      for (const ancestor of chain.slice(0, boundary + (own < 0 ? 1 : 0))) if (activeChildren(ancestor).length) expanded.add(ancestor);
    }
    const roots = new Set([...activeChildren(scope), ...externalRoots]), visible = new Set(roots);
    for (const id of expanded) for (const child of activeChildren(id)) visible.add(child);
    const bucket = id => {
      const ancestor = (ancestors.get(id) || []).find(id => id === scope || visible.has(id));
      return ancestor === scope ? '@self' : ancestor;
    };
    const outsideBucket = id => (ancestors.get(id) || []).find(id => id !== scope && visible.has(id));
    const links = new Map(), hidden = [], unresolved = [];
    let removedObservations = 0;
    snapshot.uses.forEach((use, evidence) => {
      if ([use.from, use.to, use.member, use.target_member].some(id => removed.has(id))) { removedObservations++; return; }
      const source = elements[use.member] ? use.member : use.from, target = use.target_member || use.to;
      const fromInside = inside(scope, source), toInside = target && inside(scope, target);
      if ((!fromInside && toInside && context.dismissed.includes('incoming')) || (fromInside && target && !toInside && context.dismissed.includes('outgoing'))) return;
      if (!fromInside && !toInside && !members.has(source)) return;
      const from = fromInside ? bucket(source) : toInside && !context.open.includes('incoming') ? '@incoming' : outsideBucket(source) || (toInside ? '@incoming' : null);
      if (!from) return;
      if (!target) { unresolved.push(evidence); return; }
      const to = toInside ? bucket(target) : fromInside && !context.open.includes('outgoing') ? '@outgoing' : outsideBucket(target) || (fromInside ? '@outgoing' : null);
      if (!to || (!fromInside && !toInside && !members.has(target))) return;
      if (from === to && from !== '@self' && !expanded.has(from)) { hidden.push(evidence); return; }
      const key = JSON.stringify([from, to, use.kind]);
      if (!links.has(key)) links.set(key, {from, to, kind: use.kind, evidence: []});
      links.get(key).evidence.push(evidence);
    });
    const pairs = new Map();
    for (const link of links.values()) {
      const key = JSON.stringify([link.from, link.to]);
      if (!pairs.has(key)) pairs.set(key, {key, from: link.from, to: link.to, evidence: [], kinds: {}});
      const pair = pairs.get(key);
      pair.evidence.push(...link.evidence); pair.kinds[link.kind] = link.evidence.length;
    }
    for (const side of ['incoming', 'outgoing']) if (!context.dismissed.includes(side) && context[side].some(id => elements[id] && !removed.has(id))) roots.add(`@${side}`);
    if ([...links.values()].some(link => link.from === '@self' || link.to === '@self')) roots.add('@self');
    const matchedRoots = [...matched].filter(id => !ancestors.get(id).slice(1).some(parent => matched.has(parent))).sort();
    return {scope, context, roots: [...roots].sort(), expanded, visible, removed, viewRemoved, removalRoots: explicitRemovals, allowed, matchedRoots, activeChildren, links: [...links.values()], pairs: [...pairs.values()], hidden, unresolved, removedObservations};
  }

  function captureContext(model, state, scope) {
    // Filters remain reversible: preserve dormant external boundaries from the
    // full snapshot, while project removes their boxes and observations.
    return capture(model, scope, project(model, {...state, patterns: []}));
  }

  // Opening a partially disclosed direction restores its removed boundaries and
  // contents. Overlap also covers a captured member represented by a kind-visible ancestor.
  function contextRemovalRoots(model, state, side) {
    const context = state.context?.scope === state.scope ? state.context : project(model, state).context;
    return removalRoots(model, state).filter(id => (context[side] || []).some(boundary => model.ancestors.get(id)?.includes(boundary) || model.ancestors.get(boundary)?.includes(id)));
  }

  function scale(pairs) {
    const counts = pairs.map(p => p.evidence.length).sort((a, b) => a - b);
    const min = counts[0] || 0, max = counts.at(-1) || 0;
    const median = counts.length ? (counts[Math.floor((counts.length - 1) / 2)] + counts[Math.floor(counts.length / 2)]) / 2 : 0;
    return {min, median, max, width: count => min === max ? 3 : 1.5 + 4.5 * (Math.log(count) - Math.log(min)) / (Math.log(max) - Math.log(min))};
  }
  return {wildcard, index, project, captureContext, contextRemovalRoots, scale};
})();
