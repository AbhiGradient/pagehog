import { ipc } from '../../services/ipc/client';
import type { SessionId } from '../../services/ipc/types';

const MAX_ENTRIES = 160;
const entries = new Map<string, string>();
const pending = new Map<string, Promise<string>>();

export function widthBucket(width: number): number {
  return Math.max(64, Math.ceil(width / 64) * 64);
}

function keyOf(session: SessionId, pageId: number, rotation: number, width: number): string {
  return `${session}:${pageId}:${rotation}:${width}`;
}

function remember(key: string, url: string): void {
  entries.set(key, url);
  while (entries.size > MAX_ENTRIES) {
    const oldest = entries.keys().next().value;
    if (oldest === undefined) break;
    const stale = entries.get(oldest);
    entries.delete(oldest);
    if (stale) URL.revokeObjectURL(stale);
  }
}

export function cachedPage(
  session: SessionId,
  pageId: number,
  rotation: number,
  width: number,
): string | undefined {
  const key = keyOf(session, pageId, rotation, widthBucket(width));
  const url = entries.get(key);
  if (url) {
    entries.delete(key);
    entries.set(key, url);
  }
  return url;
}

export function loadPage(
  session: SessionId,
  pageId: number,
  rotation: number,
  width: number,
): Promise<string> {
  const bucket = widthBucket(width);
  const key = keyOf(session, pageId, rotation, bucket);
  const hit = cachedPage(session, pageId, rotation, bucket);
  if (hit) return Promise.resolve(hit);
  const inflight = pending.get(key);
  if (inflight) return inflight;
  const request = ipc
    .renderPage(session, pageId, bucket)
    .then((blob) => {
      const url = URL.createObjectURL(blob);
      remember(key, url);
      return url;
    })
    .finally(() => pending.delete(key));
  pending.set(key, request);
  return request;
}

export function dropSessionPages(session: SessionId): void {
  for (const [key, url] of entries) {
    if (key.startsWith(`${session}:`)) {
      URL.revokeObjectURL(url);
      entries.delete(key);
    }
  }
}

export function clearRenderCache(): void {
  for (const url of entries.values()) URL.revokeObjectURL(url);
  entries.clear();
}
