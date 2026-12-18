import type { JobState } from '../../hooks/useJob';
import { Button, ProgressBar, StatusBadge } from '../../ui';

interface JobStatusProps {
  state: JobState;
  onCancel: () => void;
  onDismiss: () => void;
  doneLabel?: string;
  action?: React.ReactNode;
}

export function JobStatus({
  state,
  onCancel,
  onDismiss,
  doneLabel = 'Saved',
  action,
}: JobStatusProps) {
  if (state.status === 'idle') return null;
  const path =
    state.status === 'done' && typeof state.output.path === 'string' ? state.output.path : null;
  return (
    <div className="job-status glass" role="status">
      {state.status === 'running' ? (
        <>
          <div className="job-text">
            <span>{state.message}</span>
            <ProgressBar label="Progress" value={state.fraction} />
          </div>
          <Button size="sm" onClick={onCancel}>
            Cancel
          </Button>
        </>
      ) : null}
      {state.status === 'done' ? (
        <>
          <StatusBadge kind="success">{doneLabel}</StatusBadge>
          {path ? <span className="job-path">{path}</span> : null}
          {action}
          <Button size="sm" variant="ghost" onClick={onDismiss}>
            Dismiss
          </Button>
        </>
      ) : null}
      {state.status === 'failed' ? (
        <>
          <StatusBadge kind="error">Failed</StatusBadge>
          <span className="job-path">{state.message}</span>
          <Button size="sm" variant="ghost" onClick={onDismiss}>
            Dismiss
          </Button>
        </>
      ) : null}
      {state.status === 'cancelled' ? (
        <>
          <StatusBadge kind="neutral">Cancelled</StatusBadge>
          <Button size="sm" variant="ghost" onClick={onDismiss}>
            Dismiss
          </Button>
        </>
      ) : null}
    </div>
  );
}
