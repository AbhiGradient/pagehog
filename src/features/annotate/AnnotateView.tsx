import { useCallback, useMemo, useState } from 'react';

import { useJob } from '../../hooks/useJob';
import { ipc } from '../../services/ipc/client';
import { pickSavePath } from '../../services/files';
import type { Annotation, AnnotationColor, PageView } from '../../services/ipc/types';
import { useDocumentStore } from '../../state/document/documentStore';
import { useWorkspaceStore } from '../../state/workspace/workspaceStore';
import { baseName } from '../../utils/path';
import { Button, IconButton } from '../../ui';
import { JobStatus } from '../pages/JobStatus';
import { NoDocument } from '../pages/NoDocument';
import { useActiveDocument } from '../pages/useActiveDocument';
import type { ZoomMode } from '../viewer/layout';
import { PageStack, type StackMetrics } from '../viewer/PageStack';
import { stepZoomMode, ZoomControls } from '../viewer/ZoomControls';
import { AnnotationLayer, type DrawStyle } from './AnnotationLayer';
import { DEFAULT_STYLES, TOOLS, type ToolId, type ToolStyle } from './tools';
import '../viewer/viewer.css';
import './annotate.css';

export function AnnotateView() {
  const { session, doc } = useActiveDocument();
  const edit = useDocumentStore((state) => state.edit);
  const undo = useDocumentStore((state) => state.undo);
  const redo = useDocumentStore((state) => state.redo);
  const error = useDocumentStore((state) => state.error);
  const clearError = useDocumentStore((state) => state.clearError);
  const refresh = useWorkspaceStore((state) => state.refresh);
  const job = useJob();
  const [tool, setTool] = useState<ToolId>('pen');
  const [styles, setStyles] = useState<Record<ToolId, ToolStyle>>(DEFAULT_STYLES);
  const [color, setColor] = useState<AnnotationColor>('black');
  const [fontSize, setFontSize] = useState(16);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [zoom, setZoom] = useState<ZoomMode>({ kind: 'fit-width' });
  const [metrics, setMetrics] = useState<StackMetrics>({ scale: 1, current: 0 });
  const [jump, setJump] = useState<{ index: number; nonce: number }>();

  const sessionId = session?.id;
  const annotations = doc?.annotations;
  const byPage = useMemo(() => {
    const map = new Map<number, Annotation[]>();
    for (const item of annotations ?? []) {
      const list = map.get(item.page);
      if (list) list.push(item);
      else map.set(item.page, [item]);
    }
    return map;
  }, [annotations]);

  const selected = annotations?.find((item) => item.id === selectedId);
  const active = tool === 'select' && selected ? selected : undefined;
  const effective: ToolStyle = active
    ? { width: active.width, opacity: active.opacity }
    : styles[tool];
  const effectiveColor = active ? active.color : color;
  const effectiveFont = active?.kind.type === 'text' ? active.kind.font_size : fontSize;

  const replaceSelected = (patch: Partial<Annotation>, fontPatch?: number) => {
    if (!active || !sessionId) return;
    const next: Annotation = { ...active, ...patch };
    if (fontPatch !== undefined && next.kind.type === 'text') {
      next.kind = { ...next.kind, font_size: fontPatch };
    }
    void edit(sessionId, { type: 'replace_annotation', annotation: next });
  };

  const setStyle = (patch: Partial<ToolStyle>) => {
    if (active) replaceSelected(patch);
    else setStyles((previous) => ({ ...previous, [tool]: { ...previous[tool], ...patch } }));
  };

  const drawStyle: DrawStyle = {
    color,
    width: styles[tool].width,
    opacity: styles[tool].opacity,
    fontSize,
  };

  const onCreate = useCallback(
    (annotation: Annotation) => {
      if (sessionId) void edit(sessionId, { type: 'add_annotation', annotation });
    },
    [edit, sessionId],
  );
  const onReplace = useCallback(
    (annotation: Annotation) => {
      if (sessionId) void edit(sessionId, { type: 'replace_annotation', annotation });
    },
    [edit, sessionId],
  );
  const onErase = useCallback(
    (ids: number[]) => {
      if (sessionId) void edit(sessionId, { type: 'remove_annotations', ids });
    },
    [edit, sessionId],
  );

  const overlay = useCallback(
    (page: PageView, width: number, height: number) => (
      <AnnotationLayer
        page={page}
        widthPx={width}
        heightPx={height}
        annotations={byPage.get(page.id) ?? []}
        tool={tool}
        style={drawStyle}
        selectedId={selectedId}
        onSelect={setSelectedId}
        onCreate={onCreate}
        onReplace={onReplace}
        onErase={onErase}
      />
    ),
    [byPage, tool, color, styles, fontSize, selectedId, onCreate, onReplace, onErase],
  );

  const zoomStep = useCallback(
    (direction: 1 | -1) => setZoom(stepZoomMode(metrics.scale, direction)),
    [metrics.scale],
  );
  const goTo = (index: number) =>
    setJump((previous) => ({ index, nonce: (previous?.nonce ?? 0) + 1 }));

  if (!session || !doc) {
    return (
      <section className="view view-fill">
        <NoDocument purpose="Annotations are drawn on top of the pages of the active document." />
      </section>
    );
  }

  const history = session.history;
  const total = doc.pages.length;
  const deleteSelected = () => {
    if (selectedId !== null) {
      onErase([selectedId]);
      setSelectedId(null);
    }
  };

  const saveAs = async () => {
    const base = baseName(session.path).replace(/\.pdf$/i, '');
    const destination = await pickSavePath(`${base}-annotated.pdf`);
    if (!destination) return;
    await job.run(() => ipc.saveSession(session.id, destination));
    await refresh();
  };

  const showWidth =
    !['highlight', 'text', 'eraser'].includes(tool) ||
    (active && active.kind.type !== 'highlight' && active.kind.type !== 'text');
  const showFont = tool === 'text' || active?.kind.type === 'text';

  return (
    <section
      className="view view-fill annotate"
      aria-label="Annotate"
      onKeyDown={(event) => {
        const target = event.target as HTMLElement;
        if (target.tagName === 'TEXTAREA' || target.tagName === 'INPUT') return;
        const mod = event.ctrlKey || event.metaKey;
        const key = event.key.toLowerCase();
        if (mod && key === 'z' && !event.shiftKey) {
          event.preventDefault();
          void undo(session.id);
        } else if (mod && (key === 'y' || (key === 'z' && event.shiftKey))) {
          event.preventDefault();
          void redo(session.id);
        } else if (event.key === 'Delete' || event.key === 'Backspace') {
          event.preventDefault();
          deleteSelected();
        } else if (event.key === 'Escape') {
          setSelectedId(null);
        }
      }}
    >
      <div className="toolbar glass">
        <div className="toolbar-group" role="group" aria-label="Tools">
          {TOOLS.map((item) => (
            <IconButton
              key={item.id}
              icon={item.icon}
              label={item.label}
              aria-pressed={tool === item.id}
              onClick={() => {
                setTool(item.id);
                if (item.id !== 'select') setSelectedId(null);
              }}
            />
          ))}
        </div>
        <div className="toolbar-group" role="group" aria-label="Colour">
          {(['black', 'white'] as const).map((value) => (
            <button
              key={value}
              type="button"
              className="swatch"
              data-ink={value}
              aria-label={value === 'black' ? 'Black' : 'White'}
              aria-pressed={effectiveColor === value}
              onClick={() => (active ? replaceSelected({ color: value }) : setColor(value))}
            />
          ))}
        </div>
        {showWidth ? (
          <label className="size-control">
            <span>Width</span>
            <input
              type="range"
              min={0.5}
              max={24}
              step={0.5}
              value={effective.width || 2}
              aria-label="Stroke width"
              onChange={(event) => setStyle({ width: Number(event.target.value) })}
            />
          </label>
        ) : null}
        {showFont ? (
          <label className="size-control">
            <span>Size</span>
            <input
              type="range"
              min={8}
              max={72}
              value={effectiveFont}
              aria-label="Font size"
              onChange={(event) => {
                const next = Number(event.target.value);
                if (active) replaceSelected({}, next);
                else setFontSize(next);
              }}
            />
          </label>
        ) : null}
        <label className="size-control">
          <span>Opacity</span>
          <input
            type="range"
            min={5}
            max={100}
            value={Math.round(effective.opacity * 100)}
            aria-label="Opacity"
            onChange={(event) => setStyle({ opacity: Number(event.target.value) / 100 })}
          />
        </label>
        <div className="toolbar-group" role="group" aria-label="History">
          <IconButton
            icon="undo"
            label={history.undo_label ? `Undo ${history.undo_label}` : 'Undo'}
            disabled={!history.can_undo}
            onClick={() => void undo(session.id)}
          />
          <IconButton
            icon="redo"
            label={history.redo_label ? `Redo ${history.redo_label}` : 'Redo'}
            disabled={!history.can_redo}
            onClick={() => void redo(session.id)}
          />
          <IconButton
            icon="trash"
            label="Delete selected annotation"
            disabled={selectedId === null}
            onClick={deleteSelected}
          />
        </div>
        <div className="toolbar-group" role="group" aria-label="Page">
          <IconButton
            icon="arrowUp"
            label="Previous page"
            disabled={metrics.current <= 0}
            onClick={() => goTo(metrics.current - 1)}
          />
          <span className="zoom-value">
            {metrics.current + 1} / {total}
          </span>
          <IconButton
            icon="arrowDown"
            label="Next page"
            disabled={metrics.current >= total - 1}
            onClick={() => goTo(metrics.current + 1)}
          />
        </div>
        <ZoomControls mode={zoom} scale={metrics.scale} onChange={setZoom} />
        <div className="toolbar-spacer" />
        <Button variant="primary" size="sm" icon="save" onClick={() => void saveAs()}>
          Save as
        </Button>
      </div>

      <p className="layer-note">
        Annotations are a separate layer added on top of the pages. The original page content and
        your source file are never modified; saving writes a new PDF.
      </p>

      <JobStatus
        state={job.state}
        onCancel={job.cancel}
        onDismiss={job.reset}
        doneLabel="Saved a new PDF with annotations"
      />
      {error ? (
        <div className="job-status glass" role="alert">
          <span className="job-path">{error.message}</span>
          <Button size="sm" variant="ghost" onClick={clearError}>
            Dismiss
          </Button>
        </div>
      ) : null}

      <PageStack
        session={session.id}
        pages={doc.pages}
        zoom={zoom}
        scrollTo={jump}
        onMetrics={setMetrics}
        onZoomStep={zoomStep}
        overlay={overlay}
        tool={tool}
      />
    </section>
  );
}
