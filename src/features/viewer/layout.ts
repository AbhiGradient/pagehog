export interface PageBox {
  width: number;
  height: number;
}

export interface Layout {
  offsets: number[];
  widths: number[];
  heights: number[];
  total: number;
  contentWidth: number;
}

export interface LayoutOptions {
  scale: number;
  gap: number;
  pad: number;
  extra?: number;
}

export function computeLayout(pages: PageBox[], options: LayoutOptions): Layout {
  const { scale, gap, pad, extra = 0 } = options;
  const offsets: number[] = [];
  const widths: number[] = [];
  const heights: number[] = [];
  let y = pad;
  let contentWidth = 0;
  for (const page of pages) {
    const width = Math.max(1, page.width * scale);
    const height = Math.max(1, page.height * scale);
    offsets.push(y);
    widths.push(width);
    heights.push(height);
    y += height + extra + gap;
    contentWidth = Math.max(contentWidth, width);
  }
  return { offsets, widths, heights, total: y - gap + pad, contentWidth };
}

export function pageAt(layout: Layout, y: number): number {
  const { offsets } = layout;
  if (offsets.length === 0) return 0;
  let low = 0;
  let high = offsets.length - 1;
  while (low < high) {
    const mid = (low + high + 1) >> 1;
    if (offsets[mid]! <= y) low = mid;
    else high = mid - 1;
  }
  return low;
}

export function visibleRange(
  layout: Layout,
  top: number,
  viewport: number,
  overscan: number,
): [number, number] {
  if (layout.offsets.length === 0) return [0, -1];
  const first = pageAt(layout, Math.max(0, top - overscan));
  const last = pageAt(layout, top + viewport + overscan);
  return [first, Math.max(first, last)];
}

export type ZoomMode =
  { kind: 'fit-width' } | { kind: 'fit-page' } | { kind: 'custom'; zoom: number };

export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 6;

export function resolveScale(
  mode: ZoomMode,
  container: { width: number; height: number },
  pages: PageBox[],
  current: number,
  pad: number,
  cssPerPoint: number,
): number {
  const widest = Math.max(1, ...pages.map((page) => page.width));
  const availableWidth = Math.max(40, container.width - pad * 2);
  if (mode.kind === 'custom')
    return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, mode.zoom)) * cssPerPoint;
  if (mode.kind === 'fit-width') return availableWidth / widest;
  const page = pages[Math.min(current, pages.length - 1)] ?? { width: 612, height: 792 };
  const availableHeight = Math.max(40, container.height - pad * 2);
  return Math.min(availableWidth / page.width, availableHeight / page.height);
}

const ZOOM_STEPS = [0.25, 0.33, 0.5, 0.67, 0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 3, 4, 6];

export function nextZoom(current: number, direction: 1 | -1): number {
  if (direction > 0) return ZOOM_STEPS.find((step) => step > current + 0.005) ?? MAX_ZOOM;
  return [...ZOOM_STEPS].reverse().find((step) => step < current - 0.005) ?? MIN_ZOOM;
}
