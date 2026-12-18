import { useCallback, useRef, useState } from 'react';

import { ipc, toIpcError } from '../services/ipc/client';
import { trackJob } from '../services/jobs';

export type JobState =
  | { status: 'idle' }
  | { status: 'running'; fraction: number | undefined; message: string }
  | { status: 'done'; output: Record<string, unknown> }
  | { status: 'failed'; message: string }
  | { status: 'cancelled' };

export function useJob() {
  const [state, setState] = useState<JobState>({ status: 'idle' });
  const jobId = useRef<string | null>(null);

  const run = useCallback(async (start: () => Promise<string>) => {
    setState({ status: 'running', fraction: undefined, message: 'Starting' });
    const job = trackJob<Record<string, unknown>>(start, (progress) =>
      setState({
        status: 'running',
        fraction: progress.total > 0 ? progress.done / progress.total : undefined,
        message: progress.message,
      }),
    );
    void job.id.then((id) => {
      jobId.current = id;
    });
    try {
      const output = await job.result;
      setState({ status: 'done', output });
      return output;
    } catch (raw) {
      const error = toIpcError(raw);
      setState(
        error.code === 'cancelled'
          ? { status: 'cancelled' }
          : { status: 'failed', message: error.message },
      );
      return null;
    } finally {
      jobId.current = null;
    }
  }, []);

  const cancel = useCallback(() => {
    if (jobId.current) void ipc.cancelJob(jobId.current);
  }, []);

  const reset = useCallback(() => setState({ status: 'idle' }), []);

  return { state, run, cancel, reset };
}
