import { describe, expect, it } from 'vitest';

import {
  arrowHead,
  distanceToSegment,
  hitAnnotation,
  rectFromCorners,
  textRectFor,
  thinStroke,
  translateKind,
} from '../../src/features/annotate/geometry';
import type { Annotation } from '../../src/services/ipc/types';

const base = { id: 1, page: 1, color: 'black', width: 2, opacity: 1 } as const;

describe('annotation geometry', () => {
  it('measures distance to a segment', () => {
    expect(distanceToSegment([5, 5], [0, 0], [10, 0])).toBe(5);
    expect(distanceToSegment([-3, 4], [0, 0], [10, 0])).toBe(5);
  });

  it('normalises drag rectangles', () => {
    const rect = rectFromCorners([0.6, 0.2], [0.2, 0.5]);
    expect(rect[0]).toBe(0.2);
    expect(rect[1]).toBe(0.2);
    expect(rect[2]).toBeCloseTo(0.4);
    expect(rect[3]).toBeCloseTo(0.3);
  });

  it('thins strokes but keeps endpoints', () => {
    const points = Array.from({ length: 100 }, (_, i) => [i / 1000, 0] as [number, number]);
    const thin = thinStroke(points, 0.01);
    expect(thin.length).toBeLessThan(20);
    expect(thin[0]).toEqual(points[0]);
    expect(thin[thin.length - 1]).toEqual(points[99]);
  });

  it('hit-tests each kind of annotation', () => {
    const line: Annotation = { ...base, kind: { type: 'line', from: [0, 0.5], to: [1, 0.5] } };
    const rect: Annotation = { ...base, kind: { type: 'rectangle', rect: [0.2, 0.2, 0.2, 0.2] } };
    const ellipse: Annotation = { ...base, kind: { type: 'ellipse', rect: [0, 0, 0.5, 0.5] } };
    expect(hitAnnotation(line, [0.5, 0.505], 100, 100, 2)).toBe(true);
    expect(hitAnnotation(line, [0.5, 0.7], 100, 100, 2)).toBe(false);
    expect(hitAnnotation(rect, [0.3, 0.3], 100, 100, 2)).toBe(true);
    expect(hitAnnotation(rect, [0.8, 0.8], 100, 100, 2)).toBe(false);
    expect(hitAnnotation(ellipse, [0.02, 0.02], 100, 100, 0)).toBe(false);
    expect(hitAnnotation(ellipse, [0.25, 0.25], 100, 100, 0)).toBe(true);
  });

  it('translates every kind', () => {
    const moved = translateKind(
      {
        type: 'ink',
        strokes: [
          [
            [0.1, 0.1],
            [0.2, 0.2],
          ],
        ],
      },
      0.1,
      0.05,
    );
    expect(moved.type).toBe('ink');
    if (moved.type === 'ink') {
      expect(moved.strokes[0]![0]![0]).toBeCloseTo(0.2);
      expect(moved.strokes[0]![1]![1]).toBeCloseTo(0.25);
    }
  });

  it('builds arrow heads like the PDF writer', () => {
    const [a, b] = arrowHead([0, 0], [100, 0], 2);
    expect(a[0]).toBeCloseTo(100 - 10 * Math.cos((28 * Math.PI) / 180));
    expect(Math.abs(a[1])).toBeCloseTo(Math.abs(b[1]));
    expect(a[1]).toBeCloseTo(-b[1]);
  });

  it('sizes text boxes inside the page', () => {
    const [x, y, w, h] = textRectFor([0.9, 0.95], 'hello\nworld', 16, 600, 800);
    expect(x + w).toBeLessThanOrEqual(1.0001);
    expect(y + h).toBeLessThanOrEqual(1.0001);
  });
});
