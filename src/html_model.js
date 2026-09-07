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
    const activeChildren = id => (children.get(id) || []).filter(child => allowed.has(child));
    const expanded = new Set();
    for (const id of state.expanded) {
      const chain = ancestors.get(id) || [];
      if (!allowed.has(id) || !chain.includes(scope) || !activeChildren(id).length) continue;
      for (const ancestor of chain.slice(0, chain.indexOf(scope))) expanded.add(ancestor);
    }
    const visible = new Set(activeChildren(scope));
    for (const id of expanded) for (const child of activeChildren(id)) visible.add(child);
    const buckets = new Map();
    function bucket(id) {
      if (id === scope) return '@self';
      if (!buckets.has(id)) {
        const ancestor = (ancestors.get(id) || []).find(a => visible.has(a) || a === scope);
        buckets.set(id, ancestor === scope ? '@self' : ancestor || '@outside');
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
      const from = bucket(elements[use.member] ? use.member : use.from);
      const target = use.target_member || use.to, to = target ? bucket(target) : null;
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
    return {scope, expanded, visible, removed, allowed, matchedRoots, activeChildren, links: [...links.values()], pairs: [...pairs.values()], hidden, unresolved, removedObservations};
  }

  function scale(pairs) {
    const counts = pairs.map(p => p.evidence.length).sort((a, b) => a - b);
    const min = counts[0] || 0, max = counts.at(-1) || 0;
    const median = counts.length ? (counts[Math.floor((counts.length - 1) / 2)] + counts[Math.floor(counts.length / 2)]) / 2 : 0;
    return {min, median, max, width: count => min === max ? 3 : 1.5 + 4.5 * (Math.log(count) - Math.log(min)) / (Math.log(max) - Math.log(min))};
  }
  return {wildcard, index, project, scale};
})();
