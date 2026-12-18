import { useEffect, useState } from 'react';

import { ipc, toIpcError } from '../../services/ipc/client';
import type { RecentDocument } from '../../services/ipc/types';
import { pickPdfs } from '../../services/files';
import { useOpenStore } from '../../state/open/openStore';
import { TOOL_ROUTES, useNavigationStore } from '../../state/navigation/navigationStore';
import { useSettingsStore } from '../../state/settings/settingsStore';
import { baseName } from '../../utils/path';
import { Button, EmptyState, GlassPanel, Icon, Skeleton } from '../../ui';

type RecentState =
  | { status: 'loading' }
  | { status: 'ready'; items: RecentDocument[] }
  | { status: 'failed'; message: string };

export function HomeView() {
  const navigate = useNavigationStore((state) => state.navigate);
  const openPaths = useOpenStore((state) => state.openPaths);
  const recentLimit = useSettingsStore((state) => state.values.recent_limit);
  const [recent, setRecent] = useState<RecentState>({ status: 'loading' });

  useEffect(() => {
    let cancelled = false;
    ipc
      .listRecentDocuments()
      .then((items) => !cancelled && setRecent({ status: 'ready', items }))
      .catch(
        (error: unknown) =>
          !cancelled && setRecent({ status: 'failed', message: toIpcError(error).message }),
      );
    return () => {
      cancelled = true;
    };
  }, [recentLimit]);

  return (
    <section className="view" aria-labelledby="view-title">
      <div className="hero">
        <h1 id="view-title" className="hero-title">
          Your PDFs, handled on this computer.
        </h1>
        <p className="hero-sub">Nothing is uploaded. Nothing leaves this machine.</p>
        <div className="hero-actions">
          <Button
            variant="primary"
            icon="open"
            onClick={() => void pickPdfs(true).then((paths) => openPaths(paths))}
          >
            Open PDF
          </Button>
        </div>
      </div>

      <h2 className="section-title">Tools</h2>
      <div className="tool-grid">
        {TOOL_ROUTES.map((tool) => (
          <button
            key={tool.id}
            type="button"
            className="tool-card glass"
            onClick={() => navigate(tool.id)}
          >
            <span className="tool-card-icon">
              <Icon name={tool.icon} size={24} />
            </span>
            <span className="tool-card-name">{tool.label}</span>
            <span className="tool-card-text">{tool.description}</span>
          </button>
        ))}
      </div>

      <h2 className="section-title">Recent documents</h2>
      <GlassPanel className="view-panel">
        {recent.status === 'loading' ? (
          <div className="recent-skeleton" aria-busy="true">
            <Skeleton />
            <Skeleton />
            <Skeleton />
          </div>
        ) : null}
        {recent.status === 'failed' ? (
          <EmptyState
            icon="alert"
            title="Recent documents unavailable"
            description={recent.message}
          />
        ) : null}
        {recent.status === 'ready' && recent.items.length === 0 ? (
          <EmptyState
            icon="file"
            title="No recent documents"
            description="Documents you open will appear here. Only their paths are remembered, never their contents."
          />
        ) : null}
        {recent.status === 'ready' && recent.items.length > 0 ? (
          <ul className="recent-list">
            {recent.items.map((item) => (
              <li key={item.path}>
                <button
                  type="button"
                  className="recent-item recent-button"
                  onClick={() => void openPaths([item.path])}
                >
                  <Icon name="file" />
                  <span className="recent-name">{baseName(item.path)}</span>
                  <span className="recent-path">{item.path}</span>
                  <span className="recent-pages">{item.page_count} pages</span>
                </button>
              </li>
            ))}
          </ul>
        ) : null}
      </GlassPanel>
    </section>
  );
}
