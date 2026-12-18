import { beforeEach, describe, expect, it, vi } from 'vitest';

import { ipc } from '../../src/services/ipc/client';
import type { SessionSummary } from '../../src/services/ipc/types';
import { selectActiveSession, useWorkspaceStore } from '../../src/state/workspace/workspaceStore';

vi.mock('../../src/services/ipc/client', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/services/ipc/client')>();
  return {
    ...actual,
    ipc: {
      openSession: vi.fn(),
      closeSession: vi.fn(),
      activateSession: vi.fn(),
      listSessions: vi.fn(),
      undoSession: vi.fn(),
      redoSession: vi.fn(),
    },
  };
});

const history = {
  can_undo: false,
  can_redo: false,
  undo_label: null,
  redo_label: null,
  dirty: false,
};

function session(id: string, active: boolean): SessionSummary {
  return { id, name: `${id}.pdf`, path: `/${id}.pdf`, page_count: 3, active, history };
}

describe('workspace store', () => {
  beforeEach(() => {
    useWorkspaceStore.setState({ sessions: [], error: null });
  });

  it('mirrors the backend session list after opening a document', async () => {
    vi.mocked(ipc.openSession).mockResolvedValue(session('a', true));
    vi.mocked(ipc.listSessions).mockResolvedValue([session('a', true)]);
    expect(await useWorkspaceStore.getState().open('/a.pdf')).toBe(true);
    expect(useWorkspaceStore.getState().sessions).toHaveLength(1);
    expect(selectActiveSession(useWorkspaceStore.getState().sessions)?.id).toBe('a');
  });

  it('keeps several independent sessions and reports the active one', async () => {
    vi.mocked(ipc.listSessions).mockResolvedValue([session('a', false), session('b', true)]);
    await useWorkspaceStore.getState().refresh();
    expect(useWorkspaceStore.getState().sessions.map((s) => s.id)).toEqual(['a', 'b']);
    expect(selectActiveSession(useWorkspaceStore.getState().sessions)?.id).toBe('b');
  });

  it('stores the backend error and leaves sessions unchanged on failure', async () => {
    useWorkspaceStore.setState({ sessions: [session('a', true)] });
    const { IpcError } = await import('../../src/services/ipc/client');
    vi.mocked(ipc.openSession).mockRejectedValue(new IpcError('password_required', 'locked'));
    expect(await useWorkspaceStore.getState().open('/locked.pdf')).toBe(false);
    expect(useWorkspaceStore.getState().error?.code).toBe('password_required');
    expect(useWorkspaceStore.getState().sessions).toHaveLength(1);
  });

  it('clears a stored error on request', () => {
    useWorkspaceStore.setState({ error: new Error('x') as never });
    useWorkspaceStore.getState().clearError();
    expect(useWorkspaceStore.getState().error).toBeNull();
  });
});
