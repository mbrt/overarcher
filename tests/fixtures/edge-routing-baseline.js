// Exact path implementation from e09d772, retained only as an equivalence oracle.
function edgePath(from, to, pair, route) {
  const outgoing = view.pairs.filter(p => p.from === pair.from);
  const incoming = view.pairs.filter(p => p.to === pair.to);
  const sourceSlot = (outgoing.indexOf(pair) + 1) / (outgoing.length + 1);
  const targetSlot = (incoming.indexOf(pair) + 1) / (incoming.length + 1);
  const reciprocal = view.pairs.some(p => p.from === pair.to && p.to === pair.from);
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
