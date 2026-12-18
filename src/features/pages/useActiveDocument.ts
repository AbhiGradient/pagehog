import { useEffect } from 'react';

import type { DocumentState, SessionSummary } from '../../services/ipc/types';
import { useDocumentStore } from '../../state/document/documentStore';
import { selectActiveSession, useWorkspaceStore } from '../../state/workspace/workspaceStore';

export interface ActiveDocument {
  session: SessionSummary | undefined;
  doc: DocumentState | undefined;
}

export function useActiveDocument(): ActiveDocument {
  const sessions = useWorkspaceStore((state) => state.sessions);
  const session = selectActiveSession(sessions);
  const doc = useDocumentStore((state) => (session ? state.documents[session.id] : undefined));
  const load = useDocumentStore((state) => state.load);
  const id = session?.id;
  useEffect(() => {
    if (id && !doc) void load(id);
  }, [id, doc, load]);
  return { session, doc };
}
