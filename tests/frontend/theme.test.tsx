import { act, cleanup, render } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';

import { DEFAULT_SETTINGS, useSettingsStore } from '../../src/state/settings/settingsStore';
import {
  applyTheme,
  isThemePreference,
  resolveTheme,
  useThemeEffect,
} from '../../src/ui/theme/theme';

function Probe({ onResolved }: { onResolved: (value: string) => void }) {
  onResolved(useThemeEffect());
  return null;
}

describe('theme engine', () => {
  beforeEach(() => {
    document.documentElement.removeAttribute('data-theme');
    useSettingsStore.setState({ values: DEFAULT_SETTINGS });
  });
  afterEach(cleanup);

  it('resolves the preference against the system setting', () => {
    expect(resolveTheme('system', true)).toBe('dark');
    expect(resolveTheme('system', false)).toBe('light');
    expect(resolveTheme('dark', false)).toBe('dark');
    expect(resolveTheme('light', true)).toBe('light');
  });

  it('validates stored preference strings', () => {
    expect(isThemePreference('dark')).toBe(true);
    expect(isThemePreference('purple')).toBe(false);
  });

  it('system preference leaves the attribute off so the OS decides, explicit choices set it', () => {
    applyTheme('dark');
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
    applyTheme('light');
    expect(document.documentElement.getAttribute('data-theme')).toBe('light');
    applyTheme('system');
    expect(document.documentElement.hasAttribute('data-theme')).toBe(false);
  });

  it('follows the stored preference as it changes', () => {
    let resolved = '';
    render(<Probe onResolved={(value) => (resolved = value)} />);
    expect(document.documentElement.hasAttribute('data-theme')).toBe(false);
    act(() => useSettingsStore.setState({ values: { ...DEFAULT_SETTINGS, theme: 'light' } }));
    expect(document.documentElement.getAttribute('data-theme')).toBe('light');
    expect(resolved).toBe('light');
    act(() => useSettingsStore.setState({ values: { ...DEFAULT_SETTINGS, theme: 'dark' } }));
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
    expect(resolved).toBe('dark');
  });

  it('ignores a corrupted stored value and falls back to the system theme', () => {
    render(<Probe onResolved={() => undefined} />);
    act(() => useSettingsStore.setState({ values: { ...DEFAULT_SETTINGS, theme: 'neon' } }));
    expect(document.documentElement.hasAttribute('data-theme')).toBe(false);
  });
});
