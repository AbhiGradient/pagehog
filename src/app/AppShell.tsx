import { useEffect } from 'react';

import { AnnotateView } from '../features/annotate/AnnotateView';
import { MergerView } from '../features/merger/MergerView';
import { NUpView } from '../features/nup/NUpView';
import { OrganizerView } from '../features/organizer/OrganizerView';
import { dropSessionPages } from '../features/pages/renderCache';
import { ViewerView } from '../features/viewer/ViewerView';
import { OpenPrompt } from '../features/workspace/OpenPrompt';
import { useFileDrop } from '../services/files';
import { useDocumentStore } from '../state/document/documentStore';
import { useOpenStore } from '../state/open/openStore';
import { SessionTabs } from '../features/workspace/SessionTabs';
import { type RouteId, useNavigationStore } from '../state/navigation/navigationStore';
import { useSettingsStore } from '../state/settings/settingsStore';
import { useWorkspaceStore } from '../state/workspace/workspaceStore';
import { IconButton, Tooltip } from '../ui';
import { type ThemePreference, useMediaQuery, useThemePreference } from '../ui/theme/theme';
import { Sidebar } from './Sidebar';
import { HomeView } from './views/HomeView';
import { SettingsView } from './views/SettingsView';

const NEXT_THEME: Record<ThemePreference, ThemePreference> = {
  system: 'dark',
  dark: 'light',
  light: 'system',
};

const THEME_ICON = { system: 'monitor', dark: 'moon', light: 'sun' } as const;

function View({ route }: { route: RouteId }) {
  if (route === 'home') return <HomeView />;
  if (route === 'settings') return <SettingsView />;
  if (route === 'view') return <ViewerView />;
  if (route === 'organize') return <OrganizerView />;
  if (route === 'annotate') return <AnnotateView />;
  if (route === 'merge') return <MergerView />;
  return <NUpView />;
}

export function AppShell() {
  const route = useNavigationStore((state) => state.route);
  const sessions = useWorkspaceStore((state) => state.sessions);
  const activate = useWorkspaceStore((state) => state.activate);
  const close = useWorkspaceStore((state) => state.close);
  const settings = useSettingsStore((state) => state.values);
  const setSetting = useSettingsStore((state) => state.set);
  const preference = useThemePreference();
  const openPaths = useOpenStore((state) => state.openPaths);
  const documents = useDocumentStore((state) => state.documents);
  const forget = useDocumentStore((state) => state.forget);
  const ownsDrop = route !== 'merge' && route !== 'nup';
  useFileDrop((paths) => void openPaths(paths), ownsDrop);

  useEffect(() => {
    const open = new Set(sessions.map((session) => session.id));
    for (const id of Object.keys(documents)) {
      if (!open.has(id)) {
        forget(id);
        dropSessionPages(id);
      }
    }
  }, [sessions, documents, forget]);

  const narrow = useMediaQuery('(max-width: 1100px)');
  const collapsed = narrow || settings.sidebar_collapsed === 'true';

  return (
    <div className="app">
      <Sidebar
        collapsed={collapsed}
        onToggle={() =>
          void setSetting('sidebar_collapsed', String(!(settings.sidebar_collapsed === 'true')))
        }
      />
      <div className="main">
        <header className="topbar">
          <nav className="topbar-tabs" aria-label="Documents">
            <SessionTabs
              sessions={sessions}
              onActivate={(id) => void activate(id)}
              onClose={(id) => void close(id)}
            />
          </nav>
          <Tooltip label={`Theme: ${preference}. Click to change.`}>
            <IconButton
              icon={THEME_ICON[preference]}
              label={`Theme: ${preference}`}
              onClick={() => void setSetting('theme', NEXT_THEME[preference])}
            />
          </Tooltip>
        </header>
        <main className="content">
          <View route={route} />
        </main>
      </div>
      <OpenPrompt />
    </div>
  );
}
