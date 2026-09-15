// Private, versioned HTML view URLs. No DOM, browser history, or source credentials.
const OverarcherViewUrl = (() => {
  const FIELD = 'overarcher', VERSION = 1, MAX_HASH_LENGTH = 1024 * 1024;
  const KINDS = new Set(['struct', 'enum', 'trait', 'type_alias', 'function', 'method', 'field']);
  const SIDES = new Set(['incoming', 'outgoing']);
  const invalid = detail => { throw new Error(`The saved view ${detail}.`); };
  function object(value, keys, label) {
    if (!value || typeof value !== 'object' || Array.isArray(value) ||
        Object.keys(value).length !== keys.length || !keys.every(key => Object.hasOwn(value, key))) invalid(`has invalid ${label}`);
  }
  function strings(value, limit, valid, label, sorted = true) {
    if (!Array.isArray(value) || value.length > limit ||
        value.some(item => typeof item !== 'string' || item.length > 32768 || !valid(item))) invalid(`has invalid ${label}`);
    return sorted ? [...new Set(value)].sort() : [...value];
  }
  function validated(value, payload, model) {
    object(value, ['version', 'snapshot', 'state', 'selection', 'camera'], 'data');
    if (value.version !== VERSION) invalid('uses an unsupported format version');
    if (typeof value.snapshot !== 'string' || value.snapshot !== payload.snapshot_id) invalid('belongs to a different source snapshot');
    const elements = model.snapshot.elements, size = Object.keys(elements).length;
    const known = id => typeof id === 'string' && Object.hasOwn(elements, id);
    const ids = (value, label) => strings(value, size, known, label);
    object(value.state, ['scope', 'expanded', 'patterns', 'kinds', 'context', 'viewRemoved'], 'view settings');
    const raw = value.state;
    if (!known(raw.scope)) invalid('refers to an unknown focused component');
    object(raw.context, ['scope', 'boundary_nodes', 'incoming', 'outgoing', 'open'], 'context');
    if (raw.context.scope !== raw.scope) invalid('has context for a different focus');
    const context = {
      scope: raw.context.scope,
      boundary_nodes: ids(raw.context.boundary_nodes, 'context boundaries'),
      incoming: ids(raw.context.incoming, 'incoming context'),
      outgoing: ids(raw.context.outgoing, 'outgoing context'),
      open: strings(raw.context.open, 2, side => SIDES.has(side), 'context directions'),
    };
    const state = {
      scope: raw.scope,
      expanded: new Set(ids(raw.expanded, 'expanded components')),
      patterns: strings(raw.patterns, 4096, () => true, 'exclusion patterns', false),
      kinds: raw.kinds === null ? null : strings(raw.kinds, KINDS.size, kind => KINDS.has(kind), 'element kinds'),
      context,
      viewRemoved: new Set(ids(raw.viewRemoved, 'removed components')),
    };
    let selection = null;
    if (value.selection !== null) {
      const selected = value.selection;
      if (selected && Object.hasOwn(selected, 'node')) {
        object(selected, ['node'], 'inspected component');
        if (!known(selected.node) && !['@incoming', '@outgoing', '@self'].includes(selected.node)) invalid('refers to an unknown inspected component');
        selection = {node: selected.node};
      } else if (selected && Object.hasOwn(selected, 'edge')) {
        object(selected, ['edge'], 'inspected relationship');
        let endpoints;
        try { endpoints = JSON.parse(selected.edge); } catch { invalid('has an invalid inspected relationship'); }
        if (!Array.isArray(endpoints) || endpoints.length !== 2 || endpoints.some(id => !known(id) && !['@incoming', '@outgoing', '@self'].includes(id)) ||
            selected.edge !== JSON.stringify(endpoints)) invalid('has an invalid inspected relationship');
        selection = {edge: selected.edge};
      } else {
        object(selected, ['unresolved'], 'inspected observations');
        if (selected.unresolved !== true) invalid('has invalid inspected observations');
        selection = {unresolved: true};
      }
    }
    object(value.camera, ['x', 'y', 'width', 'height'], 'camera position');
    const {x, y, width, height} = value.camera;
    if (![x, y, width, height, x + width, x - width, y + height, y - height, width / height, height / width].every(Number.isFinite) ||
        width <= 0 || height <= 0 || width / height === 0 || height / width === 0) invalid('has an invalid camera position');
    // SVG stores viewBox numbers as floats. Finite doubles can still overflow
    // those numbers, or turn positive dimensions into zero and hide the graph.
    const [sx, sy, sw, sh] = [x, y, width, height].map(Math.fround);
    if (![sx, sy, sw, sh, sx + sw, sx - sw, sy + sh, sy - sh, sw / sh, sh / sw].every(number => Number.isFinite(Math.fround(number))) ||
        sw <= 0 || sh <= 0 || Math.fround(sw / sh) === 0 || Math.fround(sh / sw) === 0) invalid('has a camera position outside the SVG display range');
    // Check representability without rounding the saved camera: ordinary views
    // must retain their original precision through successive reloads.
    return {state, selection, camera: {x, y, width, height}};
  }
  function parts(hash) {
    const raw = hash.startsWith('#') ? hash.slice(1) : hash;
    return raw ? raw.split('&') : [];
  }
  function ours(part) { return part.split('=', 1)[0] === FIELD; }
  function encode(value) {
    const bytes = new TextEncoder().encode(JSON.stringify(value));
    let binary = '';
    for (let offset = 0; offset < bytes.length; offset += 32768) binary += String.fromCharCode(...bytes.subarray(offset, offset + 32768));
    return btoa(binary).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
  }
  function read(hash, payload, model) {
    const saved = parts(hash).filter(ours);
    if (!saved.length) return null;
    if (hash.length > MAX_HASH_LENGTH) invalid('is too large');
    if (saved.length !== 1) invalid('contains more than one view');
    const encoded = saved[0].slice(FIELD.length + 1);
    if (!/^[A-Za-z0-9_-]+$/.test(encoded) || encoded.length % 4 === 1) invalid('has invalid URL encoding');
    let value;
    try {
      const binary = atob(encoded.replaceAll('-', '+').replaceAll('_', '/') + '='.repeat((4 - encoded.length % 4) % 4));
      value = JSON.parse(new TextDecoder('utf-8', {fatal: true}).decode(Uint8Array.from(binary, char => char.charCodeAt(0))));
    } catch { invalid('could not be decoded'); }
    return validated(value, payload, model);
  }
  function write(hash, payload, state, selection, camera) {
    const value = {
      version: VERSION,
      snapshot: payload.snapshot_id,
      state: {
        scope: state.scope, expanded: [...state.expanded], patterns: state.patterns, kinds: state.kinds,
        context: state.context, viewRemoved: [...state.viewRemoved],
      },
      selection, camera,
    };
    // Run the same validation for generated URLs so every written view is readable.
    const checked = validated(value, payload, {snapshot: payload.snapshot});
    value.state = {...checked.state, expanded: [...checked.state.expanded], viewRemoved: [...checked.state.viewRemoved]};
    value.selection = checked.selection; value.camera = checked.camera;
    const replacement = `${FIELD}=${encode(value)}`, entries = parts(hash), output = [];
    let replaced = false;
    for (const entry of entries) {
      if (!ours(entry)) output.push(entry);
      else if (!replaced) { output.push(replacement); replaced = true; }
    }
    if (!replaced) output.push(replacement);
    const result = '#' + output.join('&');
    if (result.length > MAX_HASH_LENGTH) throw new Error('This view is too large to save in its URL.');
    return result;
  }
  return {read, write};
})();
