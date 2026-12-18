export function targetIndex(order: number[], moving: number[], insertBefore: number): number {
  const set = new Set(moving);
  let count = 0;
  for (let index = 0; index < Math.min(insertBefore, order.length); index += 1) {
    if (!set.has(order[index]!)) count += 1;
  }
  return count;
}

export function isNoOpMove(order: number[], moving: number[], insertBefore: number): boolean {
  const set = new Set(moving);
  const staying = order.filter((id) => !set.has(id));
  const to = targetIndex(order, moving, insertBefore);
  const next = [
    ...staying.slice(0, to),
    ...order.filter((id) => set.has(id)),
    ...staying.slice(to),
  ];
  return next.every((id, index) => id === order[index]);
}

export function stepTarget(order: number[], selected: number[], delta: -1 | 1): number | null {
  const set = new Set(selected);
  const positions = order.flatMap((id, index) => (set.has(id) ? [index] : []));
  if (positions.length === 0) return null;
  const first = positions[0]!;
  const last = positions[positions.length - 1]!;
  if (delta < 0 && first === 0) return null;
  if (delta > 0 && last === order.length - 1) return null;
  return delta < 0 ? first - 1 : first + 1;
}

export function selectRange(order: number[], anchor: number, target: number): number[] {
  const a = order.indexOf(anchor);
  const b = order.indexOf(target);
  if (a < 0 || b < 0) return [target];
  const [from, to] = a < b ? [a, b] : [b, a];
  return order.slice(from, to + 1);
}
