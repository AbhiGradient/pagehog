import { useEffect, useState } from 'react';

import type { PageView, SessionId } from '../../services/ipc/types';
import { cachedPage, loadPage } from './renderCache';

interface PageImageProps {
  session: SessionId;
  page: PageView;
  widthPx: number;
  delayMs?: number;
  className?: string;
}

export function PageImage({ session, page, widthPx, delayMs = 60, className }: PageImageProps) {
  const [url, setUrl] = useState<string | undefined>(() =>
    cachedPage(session, page.id, page.rotation, widthPx),
  );
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const hit = cachedPage(session, page.id, page.rotation, widthPx);
    if (hit) {
      setUrl(hit);
      setFailed(false);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      loadPage(session, page.id, page.rotation, widthPx)
        .then((next) => {
          if (!cancelled) {
            setUrl(next);
            setFailed(false);
          }
        })
        .catch(() => !cancelled && setFailed(true));
    }, delayMs);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [session, page.id, page.rotation, widthPx, delayMs]);

  if (failed)
    return (
      <div
        className={className}
        data-state="failed"
        role="img"
        aria-label="Page could not be drawn"
      />
    );
  if (!url) return <div className={className} data-state="loading" aria-busy="true" />;
  return <img className={className} src={url} alt={`Page ${page.page + 1}`} draggable={false} />;
}
