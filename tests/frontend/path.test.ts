import { describe, expect, it } from 'vitest';

import { baseName } from '../../src/utils/path';

describe('baseName', () => {
  it('handles Windows and POSIX separators and trailing slashes', () => {
    expect(baseName('C:\\Users\\me\\Documents\\a b.pdf')).toBe('a b.pdf');
    expect(baseName('/home/me/a.pdf')).toBe('a.pdf');
    expect(baseName('D:\\Scans\\')).toBe('Scans');
    expect(baseName('plain.pdf')).toBe('plain.pdf');
  });
});
