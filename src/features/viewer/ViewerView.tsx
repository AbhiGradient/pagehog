import { type FormEvent, useCallback, useEffect, useMemo, useState } from 'react';

import { ipc, toIpcError } from '../../services/ipc/client';
import type { PageHit, PageView, Rect } from '../../services/ipc/types';
import { useDocumentStore } from '../../state/document/documentStore';
import { Button, cx, IconButton } from '../../ui';
import { NoDocument } from '../pages/NoDocument';
import { useActiveDocument } from '../pages/useActiveDocument';
import type { ZoomMode } from './layout';
import { PageStack, type StackMetrics } from './PageStack';
import { Thumbnails } from './Thumbnails';
import { stepZoomMode, ZoomControls } from './ZoomControls';

interface FlatHit {
  pageId: number;
  rect: Rect;
}

export function ViewerView() {
  const { session, doc } = useActiveDocument();
  const [zoom, setZoom] = useState<ZoomMode>({ kind: 'fit-width' });
  const [metrics, setMetrics] = useState<StackMetrics>({ scale: 1, current: 0 });
  const [jump, setJump] = useState<{ index: number; nonce: number }>();
  const [showThumbs, setShowThumbs] = useState(true);
  const [searchOpen, setSearchOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [matchCase, setMatchCase] = useState(false);
  const [hits, setHits] = useState<PageHit[] | null>(null);
  const [hitIndex, setHitIndex] = useState(0);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [searching, setSearching] = useState(false);
  const [pageInput, setPageInput] = useState('1');
  const undo = useDocumentStore((state) => state.undo);

  const sessionId = session?.id;
  const pages = doc?.pages;

  useEffect(() => {
    setHits(null);
    setHitIndex(0);
    setQuery('');
  }, [sessionId]);

  useEffect(() => {
    setPageInput(String(metrics.current + 1));
  }, [metrics.current]);

  const flat = useMemo<FlatHit[]>(
    () => (hits ?? []).flatMap((hit) => hit.rects.map((rect) => ({ pageId: hit.page_id, rect }))),
    [hits],
  );

  const goTo = useCallback((index: number) => {
    setJump((previous) => ({ index, nonce: (previous?.nonce ?? 0) + 1 }));
  }, []);

  const focusHit = useCallback(
    (index: number, list: FlatHit[]) => {
      const hit = list[index];
      if (!hit || !pages) return;
      setHitIndex(index);
      const position = pages.findIndex((page) => page.id === hit.pageId);
      if (position >= 0) goTo(position);
    },
    [pages, goTo],
  );

  const runSearch = async (event: FormEvent) => {
    event.preventDefault();
    if (!sessionId || !query.trim()) return;
    setSearching(true);
    setSearchError(null);
    try {
      const result = await ipc.searchSession(sessionId, query, matchCase);
      setHits(result);
      const list = result.flatMap((hit) =>
        hit.rects.map((rect) => ({ pageId: hit.page_id, rect })),
      );
      setHitIndex(0);
      if (list.length > 0) focusHit(0, list);
    } catch (error) {
      setSearchError(toIpcError(error).message);
    } finally {
      setSearching(false);
    }
  };

  const overlay = useCallback(
    (page: PageView) => {
      if (flat.length === 0) return null;
      const marks = flat.flatMap((hit, index) => (hit.pageId === page.id ? [{ hit, index }] : []));
      if (marks.length === 0) return null;
      return (
        <div className="hit-layer" aria-hidden="true">
          {marks.map(({ hit, index }) => (
            <span
              key={index}
              className={cx('hit', index === hitIndex && 'hit-current')}
              style={{
                left: `${hit.rect[0] * 100}%`,
                top: `${hit.rect[1] * 100}%`,
                width: `${hit.rect[2] * 100}%`,
                height: `${hit.rect[3] * 100}%`,
              }}
            />
          ))}
        </div>
      );
    },
    [flat, hitIndex],
  );

  const zoomStep = useCallback(
    (direction: 1 | -1) => setZoom(stepZoomMode(metrics.scale, direction)),
    [metrics.scale],
  );

  if (!session || !doc || !pages) {
    return (
      <section className="view view-fill">
        <NoDocument purpose="The viewer shows the pages of the active document." />
      </section>
    );
  }

  const total = pages.length;
  const submitPage = (event: FormEvent) => {
    event.preventDefault();
    const value = Number.parseInt(pageInput, 10);
    if (Number.isFinite(value)) goTo(Math.min(total, Math.max(1, value)) - 1);
  };

  return (
    <section
      className="view view-fill viewer"
      aria-label="Viewer"
      onKeyDown={(event) => {
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
          event.preventDefault();
          setSearchOpen(true);
        }
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'z') {
          event.preventDefault();
          void undo(session.id);
        }
      }}
    >
      <div className="toolbar glass">
        <IconButton
          icon="pages"
          label="Toggle thumbnails"
          aria-pressed={showThumbs}
          onClick={() => setShowThumbs((value) => !value)}
        />
        <div className="toolbar-group" role="group" aria-label="Page">
          <IconButton
            icon="arrowUp"
            label="Previous page"
            disabled={metrics.current <= 0}
            onClick={() => goTo(metrics.current - 1)}
          />
          <form onSubmit={submitPage} className="page-jump">
            <input
              className="field field-small"
              aria-label="Page number"
              inputMode="numeric"
              value={pageInput}
              onChange={(event) => setPageInput(event.target.value)}
              onBlur={() => setPageInput(String(metrics.current + 1))}
            />
            <span>/ {total}</span>
          </form>
          <IconButton
            icon="arrowDown"
            label="Next page"
            disabled={metrics.current >= total - 1}
            onClick={() => goTo(metrics.current + 1)}
          />
        </div>
        <ZoomControls mode={zoom} scale={metrics.scale} onChange={setZoom} />
        <IconButton
          icon="search"
          label="Search"
          aria-pressed={searchOpen}
          onClick={() => setSearchOpen((value) => !value)}
        />
      </div>

      {searchOpen ? (
        <form className="searchbar glass" onSubmit={runSearch} role="search">
          <input
            className="field"
            autoFocus
            aria-label="Search text"
            placeholder="Search in this document"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
          <Button
            size="sm"
            aria-pressed={matchCase}
            variant={matchCase ? 'primary' : 'secondary'}
            onClick={() => setMatchCase((value) => !value)}
          >
            Aa
          </Button>
          <Button size="sm" type="submit" busy={searching}>
            Find
          </Button>
          <IconButton
            icon="arrowUp"
            label="Previous match"
            disabled={flat.length === 0}
            onClick={() => focusHit((hitIndex - 1 + flat.length) % flat.length, flat)}
          />
          <IconButton
            icon="arrowDown"
            label="Next match"
            disabled={flat.length === 0}
            onClick={() => focusHit((hitIndex + 1) % flat.length, flat)}
          />
          <span className="search-count" aria-live="polite">
            {searchError ??
              (hits === null
                ? ''
                : flat.length === 0
                  ? 'No matches'
                  : `${hitIndex + 1} of ${flat.length}`)}
          </span>
        </form>
      ) : null}

      <div className="viewer-body">
        {showThumbs ? (
          <Thumbnails
            session={session.id}
            pages={pages}
            current={metrics.current}
            onSelect={goTo}
          />
        ) : null}
        <PageStack
          session={session.id}
          pages={pages}
          zoom={zoom}
          scrollTo={jump}
          onMetrics={setMetrics}
          onZoomStep={zoomStep}
          overlay={overlay}
        />
      </div>
    </section>
  );
}
