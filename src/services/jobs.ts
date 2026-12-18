import { listen } from '@tauri-apps/api/event';

import { toIpcError } from './ipc/client';
import type { JobEvent } from './ipc/types';

export interface JobProgress {
  done: number;
  total: number;
  message: string;
}

export interface TrackedJob<T> {
  id: Promise<string>;
  result: Promise<T>;
}

export function trackJob<T = Record<string, unknown>>(
  start: () => Promise<string>,
  onProgress: (progress: JobProgress) => void,
): TrackedJob<T> {
  let resolveId: (id: string) => void = () => undefined;
  const id = new Promise<string>((resolve) => {
    resolveId = resolve;
  });
  const result = (async () => {
    const buffered: JobEvent[] = [];
    let jobId: string | null = null;
    let settle: (event: JobEvent) => void = () => undefined;
    const finished = new Promise<JobEvent>((resolve) => {
      settle = resolve;
    });
    const handle = (event: JobEvent) => {
      if (event.event === 'progress') onProgress(event);
      if (event.event === 'finished' || event.event === 'failed' || event.event === 'cancelled') {
        settle(event);
      }
    };
    const unlisten = await listen<JobEvent>('job:event', (message) => {
      if (jobId === null) buffered.push(message.payload);
      else if (message.payload.id === jobId) handle(message.payload);
    });
    try {
      jobId = await start();
      resolveId(jobId);
      for (const event of buffered) if (event.id === jobId) handle(event);
      const outcome = await finished;
      if (outcome.event === 'failed') throw toIpcError(outcome.error);
      if (outcome.event === 'cancelled')
        throw toIpcError({ code: 'cancelled', message: 'Cancelled' });
      return (outcome.event === 'finished' ? outcome.output : {}) as T;
    } finally {
      unlisten();
    }
  })();
  return { id, result };
}
