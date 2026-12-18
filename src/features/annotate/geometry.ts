import type { Annotation, AnnotationKind, Point, Rect } from '../../services/ipc/types';

export const ARROW_HEAD_FACTOR = 5;

export function distanceToSegment(p: Point, a: Point, b: Point): number {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const lengthSquared = dx * dx + dy * dy;
  if (lengthSquared === 0) return Math.hypot(p[0] - a[0], p[1] - a[1]);
  const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / lengthSquared));
  return Math.hypot(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dy));
}

export function rectFromCorners(a: Point, b: Point): Rect {
  return [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])];
}

export function clampUnit(value: number): number {
  return Math.min(1, Math.max(0, value));
}

export function thinStroke(points: Point[], minimum: number): Point[] {
  const result: Point[] = [];
  for (const point of points) {
    const last = result[result.length - 1];
    if (!last || Math.hypot(point[0] - last[0], point[1] - last[1]) >= minimum) result.push(point);
  }
  const final = points[points.length - 1];
  if (final && result[result.length - 1] !== final) result.push(final);
  return result;
}

export function arrowHead(from: Point, to: Point, width: number): [Point, Point] {
  const dx = to[0] - from[0];
  const dy = to[1] - from[1];
  const length = Math.max(Math.hypot(dx, dy), 1e-6);
  const ux = dx / length;
  const uy = dy / length;
  const size = Math.min(Math.max(width * ARROW_HEAD_FACTOR, 8), length);
  const angle = (28 * Math.PI) / 180;
  const wing = (sign: number): Point => {
    const sin = Math.sin(sign * angle);
    const cos = Math.cos(sign * angle);
    return [to[0] - (ux * cos - uy * sin) * size, to[1] - (ux * sin + uy * cos) * size];
  };
  return [wing(1), wing(-1)];
}

function scalePoint(point: Point, w: number, h: number): Point {
  return [point[0] * w, point[1] * h];
}

export function hitAnnotation(
  annotation: Annotation,
  point: Point,
  w: number,
  h: number,
  tolerance: number,
): boolean {
  const p = scalePoint(point, w, h);
  const reach = tolerance + annotation.width / 2;
  const { kind } = annotation;
  switch (kind.type) {
    case 'ink':
      return kind.strokes.some((stroke) => {
        if (stroke.length === 1) {
          const only = scalePoint(stroke[0]!, w, h);
          return Math.hypot(p[0] - only[0], p[1] - only[1]) <= reach;
        }
        for (let index = 1; index < stroke.length; index += 1) {
          const a = scalePoint(stroke[index - 1]!, w, h);
          const b = scalePoint(stroke[index]!, w, h);
          if (distanceToSegment(p, a, b) <= reach) return true;
        }
        return false;
      });
    case 'line':
    case 'arrow':
      return distanceToSegment(p, scalePoint(kind.from, w, h), scalePoint(kind.to, w, h)) <= reach;
    case 'rectangle':
    case 'ellipse':
    case 'highlight':
    case 'text': {
      const [x, y, rw, rh] = kind.rect;
      const left = x * w - tolerance;
      const top = y * h - tolerance;
      const right = (x + rw) * w + tolerance;
      const bottom = (y + rh) * h + tolerance;
      if (p[0] < left || p[0] > right || p[1] < top || p[1] > bottom) return false;
      if (kind.type !== 'ellipse') return true;
      const cx = (x + rw / 2) * w;
      const cy = (y + rh / 2) * h;
      const rx = (rw * w) / 2 + tolerance;
      const ry = (rh * h) / 2 + tolerance;
      return ((p[0] - cx) / rx) ** 2 + ((p[1] - cy) / ry) ** 2 <= 1;
    }
  }
}

export function translateKind(kind: AnnotationKind, dx: number, dy: number): AnnotationKind {
  const shift = (point: Point): Point => [point[0] + dx, point[1] + dy];
  const shiftRect = (rect: Rect): Rect => [rect[0] + dx, rect[1] + dy, rect[2], rect[3]];
  switch (kind.type) {
    case 'ink':
      return { ...kind, strokes: kind.strokes.map((stroke) => stroke.map(shift)) };
    case 'line':
    case 'arrow':
      return { ...kind, from: shift(kind.from), to: shift(kind.to) };
    case 'highlight':
    case 'rectangle':
    case 'ellipse':
      return { ...kind, rect: shiftRect(kind.rect) };
    case 'text':
      return { ...kind, rect: shiftRect(kind.rect) };
  }
}

export function annotationBounds(annotation: Annotation, w: number, h: number): Rect {
  const { kind } = annotation;
  const pad = annotation.width / 2;
  const fromPoints = (points: Point[]): Rect => {
    const xs = points.map((point) => point[0]);
    const ys = points.map((point) => point[1]);
    const left = Math.min(...xs) - pad / w;
    const top = Math.min(...ys) - pad / h;
    return [left, top, Math.max(...xs) + pad / w - left, Math.max(...ys) + pad / h - top];
  };
  switch (kind.type) {
    case 'ink':
      return fromPoints(kind.strokes.flat());
    case 'line':
    case 'arrow':
      return fromPoints([kind.from, kind.to]);
    default:
      return kind.rect;
  }
}

export function textRectFor(
  origin: Point,
  text: string,
  fontSize: number,
  w: number,
  h: number,
): Rect {
  const lines = text.split('\n');
  const longest = Math.max(1, ...lines.map((line) => line.length));
  const width = Math.min(1 - origin[0], Math.max(0.04, (longest * fontSize * 0.55 + 6) / w));
  const height = Math.min(1 - origin[1], (lines.length * fontSize * 1.2 + 4) / h);
  return [origin[0], origin[1], Math.max(width, 0.01), Math.max(height, 0.01)];
}
