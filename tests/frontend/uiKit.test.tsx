import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import {
  Button,
  Dialog,
  Dropdown,
  EmptyState,
  IconButton,
  ProgressBar,
  ProgressRing,
  SegmentedControl,
  Skeleton,
  StatusBadge,
  Toggle,
  Tooltip,
} from '../../src/ui';

afterEach(cleanup);

describe('Button', () => {
  it('renders variants and forwards clicks', () => {
    const onClick = vi.fn();
    render(
      <Button variant="primary" onClick={onClick}>
        Save
      </Button>,
    );
    const button = screen.getByRole('button', { name: 'Save' });
    expect(button.className).toContain('btn-primary');
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledOnce();
  });

  it('is disabled and marked busy while working', () => {
    const onClick = vi.fn();
    render(
      <Button busy onClick={onClick}>
        Working
      </Button>,
    );
    const button = screen.getByRole('button', { name: 'Working' }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.getAttribute('aria-busy')).toBe('true');
    fireEvent.click(button);
    expect(onClick).not.toHaveBeenCalled();
  });

  it('icon buttons expose their label to assistive technology', () => {
    render(<IconButton icon="close" label="Close panel" />);
    expect(screen.getByRole('button', { name: 'Close panel' })).toBeTruthy();
  });
});

describe('SegmentedControl', () => {
  function Harness() {
    const [value, setValue] = useState<'a' | 'b' | 'c'>('a');
    return (
      <SegmentedControl
        ariaLabel="Mode"
        value={value}
        onChange={setValue}
        options={[
          { value: 'a', label: 'Alpha' },
          { value: 'b', label: 'Beta' },
          { value: 'c', label: 'Gamma' },
        ]}
      />
    );
  }

  it('uses radio semantics with a roving tab stop', () => {
    render(<Harness />);
    expect(screen.getByRole('radiogroup', { name: 'Mode' })).toBeTruthy();
    expect(screen.getByRole('radio', { name: 'Alpha' }).getAttribute('aria-checked')).toBe('true');
    expect(screen.getByRole('radio', { name: 'Alpha' }).getAttribute('tabindex')).toBe('0');
    expect(screen.getByRole('radio', { name: 'Beta' }).getAttribute('tabindex')).toBe('-1');
  });

  it('moves selection with arrow keys and wraps around', () => {
    render(<Harness />);
    fireEvent.keyDown(screen.getByRole('radio', { name: 'Alpha' }), { key: 'ArrowRight' });
    expect(screen.getByRole('radio', { name: 'Beta' }).getAttribute('aria-checked')).toBe('true');
    fireEvent.keyDown(screen.getByRole('radio', { name: 'Beta' }), { key: 'End' });
    expect(screen.getByRole('radio', { name: 'Gamma' }).getAttribute('aria-checked')).toBe('true');
    fireEvent.keyDown(screen.getByRole('radio', { name: 'Gamma' }), { key: 'ArrowRight' });
    expect(screen.getByRole('radio', { name: 'Alpha' }).getAttribute('aria-checked')).toBe('true');
  });
});

describe('Toggle', () => {
  it('is a switch that reports the next state', () => {
    const onChange = vi.fn();
    render(<Toggle label="Compact" checked={false} onChange={onChange} />);
    const toggle = screen.getByRole('switch', { name: /Compact/ });
    expect(toggle.getAttribute('aria-checked')).toBe('false');
    fireEvent.click(toggle);
    expect(onChange).toHaveBeenCalledWith(true);
  });
});

