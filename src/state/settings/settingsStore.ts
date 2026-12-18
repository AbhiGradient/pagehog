import { create } from 'zustand';

import { type IpcError, ipc, toIpcError } from '../../services/ipc/client';
import type { Settings } from '../../services/ipc/types';

export const DEFAULT_SETTINGS: Settings = {
  theme: 'system',
  sidebar_collapsed: 'false',
  recent_limit: '10',
};

interface SettingsState {
  values: Settings;
  loaded: boolean;
  error: IpcError | null;
  load: () => Promise<void>;
  set: (key: string, value: string) => Promise<boolean>;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  values: DEFAULT_SETTINGS,
  loaded: false,
  error: null,
  load: async () => {
    try {
      const values = await ipc.getSettings();
      set({ values: { ...DEFAULT_SETTINGS, ...values }, loaded: true, error: null });
    } catch (error) {
      set({ loaded: true, error: toIpcError(error) });
    }
  },
  set: async (key, value) => {
    const previous = get().values;
    set({ values: { ...previous, [key]: value } });
    try {
      const saved = await ipc.setSetting(key, value);
      set({ values: { ...DEFAULT_SETTINGS, ...saved }, error: null });
      return true;
    } catch (error) {
      const failure = toIpcError(error);
      if (failure.code === 'ipc_unavailable') {
        set({ error: failure });
        return true;
      }
      set({ values: previous, error: failure });
      return false;
    }
  },
}));
