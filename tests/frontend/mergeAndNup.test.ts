import { describe, expect, it } from 'vitest';

import {
  canMerge,
  type MergeEntry,
  moveEntry,
  totalPages,
} from '../../src/features/merger/mergeList';
import { applyPreset, DEFAULT_FORM, toConfig } from '../../src/features/nup/nupConfig';

const entry = (key: number, over: Partial<MergeEntry> = {}): MergeEntry => ({
  key,
  path: `/f${key}.pdf`,
  password: null,
  pageCount: key,
  checking: false,
  error: null,
  ...over,
});

describe('merge list', () => {
  it('moves entries to an insertion slot', () => {
    const items = [1, 2, 3, 4];
    expect(moveEntry(items, 0, 3)).toEqual([2, 3, 1, 4]);
    expect(moveEntry(items, 3, 0)).toEqual([4, 1, 2, 3]);
    expect(moveEntry(items, 1, 2)).toEqual([1, 2, 3, 4]);
    expect(moveEntry(items, 9, 0)).toEqual(items);
  });

  it('requires two valid files', () => {
    expect(canMerge([entry(1)])).toBe(false);
    expect(canMerge([entry(1), entry(2)])).toBe(true);
    expect(canMerge([entry(1), entry(2, { checking: true })])).toBe(false);
    expect(canMerge([entry(1), entry(2, { error: { code: 'x', message: 'bad' } })])).toBe(false);
  });

  it('totals valid pages', () => {
    expect(
      totalPages([entry(2), entry(3), entry(4, { error: { code: 'x', message: 'bad' } })]),
    ).toBe(5);
  });
});

describe('n-up form', () => {
  it('applies presets', () => {
    expect(applyPreset(DEFAULT_FORM, '9')).toMatchObject({ rows: 3, cols: 3, preset: '9' });
    expect(applyPreset(DEFAULT_FORM, 'custom')).toMatchObject({ rows: 1, cols: 2 });
  });

  it('converts millimetres to points', () => {
    const config = toConfig({ ...DEFAULT_FORM, marginTop: 25.4 }, 4);
    expect(typeof config).toBe('object');
    if (typeof config === 'object') expect(config.margin_top).toBeCloseTo(72);
  });

  it('parses a custom order or explains the problem', () => {
    const ok = toConfig({ ...DEFAULT_FORM, orderMode: 'custom', customOrder: '3-1' }, 4);
    expect(ok).toMatchObject({ page_order: { kind: 'custom', pages: [2, 1, 0] } });
    expect(typeof toConfig({ ...DEFAULT_FORM, orderMode: 'custom', customOrder: '9' }, 4)).toBe(
      'string',
    );
    expect(typeof toConfig({ ...DEFAULT_FORM, marginLeft: -1 }, 4)).toBe('string');
  });
});
