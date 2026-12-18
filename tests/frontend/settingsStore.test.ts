import { beforeEach, describe, expect, it, vi } from 'vitest';

import { IpcError, ipc } from '../../src/services/ipc/client';
import { DEFAULT_SETTINGS, useSettingsStore } from '../../src/state/settings/settingsStore';

vi.mock('../../src/services/ipc/client', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/services/ipc/client')>();
  return { ...actual, ipc: { getSettings: vi.fn(), setSetting: vi.fn() } };
});

describe('settings store', () => {
  beforeEach(() => {
    useSettingsStore.setState({ values: DEFAULT_SETTINGS, loaded: false, error: null });
  });

  it('loads stored values over the defaults', async () => {
    vi.mocked(ipc.getSettings).mockResolvedValue({ theme: 'dark' });
    await useSettingsStore.getState().load();
    const { values, loaded } = useSettingsStore.getState();
    expect(loaded).toBe(true);
    expect(values.theme).toBe('dark');
    expect(values.recent_limit).toBe('10');
  });

  it('keeps defaults and records the error when the backend is unreachable', async () => {
    vi.mocked(ipc.getSettings).mockRejectedValue(new IpcError('ipc_unavailable', 'no shell'));
    await useSettingsStore.getState().load();
    expect(useSettingsStore.getState().values).toEqual(DEFAULT_SETTINGS);
    expect(useSettingsStore.getState().error?.code).toBe('ipc_unavailable');
  });

  it('applies a change immediately and adopts the backend result', async () => {
    let release: (value: Record<string, string>) => void = () => undefined;
    vi.mocked(ipc.setSetting).mockReturnValue(new Promise((resolve) => (release = resolve)));
    const pending = useSettingsStore.getState().set('theme', 'light');
    expect(useSettingsStore.getState().values.theme).toBe('light');
    release({ ...DEFAULT_SETTINGS, theme: 'light' });
    expect(await pending).toBe(true);
    expect(ipc.setSetting).toHaveBeenCalledWith('theme', 'light');
  });

  it('rolls back when the backend rejects the value', async () => {
    vi.mocked(ipc.setSetting).mockRejectedValue(new IpcError('invalid_input', 'not valid'));
    expect(await useSettingsStore.getState().set('theme', 'neon')).toBe(false);
    expect(useSettingsStore.getState().values.theme).toBe('system');
    expect(useSettingsStore.getState().error?.code).toBe('invalid_input');
  });

  it('keeps the change for the session when there is no backend, so browser preview still works', async () => {
    vi.mocked(ipc.setSetting).mockRejectedValue(new IpcError('ipc_unavailable', 'no shell'));
    expect(await useSettingsStore.getState().set('theme', 'dark')).toBe(true);
    expect(useSettingsStore.getState().values.theme).toBe('dark');
  });
});
