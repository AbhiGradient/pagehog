import { useEffect } from 'react';

import { useSettingsStore } from '../state/settings/settingsStore';
import { useWorkspaceStore } from '../state/workspace/workspaceStore';
import { useThemeEffect } from '../ui/theme/theme';
import { AppShell } from './AppShell';

export function App() {
  const loadSettings = useSettingsStore((state) => state.load);
  const refreshSessions = useWorkspaceStore((state) => state.refresh);
  useThemeEffect();

  useEffect(() => {
    void loadSettings();
    void refreshSessions();
  }, [loadSettings, refreshSessions]);

  return <AppShell />;
}
