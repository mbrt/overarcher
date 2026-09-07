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

  function project(model, state) {
    const {snapshot, children, ancestors} = model, elements = snapshot.elements;
    const matched = new Set();
    for (const element of Object.values(elements)) {
      const parts = element.id.split('::');
      const names = [element.name, element.id, ...parts.slice(1).map((_, i) => parts.slice(i + 1).join('::'))];
      if (element.id !== 'workspace' && state.patterns.some(p => names.some(n => wildcard(p, n)))) matched.add(element.id);
    }
    const removed = new Set([...ancestors].filter(([, chain]) => chain.some(id => matched.has(id))).map(([id]) => id));
    const allowed = new Set();
    for (const element of Object.values(elements)) {
      if (removed.has(element.id)) continue;
      if (state.kinds == null || ['workspace', 'package', 'crate', 'module'].includes(element.kind) || state.kinds.includes(element.kind)) {
        for (const id of ancestors.get(element.id)) allowed.add(id);
      }
    }
    const scope = (ancestors.get(state.scope) || ['workspace']).find(id => allowed.has(id));
    const dependencies = state.dependencies || null;
    const members = dependencies ? new Set([...ancestors].filter(([, chain]) => chain.some(id => dependencies.components.includes(id))).map(([id]) => id).filter(id => !removed.has(id))) : null;
    const navigable = members ? new Set(members) : allowed;
    const roots = new Set();
    if (dependencies) {
      for (const root of dependencies.components) {
        if (root === '@outside') { roots.add(root); continue; }
        if (removed.has(root)) continue;
        for (const id of ancestors.get(root) || []) {
          navigable.add(id);
          if (allowed.has(id)) { roots.add(id); break; }
        }
      }
    } else for (const id of children.get(scope) || []) if (allowed.has(id)) roots.add(id);
    const activeChildren = id => (children.get(id) || []).filter(child => allowed.has(child) && navigable.has(child) && (!dependencies || !roots.has(child)));
    const expanded = new Set();
    for (const id of state.expanded) {
      const chain = ancestors.get(id) || [];
      const boundary = dependencies ? chain.findIndex(id => roots.has(id)) : chain.indexOf(scope);
      if (!allowed.has(id) || !navigable.has(id) || boundary < 0 || !(children.get(id) || []).length) continue;
      for (const ancestor of chain.slice(0, boundary + (dependencies ? 1 : 0))) if (activeChildren(ancestor).length) expanded.add(ancestor);
    }
    const visible = new Set([...roots].filter(id => !id.startsWith('@')));
    for (const id of expanded) for (const child of activeChildren(id)) visible.add(child);
    const buckets = new Map();
    function bucket(id) {
      if (!dependencies && id === scope) return '@self';
      if (!buckets.has(id)) {
        const ancestor = (ancestors.get(id) || []).find(a => visible.has(a) || (!dependencies && a === scope));
        buckets.set(id, !dependencies && ancestor === scope ? '@self' : ancestor || '@outside');
      }
      return buckets.get(id);
    }
    const links = new Map(), hidden = [], unresolved = [];
    let removedObservations = 0;
    snapshot.uses.forEach((use, evidence) => {
      if ([use.from, use.to, use.member, use.target_member].some(id => removed.has(id))) {
        removedObservations++;
        return;
      }
      const fromId = elements[use.member] ? use.member : use.from;
      if (dependencies && !members.has(fromId)) return;
      const from = bucket(fromId);
      const target = use.target_member || use.to;
      let to = target ? bucket(target) : null;
      if (dependencies && target && !members.has(target)) {
        if (dependencies.components.includes('@outside') && ancestors.get(fromId)?.includes(dependencies.selected) && !ancestors.get(target)?.includes(dependencies.starting_scope)) to = '@outside';
        else return;
      }
      if (from === '@outside' && (!to || to === '@outside')) return;
      if (!to) { unresolved.push(evidence); return; }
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
      pair.evidence.push(...link.evidence);
      pair.kinds[link.kind] = link.evidence.length;
    }
    const matchedRoots = [...matched].filter(id => !ancestors.get(id).slice(1).some(parent => matched.has(parent))).sort();
    return {scope, expanded, visible, roots: [...roots].sort(), dependencies, removed, allowed, matchedRoots, activeChildren, links: [...links.values()], pairs: [...pairs.values()], hidden, unresolved, removedObservations};
  }

  // Capture the displayed boundaries before collapsing anything. Subsequent
  // projections use these component IDs; they never follow dependencies again.
  function captureDependencies(model, state, selected) {
    const view = project(model, state), {snapshot, ancestors} = model;
    if (!snapshot.elements[selected] || (!view.visible.has(selected) && selected !== view.scope)) throw new Error('Choose a component displayed in the current view.');
    const components = new Set([selected]);
    for (const use of snapshot.uses) {
      if ([use.from, use.to, use.member, use.target_member].some(id => view.removed.has(id))) continue;
      const from = snapshot.elements[use.member] ? use.member : use.from, to = use.target_member || use.to;
      if (!to || !ancestors.get(from)?.includes(selected) || ancestors.get(to)?.includes(selected)) continue;
      const boundary = (ancestors.get(to) || []).find(id => view.visible.has(id) || id === view.scope);
      components.add(boundary || '@outside');
    }
    return {selected, components: [...components].sort(), starting_scope: view.scope, starting_expanded: [...view.expanded].sort()};
  }

  function scale(pairs) {
    const counts = pairs.map(p => p.evidence.length).sort((a, b) => a - b);
    const min = counts[0] || 0, max = counts.at(-1) || 0;
    const median = counts.length ? (counts[Math.floor((counts.length - 1) / 2)] + counts[Math.floor(counts.length / 2)]) / 2 : 0;
    return {min, median, max, width: count => min === max ? 3 : 1.5 + 4.5 * (Math.log(count) - Math.log(min)) / (Math.log(max) - Math.log(min))};
  }
  return {wildcard, index, project, captureDependencies, scale};
})();
