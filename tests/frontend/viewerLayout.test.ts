import { describe, expect, it } from 'vitest';

import {
  computeLayout,
  nextZoom,
  pageAt,
  resolveScale,
  visibleRange,
} from '../../src/features/viewer/layout';

const pages = [
  { width: 100, height: 200 },
  { width: 100, height: 100 },
  { width: 200, height: 100 },
];

describe('viewer layout', () => {
  it('stacks pages with gaps and padding', () => {
    const layout = computeLayout(pages, { scale: 1, gap: 10, pad: 20 });
    expect(layout.offsets).toEqual([20, 230, 340]);
    expect(layout.total).toBe(460);
    expect(layout.contentWidth).toBe(200);
  });

  it('finds the page at a position', () => {
    const layout = computeLayout(pages, { scale: 1, gap: 10, pad: 20 });
    expect(pageAt(layout, 0)).toBe(0);
    expect(pageAt(layout, 229)).toBe(0);
    expect(pageAt(layout, 230)).toBe(1);
    expect(pageAt(layout, 5000)).toBe(2);
  });

  it('limits the visible range', () => {
    const many = Array.from({ length: 1000 }, () => ({ width: 100, height: 100 }));
    const layout = computeLayout(many, { scale: 1, gap: 0, pad: 0 });
    const [first, last] = visibleRange(layout, 5000, 300, 0);
    expect(first).toBe(50);
    expect(last).toBe(53);
  });

  it('resolves fit modes and custom zoom', () => {
    const container = { width: 548, height: 448 };
    expect(resolveScale({ kind: 'fit-width' }, container, pages, 0, 24, 1.5)).toBeCloseTo(2.5);
    expect(resolveScale({ kind: 'fit-page' }, container, pages, 0, 24, 1.5)).toBeCloseTo(2);
    expect(resolveScale({ kind: 'custom', zoom: 2 }, container, pages, 0, 24, 1.5)).toBe(3);
  });

  it('steps zoom within bounds', () => {
    expect(nextZoom(1, 1)).toBe(1.1);
    expect(nextZoom(1, -1)).toBe(0.9);
    expect(nextZoom(6, 1)).toBe(6);
    expect(nextZoom(0.25, -1)).toBe(0.1);
  });
});
