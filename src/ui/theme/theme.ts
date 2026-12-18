import { useEffect, useState } from 'react';

import { useSettingsStore } from '../../state/settings/settingsStore';

export type ThemePreference = 'system' | 'dark' | 'light';
export type ResolvedTheme = 'dark' | 'light';

export function isThemePreference(value: string): value is ThemePreference {
  return value === 'system' || value === 'dark' || value === 'light';
}

export function resolveTheme(
  preference: ThemePreference,
  systemPrefersDark: boolean,
): ResolvedTheme {
  if (preference === 'system') return systemPrefersDark ? 'dark' : 'light';
  return preference;
}

export function applyTheme(
  preference: ThemePreference,
  root: HTMLElement = document.documentElement,
) {
  if (preference === 'system') root.removeAttribute('data-theme');
  else root.setAttribute('data-theme', preference);
}

export function useMediaQuery(query: string): boolean {
  const read = () => typeof window.matchMedia === 'function' && window.matchMedia(query).matches;
  const [matches, setMatches] = useState(read);
  useEffect(() => {
    if (typeof window.matchMedia !== 'function') return;
    const list = window.matchMedia(query);
    const update = () => setMatches(list.matches);
    update();
    list.addEventListener('change', update);
    return () => list.removeEventListener('change', update);
  }, [query]);
  return matches;
}

export function useThemePreference(): ThemePreference {
  const value = useSettingsStore((state) => state.values.theme);
  return value && isThemePreference(value) ? value : 'system';
}

export function useThemeEffect(): ResolvedTheme {
  const preference = useThemePreference();
  const systemDark = useMediaQuery('(prefers-color-scheme: dark)');
  useEffect(() => applyTheme(preference), [preference]);
  return resolveTheme(preference, systemDark);
}