describe('Dropdown', () => {
  function Harness({ onChange }: { onChange?: (value: string) => void }) {
    const [value, setValue] = useState('10');
    return (
      <div>
        <Dropdown
          ariaLabel="Count"
          value={value}
          onChange={(next) => {
            setValue(next);
            onChange?.(next);
          }}
          options={[
            { value: '5', label: '5 documents' },
            { value: '10', label: '10 documents' },
            { value: '20', label: '20 documents' },
          ]}
        />
        <button type="button">outside</button>
      </div>
    );
  }

  it('opens with the keyboard, navigates, selects with Enter and closes', () => {
    const onChange = vi.fn();
    render(<Harness onChange={onChange} />);
    const trigger = screen.getByRole('combobox', { name: 'Count' });
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
    fireEvent.keyDown(trigger, { key: 'ArrowDown' });
    expect(trigger.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getAllByRole('option')).toHaveLength(3);
    fireEvent.keyDown(trigger, { key: 'ArrowDown' });
    fireEvent.keyDown(trigger, { key: 'Enter' });
    expect(onChange).toHaveBeenCalledWith('20');
    expect(screen.queryByRole('listbox')).toBeNull();
    expect(trigger.textContent).toContain('20 documents');
  });

  it('marks the current value and closes on Escape without changing it', () => {
    const onChange = vi.fn();
    render(<Harness onChange={onChange} />);
    const trigger = screen.getByRole('combobox', { name: 'Count' });
    fireEvent.click(trigger);
    expect(screen.getByRole('option', { name: /10 documents/ }).getAttribute('aria-selected')).toBe(
      'true',
    );
    fireEvent.keyDown(trigger, { key: 'Escape' });
    expect(screen.queryByRole('listbox')).toBeNull();
    expect(onChange).not.toHaveBeenCalled();
  });

  it('closes when the user clicks elsewhere and renders the list outside its container', () => {
    const { container } = render(<Harness />);
    fireEvent.click(screen.getByRole('combobox', { name: 'Count' }));
    const list = screen.getByRole('listbox');
    expect(container.contains(list)).toBe(false);
    fireEvent.mouseDown(screen.getByText('outside'));
    expect(screen.queryByRole('listbox')).toBeNull();
  });

  it('selects an option with the mouse', () => {
    const onChange = vi.fn();
    render(<Harness onChange={onChange} />);
    fireEvent.click(screen.getByRole('combobox', { name: 'Count' }));
    fireEvent.click(screen.getByRole('option', { name: /5 documents/ }));
    expect(onChange).toHaveBeenCalledWith('5');
  });
});

describe('Dialog', () => {
  function Harness({ onClose }: { onClose: () => void }) {
    return (
      <div>
        <button type="button">opener</button>
        <Dialog
          open
          title="Confirm"
          onClose={onClose}
          actions={
            <>
              <button type="button">Cancel</button>
              <button type="button">Confirm</button>
            </>
          }
        >
          Body text
        </Dialog>
      </div>
    );
  }

  it('is a labelled modal dialog that takes focus', () => {
    render(<Harness onClose={vi.fn()} />);
    const dialog = screen.getByRole('dialog', { name: 'Confirm' });
    expect(dialog.getAttribute('aria-modal')).toBe('true');
    expect(dialog.contains(document.activeElement)).toBe(true);
  });

  it('closes on Escape and on scrim click but not on clicks inside', () => {
    const onClose = vi.fn();
    render(<Harness onClose={onClose} />);
    const dialog = screen.getByRole('dialog');
    fireEvent.mouseDown(dialog);
    expect(onClose).not.toHaveBeenCalled();
    fireEvent.keyDown(dialog, { key: 'Escape' });
    expect(onClose).toHaveBeenCalledTimes(1);
    fireEvent.mouseDown(dialog.parentElement as HTMLElement);
    expect(onClose).toHaveBeenCalledTimes(2);
  });

  it('keeps Tab focus inside the dialog in both directions', () => {
    render(<Harness onClose={vi.fn()} />);
    const dialog = screen.getByRole('dialog');
    const confirm = screen.getByRole('button', { name: 'Confirm' });
    const closeButton = screen.getByRole('button', { name: 'Close dialog' });
    confirm.focus();
    fireEvent.keyDown(dialog, { key: 'Tab' });
    expect(document.activeElement).toBe(closeButton);
    closeButton.focus();
    fireEvent.keyDown(dialog, { key: 'Tab', shiftKey: true });
    expect(document.activeElement).toBe(confirm);
  });

  it('returns focus to the element that opened it', () => {
    function Opener() {
      const [open, setOpen] = useState(false);
      return (
        <div>
          <button type="button" onClick={() => setOpen(true)}>
            open it
          </button>
          <Dialog open={open} title="T" onClose={() => setOpen(false)}>
            x
          </Dialog>
        </div>
      );
    }
    render(<Opener />);
    const opener = screen.getByRole('button', { name: 'open it' });
    opener.focus();
    fireEvent.click(opener);
    expect(screen.getByRole('dialog')).toBeTruthy();
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(document.activeElement).toBe(opener);
  });
});

