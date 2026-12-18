import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import { SessionTabs } from '../../src/features/workspace/SessionTabs';
import type { SessionSummary } from '../../src/services/ipc/types';

afterEach(cleanup);

const history = {
  can_undo: false,
  can_redo: false,
  undo_label: null,
  redo_label: null,
  dirty: false,
};
const sessions: SessionSummary[] = [
  { id: '1', name: 'a.pdf', path: '/a.pdf', page_count: 2, active: true, history },
  {
    id: '2',
    name: 'b.pdf',
    path: '/b.pdf',
    page_count: 5,
    active: false,
    history: { ...history, dirty: true },
  },
];

describe('SessionTabs', () => {
  it('shows an empty state when no document is open', () => {
    render(<SessionTabs sessions={[]} onActivate={vi.fn()} onClose={vi.fn()} />);
    expect(screen.getByText('No documents open')).toBeTruthy();
  });

  it('marks the active tab and flags unsaved documents with text, not colour', () => {
    render(<SessionTabs sessions={sessions} onActivate={vi.fn()} onClose={vi.fn()} />);
    expect(screen.getByRole('tab', { name: 'a.pdf' }).getAttribute('aria-selected')).toBe('true');
    expect(screen.getByRole('tab', { name: /b\.pdf/ }).getAttribute('aria-selected')).toBe('false');
    expect(screen.getByLabelText('Unsaved changes')).toBeTruthy();
  });

  it('activates and closes sessions by id', () => {
    const onActivate = vi.fn();
    const onClose = vi.fn();
    render(<SessionTabs sessions={sessions} onActivate={onActivate} onClose={onClose} />);
    fireEvent.click(screen.getByRole('tab', { name: /b\.pdf/ }));
    fireEvent.click(screen.getByLabelText('Close a.pdf'));
    expect(onActivate).toHaveBeenCalledWith('2');
    expect(onClose).toHaveBeenCalledWith('1');
  });
});
