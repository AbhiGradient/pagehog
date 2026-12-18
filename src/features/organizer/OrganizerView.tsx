import { useCallback, useMemo, useRef, useState } from 'react';

import { useJob } from '../../hooks/useJob';
import { useReorder } from '../../hooks/useReorder';
import { ipc } from '../../services/ipc/client';
import { pickPdfs, pickSavePath } from '../../services/files';
import type { PageView } from '../../services/ipc/types';
import { useDocumentStore } from '../../state/document/documentStore';
import { useWorkspaceStore } from '../../state/workspace/workspaceStore';
import { baseName } from '../../utils/path';
import { Button, cx, Dialog, IconButton } from '../../ui';
import { JobStatus } from '../pages/JobStatus';
import { NoDocument } from '../pages/NoDocument';
import { PageImage } from '../pages/PageImage';
import { isNoOpMove, selectRange, stepTarget, targetIndex } from '../pages/reorder';
import { useActiveDocument } from '../pages/useActiveDocument';
import { useNear } from './useNear';
import './organizer.css';

interface CardProps {
  session: string;
  page: PageView;
  index: number;
  size: number;
  selected: boolean;
  dragging: boolean;
  marker: 'before' | 'after' | null;
  onPointerDown: (event: React.PointerEvent) => void;
  onClick: (event: React.MouseEvent) => void;
}

function Card({
  session,
  page,
  index,
  size,
  selected,
  dragging,
  marker,
  onPointerDown,
  onClick,
}: CardProps) {
  const [ref, near] = useNear<HTMLDivElement>();
  const ratio = page.height_pt / page.width_pt;
  const width = ratio > 1 ? size / ratio : size;
  const height = ratio > 1 ? size : size * ratio;
  return (
    <div
      ref={ref}
      className={cx('org-card', selected && 'org-card-selected', dragging && 'org-card-dragging')}
      data-marker={marker ?? undefined}
      data-page-card
      role="option"
      aria-selected={selected}
      aria-label={`Page ${index + 1}`}
      style={{ width: size + 24 }}
      onPointerDown={onPointerDown}
      onClick={onClick}
    >
      <div className="org-thumb" style={{ height: size }}>
        <div style={{ width, height }} className="org-thumb-page">
          {near ? (
            <PageImage
              className="org-img"
              session={session}
              page={page}
              widthPx={Math.round(width * 2)}
              delayMs={80}
            />
          ) : null}
        </div>
      </div>
      <span className="org-number">{index + 1}</span>
    </div>
  );
}