describe('Tooltip', () => {
  it('describes its trigger and can be dismissed with Escape', () => {
    render(
      <Tooltip label="Change theme">
        <button type="button">trigger</button>
      </Tooltip>,
    );
    const trigger = screen.getByRole('button', { name: 'trigger' });
    const tip = screen.getByRole('tooltip');
    expect(trigger.getAttribute('aria-describedby')).toBe(tip.id);
    expect(tip.textContent).toBe('Change theme');
    fireEvent.keyDown(trigger, { key: 'Escape' });
    expect(trigger.closest('.tooltip-host')?.getAttribute('data-dismissed')).toBe('true');
  });
});

describe('Progress, skeleton, badge, empty state', () => {
  it('determinate progress reports its value and clamps out-of-range input', () => {
    const { rerender } = render(<ProgressBar label="Merging" value={0.42} />);
    expect(screen.getByRole('progressbar', { name: 'Merging' }).getAttribute('aria-valuenow')).toBe(
      '42',
    );
    rerender(<ProgressBar label="Merging" value={7} />);
    expect(screen.getByRole('progressbar').getAttribute('aria-valuenow')).toBe('100');
    rerender(<ProgressBar label="Merging" value={-1} />);
    expect(screen.getByRole('progressbar').getAttribute('aria-valuenow')).toBe('0');
  });

  it('indeterminate progress has no value and is flagged', () => {
    render(<ProgressBar label="Opening" />);
    const bar = screen.getByRole('progressbar');
    expect(bar.getAttribute('aria-valuenow')).toBeNull();
    expect(bar.getAttribute('data-indeterminate')).toBe('true');
  });

  it('progress ring exposes the same semantics', () => {
    render(<ProgressRing label="Rendering" value={0.5} />);
    expect(
      screen.getByRole('progressbar', { name: 'Rendering' }).getAttribute('aria-valuenow'),
    ).toBe('50');
  });

  it('skeletons are hidden from assistive technology', () => {
    const { container } = render(<Skeleton />);
    expect(container.firstElementChild?.getAttribute('aria-hidden')).toBe('true');
  });

  it('status badges carry meaning in text and shape, never colour alone', () => {
    const { container } = render(
      <div>
        <StatusBadge kind="success">Done</StatusBadge>
        <StatusBadge kind="error">Failed</StatusBadge>
        <StatusBadge kind="warning">Check</StatusBadge>
        <StatusBadge kind="busy">Working</StatusBadge>
      </div>,
    );
    expect(screen.getByText('Done')).toBeTruthy();
    expect(screen.getByText('Failed')).toBeTruthy();
    const badges = Array.from(container.querySelectorAll('.badge'));
    expect(badges.map((badge) => badge.getAttribute('data-kind'))).toEqual([
      'success',
      'error',
      'warning',
      'busy',
    ]);
    expect(container.querySelectorAll('svg')).toHaveLength(3);
    expect(container.querySelectorAll('.badge-dot')).toHaveLength(1);
  });

  it('empty states show title, description and an action', () => {
    render(
      <EmptyState
        icon="file"
        title="Nothing here"
        description="Add a file."
        action={<Button>Add</Button>}
      />,
    );
    expect(screen.getByRole('heading', { name: 'Nothing here' })).toBeTruthy();
    expect(screen.getByText('Add a file.')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Add' })).toBeTruthy();
  });
});
