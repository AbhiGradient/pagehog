import { useCallback, useRef, useState } from 'react';

import { useJob } from '../../hooks/useJob';
import { useReorder } from '../../hooks/useReorder';
import { ipc, toIpcError } from '../../services/ipc/client';
import { pickPdfs, pickSavePath, useFileDrop } from '../../services/files';
import { useNavigationStore } from '../../state/navigation/navigationStore';
import { useOpenStore } from '../../state/open/openStore';
import { baseName } from '../../utils/path';
import { Button, cx, Dialog, EmptyState, GlassPanel, Icon, IconButton, Skeleton } from '../../ui';
import { JobStatus } from '../pages/JobStatus';
import { canMerge, type MergeEntry, moveEntry, totalPages } from './mergeList';
import './merger.css';

const LOCKED = new Set(['password_required', 'incorrect_password']);

export function MergerView() {
  const [entries, setEntries] = useState<MergeEntry[]>([]);
  const [unlock, setUnlock] = useState<{ key: number; retry: boolean } | null>(null);
  const [password, setPassword] = useState('');
  const counter = useRef(0);
  const list = useRef<HTMLUListElement>(null);
  const job = useJob();
  const openPaths = useOpenStore((state) => state.openPaths);
  const navigate = useNavigationStore((state) => state.navigate);
  const running = job.state.status === 'running';

  const check = useCallback(
    async (targets: Array<{ key: number; path: string; password: string | null }>) => {
      try {
        const results = await ipc.checkFiles(
          targets.map((target) => ({ path: target.path, password: target.password })),
        );
        setEntries((previous) =>
          previous.map((entry) => {
            const index = targets.findIndex((target) => target.key === entry.key);
            const result = index >= 0 ? results[index] : undefined;
            if (!result) return entry;
            return { ...entry, checking: false, pageCount: result.page_count, error: result.error };
          }),
        );
      } catch (raw) {
        const error = toIpcError(raw);
        setEntries((previous) =>
          previous.map((entry) =>
            targets.some((target) => target.key === entry.key)
              ? { ...entry, checking: false, error: { code: error.code, message: error.message } }
              : entry,
          ),
        );
      }
    },
    [],
  );

  const add = useCallback(
    (paths: string[]) => {
      if (running || paths.length === 0) return;
      const fresh = paths.map((path) => ({
        key: ++counter.current,
        path,
        password: null,
      }));
      setEntries((previous) => [
        ...previous,
        ...fresh.map((item) => ({
          ...item,
          pageCount: 0,
          checking: true,
          error: null,
        })),
      ]);
      void check(fresh);
    },
    [check, running],
  );

  useFileDrop(add);

  const onMove = useCallback((from: number, insertBefore: number) => {
    setEntries((previous) => moveEntry(previous, from, insertBefore));
  }, []);
  const reorder = useReorder({ itemSelector: '[data-merge-row]', axis: 'y', onMove });

  const retryWith = async (secret: string) => {
    if (!unlock) return;
    const entry = entries.find((item) => item.key === unlock.key);
    if (!entry) return;
    setEntries((previous) =>
      previous.map((item) =>
        item.key === entry.key ? { ...item, password: secret, checking: true, error: null } : item,
      ),
    );
    setUnlock(null);
    setPassword('');
    await check([{ key: entry.key, path: entry.path, password: secret }]);
  };

  const merge = async () => {
    const destination = await pickSavePath('merged.pdf');
    if (!destination) return;
    const sources = entries.map((entry) => ({ path: entry.path, password: entry.password }));
    await job.run(() => ipc.startMerge(sources, destination));
  };

  const ready = canMerge(entries);
  const problem = entries.some((entry) => entry.error !== null);
  const output = job.state.status === 'done' ? job.state.output : null;
  const resultPath = output && typeof output.path === 'string' ? output.path : null;

  const insertBefore = reorder.state.insertBefore;

  return (
    <section className="view" aria-labelledby="merge-title">
      <div className="tool-head">
        <h1 id="merge-title" className="view-title">
          Merge PDFs
        </h1>
        <p className="tool-sub">
          Combine files in the order shown. Your originals are never changed.
        </p>
      </div>

      <div className="tool-actions">
        <Button icon="plus" disabled={running} onClick={() => void pickPdfs(true).then(add)}>
          Add PDFs
        </Button>
        <Button
          variant="ghost"
          disabled={entries.length === 0 || running}
          onClick={() => setEntries([])}
        >
          Clear
        </Button>
        <div className="toolbar-spacer" />
        <span className="toolbar-note">
          {entries.length > 0 ? `${entries.length} files, ${totalPages(entries)} pages` : ''}
        </span>
        <Button
          variant="primary"
          icon="merge"
          disabled={!ready || running}
          onClick={() => void merge()}
        >
          Merge
        </Button>
      </div>

      {problem ? (
        <p className="tool-warning" role="status">
          Some files cannot be merged. Unlock them or remove them to continue.
        </p>
      ) : null}

      <JobStatus
        state={job.state}
        onCancel={job.cancel}
        onDismiss={job.reset}
        doneLabel={typeof output?.pages === 'number' ? `Merged ${output.pages} pages` : 'Merged'}
        action={
          resultPath ? (
            <Button
              size="sm"
              onClick={() => {
                void openPaths([resultPath]);
                navigate('view');
              }}
            >
              Open result
            </Button>
          ) : null
        }
      />

      <GlassPanel className="view-panel merge-panel">
        {entries.length === 0 ? (
          <EmptyState
            icon="merge"
            title="Add PDFs to merge"
            description="Choose files or drop them anywhere in this window. Drag rows to change the order."
            action={
              <Button variant="primary" icon="plus" onClick={() => void pickPdfs(true).then(add)}>
                Add PDFs
              </Button>
            }
          />
        ) : (
          <ul ref={list} className="merge-list" aria-label="Files to merge">
            {entries.map((entry, index) => (
              <li
                key={entry.key}
                data-merge-row
                data-marker={
                  insertBefore === index
                    ? 'before'
                    : insertBefore === entries.length && index === entries.length - 1
                      ? 'after'
                      : undefined
                }
                className={cx(
                  'merge-row',
                  reorder.state.dragging === index && 'merge-row-dragging',
                )}
                onPointerDown={(event) => {
                  if ((event.target as HTMLElement).closest('button')) return;
                  if (!running) reorder.begin(index, event, list.current);
                }}
              >
                <span className="merge-grip" aria-hidden="true">
                  <Icon name="file" />
                </span>
                <span className="merge-index">{index + 1}</span>
                <span className="merge-name" title={entry.path}>
                  {baseName(entry.path)}
                </span>
                <span className="merge-meta">
                  {entry.checking ? (
                    <Skeleton />
                  ) : entry.error ? (
                    <span className="merge-error" role="alert">
                      {entry.error.message}
                    </span>
                  ) : (
                    `${entry.pageCount} ${entry.pageCount === 1 ? 'page' : 'pages'}`
                  )}
                </span>
                {entry.error && LOCKED.has(entry.error.code) ? (
                  <Button
                    size="sm"
                    icon="lock"
                    onClick={() => {
                      setUnlock({
                        key: entry.key,
                        retry: entry.error?.code === 'incorrect_password',
                      });
                      setPassword('');
                    }}
                  >
                    Unlock
                  </Button>
                ) : null}
                <IconButton
                  icon="arrowUp"
                  label={`Move ${baseName(entry.path)} up`}
                  disabled={index === 0 || running}
                  onClick={() => setEntries((previous) => moveEntry(previous, index, index - 1))}
                />
                <IconButton
                  icon="arrowDown"
                  label={`Move ${baseName(entry.path)} down`}
                  disabled={index === entries.length - 1 || running}
                  onClick={() => setEntries((previous) => moveEntry(previous, index, index + 2))}
                />
                <IconButton
                  icon="close"
                  label={`Remove ${baseName(entry.path)}`}
                  disabled={running}
                  onClick={() =>
                    setEntries((previous) => previous.filter((item) => item.key !== entry.key))
                  }
                />
              </li>
            ))}
          </ul>
        )}
      </GlassPanel>

      <Dialog
        open={unlock !== null}
        title="Password required"
        onClose={() => setUnlock(null)}
        actions={
          <>
            <Button variant="ghost" onClick={() => setUnlock(null)}>
              Cancel
            </Button>
            <Button variant="primary" disabled={!password} onClick={() => void retryWith(password)}>
              Unlock
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <p>
            {unlock?.retry ? 'That password was not correct.' : 'Enter the password for this file.'}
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
