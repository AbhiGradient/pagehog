import { describe, expect, it } from 'vitest';

import css from '../../assets/themes/tokens.css?raw';

function block(selector: string): string {
  const start = css.indexOf(`${selector} {`);
  if (start < 0) throw new Error(`block ${selector} not found`);
  return css.slice(start, css.indexOf('}', start));
}

function token(blockText: string, name: string): string {
  const match = blockText.match(new RegExp(`--${name}:\\s*([^;]+);`));
  if (!match?.[1]) throw new Error(`token ${name} missing`);
  return match[1].trim();
}

function channel(value: number): number {
  const s = value / 255;
  return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function luminance(rgb: [number, number, number]): number {
  return 0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2]);
}

function parse(value: string): { rgb: [number, number, number]; alpha: number } {
  if (value.startsWith('#')) {
    const hex = value.slice(1);
    return {
      rgb: [
        parseInt(hex.slice(0, 2), 16),
        parseInt(hex.slice(2, 4), 16),
        parseInt(hex.slice(4, 6), 16),
      ],
      alpha: 1,
    };
  }
  const parts = value
    .replace(/rgba?\(|\)/g, '')
    .split(',')
    .map((part) => parseFloat(part));
  return { rgb: [parts[0]!, parts[1]!, parts[2]!], alpha: parts[3] ?? 1 };
}

function over(foreground: string, background: string): [number, number, number] {
  const fg = parse(foreground);
  const bg = parse(background);
  return fg.rgb.map((c, i) => Math.round(c * fg.alpha + bg.rgb[i]! * (1 - fg.alpha))) as [
    number,
    number,
    number,
  ];
}

function contrast(foreground: string, background: string): number {
  const a = luminance(over(foreground, background));
  const b = luminance(parse(background).rgb);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const themes = {
  dark: block(":root,\n:root[data-theme='dark']"),
  light: block(":root[data-theme='light']"),
  lightFollowingSystem: block(':root:not([data-theme])'),
};

describe('theme tokens', () => {
  for (const [name, text] of Object.entries(themes)) {
    describe(name, () => {
      const base = token(text, 'base');
      it('uses only pure black or pure white as the foundation', () => {
        expect(['#000000', '#ffffff']).toContain(base);
        expect(['#000000', '#ffffff']).toContain(token(text, 'ink'));
        expect(token(text, 'ink')).not.toBe(base);
      });
      it('primary text meets 7:1', () => {
        expect(contrast(token(text, 'text-1'), base)).toBeGreaterThanOrEqual(7);
      });
      it('secondary text meets 4.5:1', () => {
        expect(contrast(token(text, 'text-2'), base)).toBeGreaterThanOrEqual(4.5);
      });
      it('tertiary and placeholder text meets 3:1', () => {
        expect(contrast(token(text, 'text-3'), base)).toBeGreaterThanOrEqual(3);
      });
      it('component borders are visible against the base', () => {
        expect(contrast(token(text, 'border-2'), base)).toBeGreaterThanOrEqual(1.2);
      });
    });
  }

  it('the light theme following the system matches the explicit light theme', () => {
    for (const name of [
      'base',
      'ink',
      'text-1',
      'text-2',
      'text-3',
      'glass-1',
      'glass-2',
      'glass-3',
      'border-1',
      'border-2',
    ]) {
      expect(token(themes.lightFollowingSystem, name)).toBe(token(themes.light, name));
    }
  });
});
