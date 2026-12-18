import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { App } from '../../src/app/App';
import { IpcError, ipc } from '../../src/services/ipc/client';
import type { AppInfo, SessionSummary } from '../../src/services/ipc/types';
import { useNavigationStore } from '../../src/state/navigation/navigationStore';
import { DEFAULT_SETTINGS, useSettingsStore } from '../../src/state/settings/settingsStore';
import { useWorkspaceStore } from '../../src/state/workspace/workspaceStore';

vi.mock('../../src/services/ipc/client', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../../src/services/ipc/client')>();
  return {
    ...actual,
    ipc: {
      appInfo: vi.fn(),
      getSettings: vi.fn(),
      setSetting: vi.fn(),
      listSessions: vi.fn(),
      listRecentDocuments: vi.fn(),
      clearHistory: vi.fn(),
      openSession: vi.fn(),
      closeSession: vi.fn(),
      activateSession: vi.fn(),
    },
  };
});

const info: AppInfo = {
  name: 'Pagehog',
  version: '0.1.0',
  data_dir: 'C:\\Users\\me\\AppData\\Roaming\\Pagehog',
  log_dir: 'C:\\Users\\me\\AppData\\Local\\Pagehog\\logs',
  schema_version: 1,
  engines: [{ id: 'lopdf', capabilities: { inspect: 'full', merge: 'none' } }],
};

const history = {
  can_undo: false,
  can_redo: false,
  undo_label: null,
  redo_label: null,
  dirty: false,
};
const session: SessionSummary = {
  id: 's1',
  name: 'report.pdf',
  path: '/docs/report.pdf',
  page_count: 4,
  active: true,
  history,
};

function mockBackend(
  overrides: { recent?: Array<{ path: string; last_opened: number; page_count: number }> } = {},
) {
  vi.mocked(ipc.appInfo).mockResolvedValue(info);
  vi.mocked(ipc.getSettings).mockResolvedValue({ ...DEFAULT_SETTINGS });
  vi.mocked(ipc.setSetting).mockImplementation(async (key, value) => ({
    ...DEFAULT_SETTINGS,
    [key]: value,
  }));
  vi.mocked(ipc.listSessions).mockResolvedValue([session]);
  vi.mocked(ipc.listRecentDocuments).mockResolvedValue(overrides.recent ?? []);
  vi.mocked(ipc.clearHistory).mockResolvedValue({ recent_documents: 2, operations: 1 });
}

