import { create } from 'zustand';

import { ipc, toIpcError } from '../../services/ipc/client';
import { useNavigationStore } from '../navigation/navigationStore';
import { useWorkspaceStore } from '../workspace/workspaceStore';

export interface PasswordPrompt {
  path: string;
  retry: boolean;
}

interface OpenState {
  prompt: PasswordPrompt | null;
  queue: string[];
  error: string | null;
  busy: boolean;
  openPaths: (paths: string[]) => Promise<void>;
  submitPassword: (password: string) => Promise<void>;
  cancelPrompt: () => Promise<void>;
  dismissError: () => void;
}

const PASSWORD_CODES = new Set(['password_required', 'incorrect_password']);

export const useOpenStore = create<OpenState>((set, get) => {
  const drain = async (paths: string[], firstPassword?: string): Promise<void> => {
    set({ busy: true, error: null });
    const remaining = [...paths];
    let password = firstPassword;
    try {
      while (remaining.length > 0) {
        const path = remaining[0]!;
        try {
          await ipc.openSession(path, password);
          remaining.shift();
          password = undefined;
          await useWorkspaceStore.getState().refresh();
          const navigation = useNavigationStore.getState();
          if (navigation.route === 'home') navigation.navigate('view');
        } catch (raw) {
          const error = toIpcError(raw);
          if (PASSWORD_CODES.has(error.code)) {
            set({
              prompt: { path, retry: error.code === 'incorrect_password' },
              queue: remaining.slice(1),
            });
            return;
          }
          remaining.shift();
          password = undefined;
          set({ error: `${path}: ${error.message}` });
        }
      }
    } finally {
      set({ busy: false });
    }
  };

  return {
    prompt: null,
    queue: [],
    error: null,
    busy: false,
    openPaths: async (paths) => {
      if (paths.length > 0 && !get().busy && !get().prompt) await drain(paths);
    },
    submitPassword: async (password) => {
      const { prompt, queue } = get();
      if (!prompt) return;
      set({ prompt: null, queue: [] });
      await drain([prompt.path, ...queue], password);
    },
    cancelPrompt: async () => {
      const { queue } = get();
      set({ prompt: null, queue: [] });
      await drain(queue);
    },
    dismissError: () => set({ error: null }),
  };
});
