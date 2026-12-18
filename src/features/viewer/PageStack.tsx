import {
  type ReactNode,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';

import type { PageView, SessionId } from '../../services/ipc/types';
import { CSS_PIXELS_PER_POINT } from '../../utils/units';
import { PageImage } from '../pages/PageImage';
import { computeLayout, pageAt, resolveScale, visibleRange, type ZoomMode } from './layout';
import './viewer.css';

export interface StackMetrics {
  scale: number;
  current: number;
}

interface PageStackProps {
  session: SessionId;
  pages: PageView[];
  zoom: ZoomMode;
  scrollTo?: { index: number; nonce: number };
  onMetrics: (metrics: StackMetrics) => void;
  onZoomStep?: (direction: 1 | -1) => void;
  overlay?: (page: PageView, width: number, height: number) => ReactNode;
  tool?: string;
}

const PAD = 24;
const GAP = 16;
const MAX_RENDER_WIDTH = 5000;

export function PageStack({
  session,
  pages,
  zoom,
  scrollTo,
  onMetrics,
  onZoomStep,
  overlay,
  tool,
}: PageStackProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState({ width: 800, height: 600 });
  const [top, setTop] = useState(0);
  const [current, setCurrent] = useState(0);
  const ratio = useRef(0);
  const previousScale = useRef<number | null>(null);

  useEffect(() => {
    const node = scroller.current;
    if (!node) return;
    const measure = () => setSize({ width: node.clientWidth, height: node.clientHeight });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  const boxes = useMemo(
    () => pages.map((page) => ({ width: page.width_pt, height: page.height_pt })),
    [pages],
  );
  const scale = resolveScale(zoom, size, boxes, current, PAD, CSS_PIXELS_PER_POINT);
  const layout = useMemo(() => computeLayout(boxes, { scale, gap: GAP, pad: PAD }), [boxes, scale]);

  const onScroll = useCallback(() => {
    const node = scroller.current;
    if (!node) return;
    setTop(node.scrollTop);
    const index = pageAt(layout, node.scrollTop + node.clientHeight / 3);
    setCurrent(index);
    const height = layout.heights[index] ?? 1;
    ratio.current = (node.scrollTop - (layout.offsets[index] ?? 0)) / height;
  }, [layout]);

  useLayoutEffect(() => {
    const node = scroller.current;
    if (!node) return;
    if (previousScale.current !== null && previousScale.current !== scale) {
      const index = Math.min(current, layout.offsets.length - 1);
      const base = layout.offsets[index] ?? 0;
      node.scrollTop = base + ratio.current * (layout.heights[index] ?? 0);
      setTop(node.scrollTop);
    }
    previousScale.current = scale;
  }, [scale, layout, current]);

  useEffect(() => {
    onMetrics({ scale, current });
  }, [scale, current, onMetrics]);

  useEffect(() => {
    const node = scroller.current;
    if (!node || !scrollTo) return;
    const offset = layout.offsets[scrollTo.index];
    if (offset !== undefined) {
      node.scrollTop = Math.max(0, offset - PAD / 2);
      setTop(node.scrollTop);
      setCurrent(scrollTo.index);
    }
  }, [scrollTo?.nonce]);

  useEffect(() => {
    const node = scroller.current;
    if (!node || !onZoomStep) return;
    const wheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      onZoomStep(event.deltaY < 0 ? 1 : -1);
    };
    node.addEventListener('wheel', wheel, { passive: false });
    return () => node.removeEventListener('wheel', wheel);
  }, [onZoomStep]);

  const [first, last] = visibleRange(layout, top, size.height, size.height);
  const innerWidth = Math.max(size.width, layout.contentWidth + PAD * 2);
  const dpr = typeof window === 'undefined' ? 1 : window.devicePixelRatio || 1;
  const slots = [];
  for (let index = first; index <= last; index += 1) {
    const page = pages[index];
    if (!page) continue;
    const width = layout.widths[index]!;
    const height = layout.heights[index]!;
    slots.push(
      <div
        key={page.id}
        className="page-slot"
        data-page-index={index}
        style={{
          width,
          height,
          top: layout.offsets[index],
          left: (innerWidth - width) / 2,
        }}
      >
        <PageImage
          className="page-img"
          session={session}
          page={page}
          widthPx={Math.min(MAX_RENDER_WIDTH, Math.round(width * dpr))}
        />
        {overlay ? overlay(page, width, height) : null}
      </div>,
    );
  }

  return (
    <div
      ref={scroller}
      className="page-stack"
      data-tool={tool}
      onScroll={onScroll}
      tabIndex={0}
      aria-label="Document pages"
    >
      <div className="page-stack-inner" style={{ height: layout.total, width: innerWidth }}>
        {slots}
      </div>
    </div>
  );
}
