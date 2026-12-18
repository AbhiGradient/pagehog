import { create } from 'zustand';

import { type IpcError, ipc, toIpcError } from '../../services/ipc/client';
import type { SessionId, SessionSummary } from '../../services/ipc/types';

interface WorkspaceState {
  sessions: SessionSummary[];
  error: IpcError | null;
  refresh: () => Promise<boolean>;
  open: (path: string, password?: string) => Promise<boolean>;
  close: (id: SessionId, force?: boolean) => Promise<boolean>;
  activate: (id: SessionId) => Promise<boolean>;
  undo: (id: SessionId) => Promise<boolean>;
  redo: (id: SessionId) => Promise<boolean>;
  clearError: () => void;
}

export const useWorkspaceStore = create<WorkspaceState>((set, get) => {
  const run = async (action: () => Promise<unknown>): Promise<boolean> => {
    try {
      await action();
      set({ sessions: await ipc.listSessions(), error: null });
      return true;
    } catch (error) {
      set({ error: toIpcError(error) });
      return false;
    }
  };

  return {
    sessions: [],
    error: null,
    refresh: () => run(async () => undefined),
    open: (path, password) => run(() => ipc.openSession(path, password)),
    close: (id, force = false) => run(() => ipc.closeSession(id, force)),
    activate: (id) => run(() => ipc.activateSession(id)),
    undo: (id) => run(() => ipc.undoSession(id)),
    redo: (id) => run(() => ipc.redoSession(id)),
    clearError: () => {
      if (get().error) set({ error: null });
    },
  };
});

export function selectActiveSession(sessions: SessionSummary[]): SessionSummary | undefined {
  return sessions.find((session) => session.active);
}
