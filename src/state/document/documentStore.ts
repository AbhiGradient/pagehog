import { create } from 'zustand';

import { type IpcError, ipc, toIpcError } from '../../services/ipc/client';
import type { DocumentState, EditCommand, SessionId } from '../../services/ipc/types';
import { useWorkspaceStore } from '../workspace/workspaceStore';

interface DocumentStoreState {
  documents: Record<SessionId, DocumentState>;
  error: IpcError | null;
  load: (id: SessionId) => Promise<void>;
  edit: (id: SessionId, command: EditCommand) => Promise<boolean>;
  undo: (id: SessionId) => Promise<void>;
  redo: (id: SessionId) => Promise<void>;
  forget: (id: SessionId) => void;
  clearError: () => void;
}

export const useDocumentStore = create<DocumentStoreState>((set, get) => {
  const store = (id: SessionId, state: DocumentState) =>
    set({ documents: { ...get().documents, [id]: state }, error: null });
  const fail = (error: unknown) => set({ error: toIpcError(error) });
  return {
    documents: {},
    error: null,
    load: async (id) => {
      try {
        store(id, await ipc.sessionState(id));
      } catch (error) {
        fail(error);
      }
    },
    edit: async (id, command) => {
      try {
        store(id, await ipc.editSession(id, command));
        await useWorkspaceStore.getState().refresh();
        return true;
      } catch (error) {
        fail(error);
        return false;
      }
    },
    undo: async (id) => {
      if (await useWorkspaceStore.getState().undo(id)) await get().load(id);
    },
    redo: async (id) => {
      if (await useWorkspaceStore.getState().redo(id)) await get().load(id);
    },
    forget: (id) => {
      const rest = { ...get().documents };
      delete rest[id];
      set({ documents: rest });
    },
    clearError: () => {
      if (get().error) set({ error: null });
    },
  };
});