export function OrganizerView() {
  const { session, doc } = useActiveDocument();
  const edit = useDocumentStore((state) => state.edit);
  const undo = useDocumentStore((state) => state.undo);
  const redo = useDocumentStore((state) => state.redo);
  const storeError = useDocumentStore((state) => state.error);
  const clearError = useDocumentStore((state) => state.clearError);
  const refresh = useWorkspaceStore((state) => state.refresh);
  const job = useJob();
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [anchor, setAnchor] = useState<number | null>(null);
  const [size, setSize] = useState(150);
  const [insertTarget, setInsertTarget] = useState<{ path: string; retry: boolean } | null>(null);
  const [password, setPassword] = useState('');
  const grid = useRef<HTMLDivElement>(null);
  const dragEnded = useRef(0);

  const pages = doc?.pages;
  const order = useMemo(() => (pages ?? []).map((page) => page.id), [pages]);
  const sessionId = session?.id;

  const live = useMemo(() => {
    const ids = new Set(order);
    return [...selected].filter((id) => ids.has(id));
  }, [selected, order]);
  const selectedInOrder = useMemo(() => order.filter((id) => selected.has(id)), [order, selected]);

  const onMove = useCallback(
    (index: number, insertBefore: number) => {
      dragEnded.current = performance.now();
      if (!sessionId) return;
      const dragged = order[index];
      if (dragged === undefined) return;
      const ids = selected.has(dragged) ? order.filter((id) => selected.has(id)) : [dragged];
      if (isNoOpMove(order, ids, insertBefore)) return;
      void edit(sessionId, { type: 'move_pages', ids, to: targetIndex(order, ids, insertBefore) });
      setSelected(new Set(ids));
    },
    [edit, order, selected, sessionId],
  );

  const reorder = useReorder({ itemSelector: '[data-page-card]', axis: 'x', onMove });

  if (!session || !doc || !pages) {
    return (
      <section className="view view-fill">
        <NoDocument purpose="The organizer lets you reorder, rotate, duplicate and delete pages." />
      </section>
    );
  }

  const hasSelection = selectedInOrder.length > 0;
  const run = (command: Parameters<typeof edit>[1]) => edit(session.id, command);

  const rotate = (degrees: number) => {
    if (hasSelection) void run({ type: 'rotate_pages', ids: selectedInOrder, degrees });
  };
  const remove = () => {
    if (hasSelection) {
      void run({ type: 'delete_pages', ids: selectedInOrder }).then(
        (ok) => ok && setSelected(new Set()),
      );
    }
  };
  const duplicate = () => {
    if (hasSelection) void run({ type: 'duplicate_pages', ids: selectedInOrder });
  };
  const step = (delta: -1 | 1) => {
    const to = stepTarget(order, selectedInOrder, delta);
    if (to !== null) void run({ type: 'move_pages', ids: selectedInOrder, to });
  };

  const insertAt = (): number => {
    if (!hasSelection) return pages.length;
    return Math.max(...selectedInOrder.map((id) => order.indexOf(id))) + 1;
  };

  const startInsert = async () => {
    const [path] = await pickPdfs(false);
    if (path) await tryInsert(path, null);
  };

  const tryInsert = async (path: string, secret: string | null) => {
    const ok = await run({
      type: 'insert_pages',
      path,
      password: secret,
      pages: null,
      at: insertAt(),
    });
    const failure = useDocumentStore.getState().error;
    if (ok) {
      setInsertTarget(null);
      setPassword('');
      return;
    }
    if (
      failure &&
      (failure.code === 'password_required' || failure.code === 'incorrect_password')
    ) {
      clearError();
      setInsertTarget({ path, retry: failure.code === 'incorrect_password' });
      setPassword('');
    }
  };

  const extract = async () => {
    if (!hasSelection) return;
    const base = baseName(session.path).replace(/\.pdf$/i, '');
    const destination = await pickSavePath(`${base}-extract.pdf`);
    if (!destination) return;
    await job.run(() => ipc.saveSession(session.id, destination, selectedInOrder));
  };

  const saveAs = async () => {
    const base = baseName(session.path).replace(/\.pdf$/i, '');
    const destination = await pickSavePath(`${base}-organized.pdf`);
    if (!destination) return;
    await job.run(() => ipc.saveSession(session.id, destination));
    await refresh();
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    const mod = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    if (mod && key === 'a') {
      event.preventDefault();
      setSelected(new Set(order));
    } else if (mod && key === 'z' && !event.shiftKey) {
      event.preventDefault();
      void undo(session.id);
    } else if (mod && (key === 'y' || (key === 'z' && event.shiftKey))) {
      event.preventDefault();
      void redo(session.id);
    } else if (event.key === 'Delete' || event.key === 'Backspace') {
      event.preventDefault();
      remove();
    } else if (event.altKey && (event.key === 'ArrowLeft' || event.key === 'ArrowUp')) {
      event.preventDefault();
      step(-1);
    } else if (event.altKey && (event.key === 'ArrowRight' || event.key === 'ArrowDown')) {
      event.preventDefault();
      step(1);
    } else if (event.key === 'Escape') {
      setSelected(new Set());
    }
  };

  const history = session.history;
  const insertBefore = reorder.state.insertBefore;
  const draggedIds =
    reorder.state.dragging === null
      ? new Set<number>()
      : selected.has(order[reorder.state.dragging] ?? -1)
        ? selected
        : new Set([order[reorder.state.dragging] ?? -1]);

  return (
    <section className="view view-fill organizer" aria-label="Page organizer">
      <div className="toolbar glass">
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
        </div>
        <div className="toolbar-group" role="group" aria-label="Selected pages">
          <IconButton
            icon="rotateLeft"
            label="Rotate left"
            disabled={!hasSelection}
            onClick={() => rotate(-90)}
          />
          <IconButton
            icon="rotateRight"
            label="Rotate right"
            disabled={!hasSelection}
            onClick={() => rotate(90)}
          />
          <IconButton icon="copy" label="Duplicate" disabled={!hasSelection} onClick={duplicate} />
          <IconButton icon="trash" label="Delete" disabled={!hasSelection} onClick={remove} />
          <IconButton
            icon="arrowUp"
            label="Move earlier"
            disabled={!hasSelection}
            onClick={() => step(-1)}
          />
          <IconButton
            icon="arrowDown"
            label="Move later"
            disabled={!hasSelection}
            onClick={() => step(1)}
          />
        </div>
        <div className="toolbar-group">
          <Button size="sm" icon="plus" onClick={() => void startInsert()}>
            Insert PDF
          </Button>
          <Button size="sm" icon="extract" disabled={!hasSelection} onClick={() => void extract()}>
            Extract
          </Button>
          <Button size="sm" variant="ghost" onClick={() => setSelected(new Set(order))}>
            Select all
          </Button>
        </div>
        <label className="size-control">
          <span>Size</span>
          <input
            type="range"
            min={90}
            max={280}
            value={size}
            aria-label="Thumbnail size"
            onChange={(event) => setSize(Number(event.target.value))}
          />
        </label>
        <div className="toolbar-spacer" />
        <span className="toolbar-note">
          {live.length > 0 ? `${live.length} of ${pages.length} selected` : `${pages.length} pages`}
        </span>
        <Button variant="primary" size="sm" icon="save" onClick={() => void saveAs()}>
          Save as
        </Button>
      </div>

      <JobStatus
        state={job.state}
        onCancel={job.cancel}
        onDismiss={job.reset}
        doneLabel="Saved a new PDF. The original was not changed."
      />
      {storeError && !insertTarget ? (
        <div className="job-status glass" role="alert">
          <span className="job-path">{storeError.message}</span>
          <Button size="sm" variant="ghost" onClick={clearError}>
            Dismiss
          </Button>
        </div>
      ) : null}

      <div
        ref={grid}
        className="org-grid"
        role="listbox"
        aria-multiselectable="true"
        aria-label="Pages"
        tabIndex={0}
        onKeyDown={onKeyDown}
        onPointerDown={(event) => {
          if (event.target === event.currentTarget) setSelected(new Set());
        }}
      >
        {pages.map((page, index) => (
          <Card
            key={page.id}
            session={session.id}
            page={page}
            index={index}
            size={size}
            selected={selected.has(page.id)}
            dragging={draggedIds.has(page.id)}
            marker={
              insertBefore === index
                ? 'before'
                : insertBefore === pages.length && index === pages.length - 1
                  ? 'after'
                  : null
            }
            onPointerDown={(event) => {
              grid.current?.focus({ preventScroll: true });
              if (!selected.has(page.id) && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
                setSelected(new Set([page.id]));
                setAnchor(page.id);
              }
              reorder.begin(index, event, grid.current);
            }}
            onClick={(event) => {
              if (performance.now() - dragEnded.current < 80) return;
              if (event.shiftKey && anchor !== null) {
                setSelected(new Set(selectRange(order, anchor, page.id)));
              } else if (event.ctrlKey || event.metaKey) {
                const next = new Set(selected);
                if (next.has(page.id)) next.delete(page.id);
                else next.add(page.id);
                setSelected(next);
                setAnchor(page.id);
              } else {
                setSelected(new Set([page.id]));
                setAnchor(page.id);
              }
            }}
          />
        ))}
      </div>

      <Dialog
        open={insertTarget !== null}
        title="Password required"
        onClose={() => setInsertTarget(null)}
        actions={
          <>
            <Button variant="ghost" onClick={() => setInsertTarget(null)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              disabled={!password}
              onClick={() => insertTarget && void tryInsert(insertTarget.path, password)}
            >
              Unlock
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <p>
            {insertTarget ? baseName(insertTarget.path) : ''} is protected.
            {insertTarget?.retry ? ' That password was not correct.' : ''}
          </p>
          <input
            className="field"
            type="password"
            aria-label="Password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        </div>
      </Dialog>
    </section>
  );
}
