import { useState } from 'react';

import { StatusPanel } from '../../features/workspace/StatusPanel';
import { useAppInfo } from '../../features/workspace/useAppInfo';
import { ipc, toIpcError } from '../../services/ipc/client';
import { useSettingsStore } from '../../state/settings/settingsStore';
import {
  Button,
  Dialog,
  Dropdown,
  GlassPanel,
  SegmentedControl,
  StatusBadge,
  Toggle,
} from '../../ui';
import { type ThemePreference, useThemePreference } from '../../ui/theme/theme';

type Outcome = { kind: 'success' | 'error'; text: string } | null;

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

export function SettingsView() {
  const setSetting = useSettingsStore((state) => state.set);
  const values = useSettingsStore((state) => state.values);
  const failure = useSettingsStore((state) => state.error);
  const theme = useThemePreference();
  const { info, failure: infoFailure } = useAppInfo();
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [outcome, setOutcome] = useState<Outcome>(null);

  const clearHistory = async () => {
    setBusy(true);
    try {
      const cleared = await ipc.clearHistory();
      setOutcome({
        kind: 'success',
        text: `Cleared ${plural(cleared.recent_documents, 'recent document', 'recent documents')} and ${plural(cleared.operations, 'operation record', 'operation records')}. Your PDF files were not touched.`,
      });
    } catch (error) {
      setOutcome({ kind: 'error', text: toIpcError(error).message });
    } finally {
      setBusy(false);
      setConfirming(false);
    }
  };

  return (
    <section className="view" aria-labelledby="view-title">
      <h1 id="view-title" className="view-title">
        Settings
      </h1>

      <GlassPanel className="settings-group">
        <h2 className="group-title">Appearance</h2>
        <div className="setting-row">
          <div>
            <div className="setting-label">Theme</div>
            <div className="setting-help">System follows your Windows setting.</div>
          </div>
          <SegmentedControl<ThemePreference>
            ariaLabel="Theme"
            value={theme}
            onChange={(next) => void setSetting('theme', next)}
            options={[
              { value: 'system', label: 'System', icon: 'monitor' },
              { value: 'dark', label: 'Dark', icon: 'moon' },
              { value: 'light', label: 'Light', icon: 'sun' },
            ]}
          />
        </div>
        <Toggle
          label="Collapse sidebar"
          description="Show icons only. The sidebar also collapses automatically in narrow windows."
          checked={values.sidebar_collapsed === 'true'}
          onChange={(checked) => void setSetting('sidebar_collapsed', String(checked))}
        />
      </GlassPanel>

      <GlassPanel className="settings-group">
        <h2 className="group-title">Documents</h2>
        <div className="setting-row">
          <div>
            <div className="setting-label">Recent documents to remember</div>
            <div className="setting-help">Only file paths are stored.</div>
          </div>
          <Dropdown
            ariaLabel="Recent documents to remember"
            value={values.recent_limit ?? '10'}
            onChange={(next) => void setSetting('recent_limit', next)}
            options={[
              { value: '5', label: '5 documents' },
              { value: '10', label: '10 documents' },
              { value: '20', label: '20 documents' },
            ]}
          />
        </div>
      </GlassPanel>

      <GlassPanel className="settings-group">
        <h2 className="group-title">Privacy and data</h2>
        <p className="setting-help">
          Pagehog works offline and keeps its settings and history on this computer only. Clearing
          history never deletes your PDF files.
        </p>
        <div className="setting-row">
          <div className="setting-label">Recent documents and operation history</div>
          <Button icon="trash" onClick={() => setConfirming(true)}>
            Clear history
          </Button>
        </div>
        {outcome ? (
          <div className="outcome" role="status">
            <StatusBadge kind={outcome.kind}>
              {outcome.kind === 'success' ? 'Done' : 'Failed'}
            </StatusBadge>
            <span>{outcome.text}</span>
          </div>
        ) : null}
        {failure && failure.code !== 'ipc_unavailable' ? (
          <div className="outcome" role="alert">
            <StatusBadge kind="error">Failed</StatusBadge>
            <span>{failure.message}</span>
          </div>
        ) : null}
      </GlassPanel>

      <StatusPanel info={info} failure={infoFailure} />

      <Dialog
        open={confirming}
        title="Clear history?"
        onClose={() => setConfirming(false)}
        actions={
          <>
            <Button variant="secondary" onClick={() => setConfirming(false)}>
              Cancel
            </Button>
            <Button variant="primary" busy={busy} onClick={() => void clearHistory()}>
              Clear history
            </Button>
          </>
        }
      >
        This removes the recent documents list and the operation history. Your PDF files and your
        settings are not touched.
      </Dialog>
    </section>
  );
}
