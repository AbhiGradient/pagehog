import { useEffect, useRef, useState } from 'react';

import type { Annotation, AnnotationColor, PageView, Point } from '../../services/ipc/types';
import { AnnotationShape } from './AnnotationShape';
import {
  annotationBounds,
  clampUnit,
  hitAnnotation,
  rectFromCorners,
  textRectFor,
  thinStroke,
  translateKind,
} from './geometry';
import type { ToolId } from './tools';

export interface DrawStyle {
  color: AnnotationColor;
  width: number;
  opacity: number;
  fontSize: number;
}

interface AnnotationLayerProps {
  page: PageView;
  widthPx: number;
  heightPx: number;
  annotations: Annotation[];
  tool: ToolId;
  style: DrawStyle;
  selectedId: number | null;
  onSelect: (id: number | null) => void;
  onCreate: (annotation: Annotation) => void;
  onReplace: (annotation: Annotation) => void;
  onErase: (ids: number[]) => void;
}

type Gesture =
  | { kind: 'draw'; start: Point; points: Point[] }
  | { kind: 'move'; id: number; start: Point; dx: number; dy: number }
  | { kind: 'erase'; ids: Set<number> };

const MIN_SIZE = 0.004;

export function AnnotationLayer({
  page,
  widthPx,
  heightPx,
  annotations,
  tool,
  style,
  selectedId,
  onSelect,
  onCreate,
  onReplace,
  onErase,
}: AnnotationLayerProps) {
  const svg = useRef<SVGSVGElement>(null);
  const [gesture, setGesture] = useState<Gesture | null>(null);
  const [textDraft, setTextDraft] = useState<{ at: Point; value: string } | null>(null);
  const w = page.width_pt;
  const h = page.height_pt;
  const pxPerPoint = widthPx / w;

  useEffect(() => {
    setGesture(null);
    if (tool !== 'text') setTextDraft(null);
  }, [tool]);

  const pointOf = (event: React.PointerEvent): Point => {
    const box = svg.current!.getBoundingClientRect();
    return [
      clampUnit((event.clientX - box.left) / box.width),
      clampUnit((event.clientY - box.top) / box.height),
    ];
  };

  const topAt = (point: Point, ignore?: Set<number>): Annotation | undefined => {
    const tolerance = 4 / pxPerPoint;
    for (let index = annotations.length - 1; index >= 0; index -= 1) {
      const candidate = annotations[index]!;
      if (ignore?.has(candidate.id)) continue;
      if (hitAnnotation(candidate, point, w, h, tolerance)) return candidate;
    }
    return undefined;
  };

  const base = (kind: Annotation['kind']): Annotation => ({
    id: 0,
    page: page.id,
    kind,
    color: style.color,
    width: style.width,
    opacity: style.opacity,
  });

  const draftKind = (g: Extract<Gesture, { kind: 'draw' }>): Annotation | null => {
    const end = g.points[g.points.length - 1]!;
    switch (tool) {
      case 'pen':
        return base({ type: 'ink', strokes: [g.points] });
      case 'highlight':
        return { ...base({ type: 'highlight', rect: rectFromCorners(g.start, end) }), width: 0 };
      case 'rectangle':
        return base({ type: 'rectangle', rect: rectFromCorners(g.start, end) });
      case 'ellipse':
        return base({ type: 'ellipse', rect: rectFromCorners(g.start, end) });
      case 'line':
        return base({ type: 'line', from: g.start, to: end });
      case 'arrow':
        return base({ type: 'arrow', from: g.start, to: end });
      default:
        return null;
    }
  };

  const commitText = () => {
    if (!textDraft) return;
    const value = textDraft.value.replace(/\s+$/, '');
    if (value.trim()) {
      onCreate({
        ...base({
          type: 'text',
          rect: textRectFor(textDraft.at, value, style.fontSize, w, h),
          text: value,
          font_size: style.fontSize,
        }),
        width: 0,
      });
    }
    setTextDraft(null);
  };

  const onPointerDown = (event: React.PointerEvent) => {
    if (event.button !== 0) return;
    const point = pointOf(event);
    if (tool === 'text') {
      if ((event.target as Element).closest('.text-editor')) return;
      commitText();
      setTextDraft({ at: point, value: '' });
      event.preventDefault();
      return;
    }
    svg.current?.setPointerCapture(event.pointerId);
    if (tool === 'select') {
      const hit = topAt(point);
      onSelect(hit?.id ?? null);
      if (hit) setGesture({ kind: 'move', id: hit.id, start: point, dx: 0, dy: 0 });
      return;
    }
    if (tool === 'eraser') {
      const hit = topAt(point);
      setGesture({ kind: 'erase', ids: new Set(hit ? [hit.id] : []) });
      return;
    }
    setGesture({ kind: 'draw', start: point, points: [point] });
  };

  const onPointerMove = (event: React.PointerEvent) => {
    if (!gesture) return;
    const point = pointOf(event);
    if (gesture.kind === 'draw') {
      const points = tool === 'pen' ? [...gesture.points, point] : [gesture.points[0]!, point];
      setGesture({ ...gesture, points });
    } else if (gesture.kind === 'move') {
      setGesture({ ...gesture, dx: point[0] - gesture.start[0], dy: point[1] - gesture.start[1] });
    } else {
      const hit = topAt(point, gesture.ids);
      if (hit) setGesture({ kind: 'erase', ids: new Set([...gesture.ids, hit.id]) });
    }
  };

  const finish = (event: React.PointerEvent) => {
    if (!gesture) return;
    if (svg.current?.hasPointerCapture(event.pointerId)) {
      svg.current.releasePointerCapture(event.pointerId);
    }
    const current = gesture;
    setGesture(null);
    if (event.type === 'pointercancel') return;
    if (current.kind === 'erase') {
      if (current.ids.size > 0) onErase([...current.ids]);
    } else if (current.kind === 'move') {
      const target = annotations.find((item) => item.id === current.id);
      if (target && Math.hypot(current.dx * w, current.dy * h) > 1) {
        const box = annotationBounds(target, w, h);
        const dx = Math.min(Math.max(current.dx, -box[0]), 1 - box[0] - box[2]);
        const dy = Math.min(Math.max(current.dy, -box[1]), 1 - box[1] - box[3]);
        onReplace({ ...target, kind: translateKind(target.kind, dx, dy) });
      }
    } else {
      const draft = draftKind(current);
      if (!draft) return;
      const { kind } = draft;
      const tiny =
        kind.type === 'highlight' || kind.type === 'rectangle' || kind.type === 'ellipse'
          ? kind.rect[2] < MIN_SIZE || kind.rect[3] < MIN_SIZE
          : kind.type === 'line' || kind.type === 'arrow'
            ? Math.hypot((kind.to[0] - kind.from[0]) * w, (kind.to[1] - kind.from[1]) * h) < 2
            : false;
      if (tiny) return;
      if (kind.type === 'ink') {
        const thinned = thinStroke(kind.strokes[0]!, 0.5 / Math.max(w, h));
        onCreate({ ...draft, kind: { type: 'ink', strokes: [thinned] } });
      } else {
        onCreate(draft);
      }
    }
  };

  const erasing = gesture?.kind === 'erase' ? gesture.ids : null;
  const moving = gesture?.kind === 'move' ? gesture : null;
  const draft = gesture?.kind === 'draw' ? draftKind(gesture) : null;
  const selected = annotations.find((item) => item.id === selectedId);
  const selectedShown =
    selected && moving?.id === selected.id
      ? { ...selected, kind: translateKind(selected.kind, moving.dx, moving.dy) }
      : selected;
  const bounds = selectedShown ? annotationBounds(selectedShown, w, h) : null;

  return (
    <div className="annot-layer" data-tool={tool}>
      <svg
        ref={svg}
        width={widthPx}
        height={heightPx}
        viewBox={`0 0 ${w} ${h}`}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={finish}
        onPointerCancel={finish}
        role="img"
        aria-label={`Annotations on page ${page.page + 1}`}
      >
        {annotations.map((item) => {
          if (erasing?.has(item.id)) return null;
          const shown =
            moving?.id === item.id
              ? { ...item, kind: translateKind(item.kind, moving.dx, moving.dy) }
              : item;
          return <AnnotationShape key={item.id} annotation={shown} w={w} h={h} />;
        })}
        {draft ? <AnnotationShape annotation={draft} w={w} h={h} /> : null}
        {bounds ? (
          <>
            <rect
              x={bounds[0] * w}
              y={bounds[1] * h}
              width={bounds[2] * w}
              height={bounds[3] * h}
              className="sel-halo"
              vectorEffect="non-scaling-stroke"
            />
            <rect
              x={bounds[0] * w}
              y={bounds[1] * h}
              width={bounds[2] * w}
              height={bounds[3] * h}
              className="sel-dash"
              vectorEffect="non-scaling-stroke"
            />
          </>
        ) : null}
      </svg>
      {textDraft ? (
        <textarea
          className="text-editor"
          autoFocus
          aria-label="Annotation text"
          value={textDraft.value}
          style={{
            left: `${textDraft.at[0] * 100}%`,
            top: `${textDraft.at[1] * 100}%`,
            fontSize: style.fontSize * pxPerPoint,
            color: style.color === 'black' ? '#000' : '#fff',
            maxWidth: `${(1 - textDraft.at[0]) * 100}%`,
          }}
          onChange={(event) => setTextDraft({ ...textDraft, value: event.target.value })}
          onBlur={commitText}
          onKeyDown={(event) => {
            event.stopPropagation();
            if (event.key === 'Escape') setTextDraft(null);
            if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) commitText();
          }}
          rows={2}
        />
      ) : null}
    </div>
  );
}
