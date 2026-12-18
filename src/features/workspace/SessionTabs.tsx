import type { SessionId, SessionSummary } from '../../services/ipc/types';

interface SessionTabsProps {
  sessions: SessionSummary[];
  onActivate: (id: SessionId) => void;
  onClose: (id: SessionId) => void;
}

export function SessionTabs({ sessions, onActivate, onClose }: SessionTabsProps) {
  if (sessions.length === 0) {
    return <p className="tabs-empty">No documents open</p>;
  }
  return (
    <div className="tabs" role="tablist" aria-label="Open documents">
      {sessions.map((session) => (
        <div key={session.id} className="tab" data-active={session.active}>
          <button
            type="button"
            role="tab"
            aria-selected={session.active}
            className="tab-title"
            onClick={() => onActivate(session.id)}
          >
            {session.name}
            {session.history.dirty ? <span aria-label="Unsaved changes"> ●</span> : null}
          </button>
          <button
            type="button"
            className="tab-close"
            aria-label={`Close ${session.name}`}
            onClick={() => onClose(session.id)}
          >
            ×
          </button>
        </div>
      ))}
    </div>
  );
}
