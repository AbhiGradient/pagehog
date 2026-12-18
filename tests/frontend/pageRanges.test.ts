import { describe, expect, it } from 'vitest';

import { parsePageSequence } from '../../src/utils/pageRanges';

describe('parsePageSequence', () => {
  it('parses lists and ranges into zero-based indices', () => {
    expect(parsePageSequence('1, 3-5 2', 6)).toEqual([0, 2, 3, 4, 1]);
  });

  it('supports descending ranges', () => {
    expect(parsePageSequence('4-2', 4)).toEqual([3, 2, 1]);
  });

  it('rejects empty, malformed and out of range input', () => {
    expect(typeof parsePageSequence('', 3)).toBe('string');
    expect(typeof parsePageSequence('a', 3)).toBe('string');
    expect(typeof parsePageSequence('0', 3)).toBe('string');
    expect(typeof parsePageSequence('1-9', 3)).toBe('string');
  });
});