describe('application shell', () => {
  beforeEach(() => {
    document.documentElement.removeAttribute('data-theme');
    useNavigationStore.setState({ route: 'home' });
    useSettingsStore.setState({ values: DEFAULT_SETTINGS, loaded: false, error: null });
    useWorkspaceStore.setState({ sessions: [], error: null });
  });
  afterEach(cleanup);

  it('shows the home view with tools, open documents and an empty recent list', async () => {
    mockBackend();
    render(<App />);
    expect(
      await screen.findByRole('heading', { level: 1, name: /handled on this computer/ }),
    ).toBeTruthy();
    expect(screen.getAllByRole('button', { name: /Merge/ })).toHaveLength(2);
    expect(await screen.findByText('No recent documents')).toBeTruthy();
    expect(await screen.findByRole('tab', { name: 'report.pdf' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Home' }).getAttribute('aria-current')).toBe('page');
  });

  it('lists recent documents by file name', async () => {
    mockBackend({ recent: [{ path: 'C:\\Docs\\Invoice 7.pdf', last_opened: 1, page_count: 3 }] });
    render(<App />);
    expect(await screen.findByText('Invoice 7.pdf')).toBeTruthy();
    expect(screen.getByText('3 pages')).toBeTruthy();
  });

  it('explains an unavailable backend instead of failing silently', async () => {
    mockBackend();
    vi.mocked(ipc.listRecentDocuments).mockRejectedValue(
      new IpcError('ipc_unavailable', 'no shell'),
    );
    render(<App />);
    expect(await screen.findByText('Recent documents unavailable')).toBeTruthy();
    expect(screen.getByText('no shell')).toBeTruthy();
  });

  it('opens the merge tool from the sidebar and returns home', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Merge' }));
    expect(await screen.findByRole('heading', { level: 1, name: 'Merge PDFs' })).toBeTruthy();
    expect(screen.getByText('Add PDFs to merge')).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: 'Home' }));
    expect(
      await screen.findByRole('heading', { level: 1, name: /handled on this computer/ }),
    ).toBeTruthy();
  });

  it('asks for a document in the document tools when none is open', async () => {
    mockBackend();
    vi.mocked(ipc.listSessions).mockResolvedValue([]);
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Organize' }));
    expect(await screen.findByText('Open a PDF to begin')).toBeTruthy();
  });

  it('cycles the theme from the top bar, applies it and saves it', async () => {
    mockBackend();
    render(<App />);
    const toggle = await screen.findByRole('button', { name: 'Theme: system' });
    fireEvent.click(toggle);
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('dark'));
    expect(ipc.setSetting).toHaveBeenCalledWith('theme', 'dark');
    fireEvent.click(await screen.findByRole('button', { name: 'Theme: dark' }));
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('light'));
    fireEvent.click(await screen.findByRole('button', { name: 'Theme: light' }));
    await waitFor(() => expect(document.documentElement.hasAttribute('data-theme')).toBe(false));
  });

  it('applies a stored theme at startup', async () => {
    mockBackend();
    vi.mocked(ipc.getSettings).mockResolvedValue({ ...DEFAULT_SETTINGS, theme: 'light' });
    render(<App />);
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('light'));
  });

  it('collapses and expands the sidebar and persists the choice', async () => {
    mockBackend();
    const { container } = render(<App />);
    const sidebar = container.querySelector('.sidebar') as HTMLElement;
    expect(sidebar.getAttribute('data-collapsed')).toBe('false');
    fireEvent.click(await screen.findByRole('button', { name: 'Collapse sidebar' }));
    await waitFor(() => expect(sidebar.getAttribute('data-collapsed')).toBe('true'));
    expect(ipc.setSetting).toHaveBeenCalledWith('sidebar_collapsed', 'true');
    expect(screen.getByRole('button', { name: 'Expand sidebar' })).toBeTruthy();
  });

  it('changes the theme from settings with the segmented control', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    fireEvent.click(await screen.findByRole('radio', { name: 'Dark' }));
    await waitFor(() => expect(document.documentElement.getAttribute('data-theme')).toBe('dark'));
    expect(ipc.setSetting).toHaveBeenCalledWith('theme', 'dark');
  });

  it('changes how many recent documents are remembered with the dropdown', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    fireEvent.click(await screen.findByRole('combobox', { name: 'Recent documents to remember' }));
    fireEvent.click(screen.getByRole('option', { name: '20 documents' }));
    await waitFor(() => expect(ipc.setSetting).toHaveBeenCalledWith('recent_limit', '20'));
  });

  it('clears history only after confirmation and reports what was cleared', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    fireEvent.click(await screen.findByRole('button', { name: /^Clear history$/ }));
    const dialog = await screen.findByRole('dialog', { name: 'Clear history?' });
    expect(ipc.clearHistory).not.toHaveBeenCalled();
    expect(within(dialog).getByText(/PDF files and your settings are not touched/)).toBeTruthy();
    fireEvent.click(within(dialog).getByRole('button', { name: 'Clear history' }));
    await waitFor(() => expect(ipc.clearHistory).toHaveBeenCalledOnce());
    const status = await screen.findByRole('status');
    expect(status.textContent).toContain('Cleared 2 recent documents and 1 operation record');
    expect(status.textContent).toContain('Your PDF files were not touched');
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('cancelling the confirmation clears nothing', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    fireEvent.click(await screen.findByRole('button', { name: /^Clear history$/ }));
    fireEvent.click(
      within(await screen.findByRole('dialog')).getByRole('button', { name: 'Cancel' }),
    );
    expect(ipc.clearHistory).not.toHaveBeenCalled();
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('shows a failure when clearing history fails', async () => {
    mockBackend();
    vi.mocked(ipc.clearHistory).mockRejectedValue(new IpcError('storage', 'database is locked'));
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    fireEvent.click(await screen.findByRole('button', { name: /^Clear history$/ }));
    fireEvent.click(
      within(await screen.findByRole('dialog')).getByRole('button', { name: 'Clear history' }),
    );
    const status = await screen.findByRole('status');
    expect(status.textContent).toContain('database is locked');
    expect(status.textContent).toContain('Failed');
  });

  it('shows installation facts in settings', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('button', { name: 'Settings' }));
    expect(await screen.findByText('Pagehog 0.1.0')).toBeTruthy();
    expect(screen.getByText('lopdf (inspect)')).toBeTruthy();
  });

  it('activating a document tab calls the backend', async () => {
    mockBackend();
    render(<App />);
    fireEvent.click(await screen.findByRole('tab', { name: 'report.pdf' }));
    await act(async () => undefined);
    expect(ipc.activateSession).toHaveBeenCalledWith('s1');
  });
});
