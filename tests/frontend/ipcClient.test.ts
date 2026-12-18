import { invoke } from '@tauri-apps/api/core';
import { describe, expect, it, vi } from 'vitest';

import { IpcError, ipc, toIpcError } from '../../src/services/ipc/client';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

describe('ipc client', () => {
  it('passes command names and arguments to the shell', async () => {
    vi.mocked(invoke).mockResolvedValueOnce([]);
    await ipc.listSessions();
    expect(invoke).toHaveBeenCalledWith('list_sessions', undefined);

    vi.mocked(invoke).mockResolvedValueOnce(undefined);
    await ipc.closeSession('abc', true);
    expect(invoke).toHaveBeenCalledWith('close_session', { id: 'abc', force: true });
  });

  it('sends a null password when none is given', async () => {
    vi.mocked(invoke).mockResolvedValueOnce({});
    await ipc.openSession('C:\\docs\\a.pdf');
    expect(invoke).toHaveBeenCalledWith('open_session', {
      path: 'C:\\docs\\a.pdf',
      password: null,
    });
  });

  it('maps backend error objects to IpcError with a stable code', async () => {
    vi.mocked(invoke).mockRejectedValueOnce({ code: 'password_required', message: 'locked' });
    await expect(ipc.appInfo()).rejects.toMatchObject({
      code: 'password_required',
      message: 'locked',
    });
  });

  it('reports an unavailable shell when invoke itself fails', () => {
    const error = toIpcError(new TypeError('window.__TAURI_INTERNALS__ is undefined'));
    expect(error).toBeInstanceOf(IpcError);
    expect(error.code).toBe('ipc_unavailable');
  });
});
