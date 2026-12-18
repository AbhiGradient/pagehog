import { useEffect, useMemo, useRef, useState } from 'react';

import type { PageView, SessionId } from '../../services/ipc/types';
import { cx } from '../../ui';
import { PageImage } from '../pages/PageImage';
import { computeLayout, visibleRange } from './layout';

interface ThumbnailsProps {
  session: SessionId;
  pages: PageView[];
  current: number;
  onSelect: (index: number) => void;
}

const WIDTH = 120;
const LABEL = 22;

export function Thumbnails({ session, pages, current, onSelect }: ThumbnailsProps) {
  const scroller = useRef<HTMLDivElement>(null);
  const [top, setTop] = useState(0);
  const [height, setHeight] = useState(600);

  const layout = useMemo(() => {
    const widest = Math.max(1, ...pages.map((page) => page.width_pt));
    const scale = WIDTH / widest;
    return computeLayout(
      pages.map((page) => ({ width: page.width_pt, height: page.height_pt })),
      { scale, gap: 8, pad: 8, extra: LABEL },
    );
  }, [pages]);

  useEffect(() => {
    const node = scroller.current;
    if (!node) return;
    const measure = () => setHeight(node.clientHeight);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const node = scroller.current;
    const offset = layout.offsets[current];
    if (!node || offset === undefined) return;
    const bottom = offset + (layout.heights[current] ?? 0) + LABEL;
    if (offset < node.scrollTop) node.scrollTop = offset - 8;
    else if (bottom > node.scrollTop + node.clientHeight)
      node.scrollTop = bottom - node.clientHeight + 8;
  }, [current, layout]);

  const [first, last] = visibleRange(layout, top, height, height / 2);
  const items = [];
  for (let index = first; index <= last; index += 1) {
    const page = pages[index];
    if (!page) continue;
    items.push(
      <button
        key={page.id}
        type="button"
        className={cx('thumb', index === current && 'thumb-active')}
        style={{
          top: layout.offsets[index],
          width: layout.widths[index],
          height: layout.heights[index]! + LABEL,
        }}
        aria-label={`Go to page ${index + 1}`}
        aria-current={index === current || undefined}
        onClick={() => onSelect(index)}
      >
        <PageImage
          className="thumb-img"
          session={session}
          page={page}
          widthPx={Math.round(WIDTH * 2)}
          delayMs={120}
        />
        <span className="thumb-label">{index + 1}</span>
      </button>,
    );
  }

  return (
    <div
      ref={scroller}
      className="thumbs"
      onScroll={(event) => setTop(event.currentTarget.scrollTop)}
      aria-label="Page thumbnails"
    >
      <div className="thumbs-inner" style={{ height: layout.total, width: WIDTH + 16 }}>
        {items}
      </div>
    </div>
  );
}
