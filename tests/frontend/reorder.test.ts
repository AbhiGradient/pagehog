import { describe, expect, it } from 'vitest';

import { isNoOpMove, selectRange, stepTarget, targetIndex } from '../../src/features/pages/reorder';

const order = [10, 11, 12, 13, 14];

describe('reorder helpers', () => {
  it('maps an insertion slot to an index among the staying pages', () => {
    expect(targetIndex(order, [11], 4)).toBe(3);
    expect(targetIndex(order, [11, 12], 5)).toBe(3);
    expect(targetIndex(order, [14], 0)).toBe(0);
  });

  it('detects moves that change nothing', () => {
    expect(isNoOpMove(order, [11], 1)).toBe(true);
    expect(isNoOpMove(order, [11], 2)).toBe(true);
    expect(isNoOpMove(order, [11], 3)).toBe(false);
  });

  it('computes step targets', () => {
    expect(stepTarget(order, [10], -1)).toBeNull();
    expect(stepTarget(order, [14], 1)).toBeNull();
    expect(stepTarget(order, [12], -1)).toBe(1);
    expect(stepTarget(order, [12], 1)).toBe(3);
    expect(stepTarget(order, [], 1)).toBeNull();
  });

  it('selects ranges in either direction', () => {
    expect(selectRange(order, 11, 13)).toEqual([11, 12, 13]);
    expect(selectRange(order, 13, 11)).toEqual([11, 12, 13]);
    expect(selectRange(order, 99, 12)).toEqual([12]);
  });
});
