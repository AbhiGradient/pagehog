import { useCallback, useEffect, useRef, useState } from 'react';

import { useJob } from '../../hooks/useJob';
import { ipc, toIpcError } from '../../services/ipc/client';
import { pickPdfs, pickSavePath, useFileDrop } from '../../services/files';
import type { NUpConfig } from '../../services/ipc/types';
import { useNavigationStore } from '../../state/navigation/navigationStore';
import { useOpenStore } from '../../state/open/openStore';
import { baseName } from '../../utils/path';
import {
  Button,
  Dialog,
  Dropdown,
  EmptyState,
  GlassPanel,
  IconButton,
  SegmentedControl,
  Skeleton,
  Toggle,
} from '../../ui';
import { JobStatus } from '../pages/JobStatus';
import {
  applyPreset,
  DEFAULT_FORM,
  type NUpForm,
  type OrderMode,
  type PresetId,
  toConfig,
} from './nupConfig';
import { NumberField } from './NumberField';
import './nup.css';

interface Source {
  path: string;
  password: string | null;
  pageCount: number;
}

const PRESET_OPTIONS: Array<{ value: PresetId; label: string }> = [
  { value: '2', label: '2-up' },
  { value: '4', label: '4-up' },
  { value: '6', label: '6-up' },
  { value: '8', label: '8-up' },
  { value: '9', label: '9-up' },
  { value: '16', label: '16-up' },
  { value: 'custom', label: 'Custom' },
];

export function NUpView() {
  const [source, setSource] = useState<Source | null>(null);
  const [form, setForm] = useState<NUpForm>(DEFAULT_FORM);
  const [sheets, setSheets] = useState(0);
  const [sheet, setSheet] = useState(0);
  const [previewUrl, setPreviewUrl] = useState<string | null>(null);
  const [previewError, setPreviewError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [locked, setLocked] = useState<{ path: string; retry: boolean } | null>(null);
  const [password, setPassword] = useState('');
  const [loadError, setLoadError] = useState<string | null>(null);
  const job = useJob();
  const openPaths = useOpenStore((state) => state.openPaths);
  const navigate = useNavigationStore((state) => state.navigate);
  const urlRef = useRef<string | null>(null);

  const patch = (changes: Partial<NUpForm>) => setForm((previous) => ({ ...previous, ...changes }));

  const load = useCallback(async (path: string, secret: string | null) => {
    setLoadError(null);
    try {
      const [result] = await ipc.checkFiles([{ path, password: secret }]);
      if (!result) return;
      if (result.error) {
        if (
          result.error.code === 'password_required' ||
          result.error.code === 'incorrect_password'
        ) {
          setLocked({ path, retry: result.error.code === 'incorrect_password' });
          setPassword('');
        } else {
          setLoadError(`${baseName(path)}: ${result.error.message}`);
        }
        return;
      }
      setLocked(null);
      setSource({ path, password: secret, pageCount: result.page_count });
      setSheet(0);
    } catch (raw) {
      setLoadError(toIpcError(raw).message);
    }
  }, []);

  const choose = async () => {
    const [path] = await pickPdfs(false);
    if (path) await load(path, null);
  };

  useFileDrop((paths) => void load(paths[0]!, null));

  const config: NUpConfig | string | null = source ? toConfig(form, source.pageCount) : null;
  const configKey = JSON.stringify(config);
  const running = job.state.status === 'running';

  useEffect(() => {
    if (!source || config === null || typeof config === 'string') {
      setSheets(0);
      return;
    }
    let cancelled = false;
    setLoading(true);
    const timer = window.setTimeout(async () => {
      const spec = { path: source.path, password: source.password };
      try {
        const count = await ipc.nupSheetCount(spec, config);
        if (cancelled) return;
        setSheets(count);
        const index = Math.min(sheet, Math.max(0, count - 1));
        if (index !== sheet) setSheet(index);
        const blob = await ipc.nupPreview(spec, config, index, 720);
        if (cancelled) return;
        const url = URL.createObjectURL(blob);
        if (urlRef.current) URL.revokeObjectURL(urlRef.current);
        urlRef.current = url;
        setPreviewUrl(url);
        setPreviewError(null);
      } catch (raw) {
        if (!cancelled) setPreviewError(toIpcError(raw).message);
      } finally {
        if (!cancelled) setLoading(false);
      }
    }, 250);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [source, configKey, sheet]);

  useEffect(
    () => () => {
      if (urlRef.current) URL.revokeObjectURL(urlRef.current);
    },
    [],
  );

  const run = async () => {
    if (!source || config === null || typeof config === 'string') return;
    const base = baseName(source.path).replace(/\.pdf$/i, '');
    const destination = await pickSavePath(`${base}-${form.rows * form.cols}up.pdf`);
    if (!destination) return;
    await job.run(() =>
      ipc.startNup({ path: source.path, password: source.password }, config, destination),
    );
  };

  const output = job.state.status === 'done' ? job.state.output : null;
  const resultPath = output && typeof output.path === 'string' ? output.path : null;
  const configProblem = typeof config === 'string' ? config : null;
  const problem = configProblem ?? previewError;

  return (
    <section className="view view-wide" aria-labelledby="nup-title">
      <div className="tool-head">
        <h1 id="nup-title" className="view-title">
          N-up
        </h1>
        <p className="tool-sub">
          Place several pages on each sheet. The original file is never changed.
        </p>
      </div>

      <div className="tool-actions">
        <Button icon="open" disabled={running} onClick={() => void choose()}>
          {source ? 'Choose another PDF' : 'Choose PDF'}
        </Button>
        {source ? (
          <span className="toolbar-note">
            {baseName(source.path)} · {source.pageCount} {source.pageCount === 1 ? 'page' : 'pages'}
          </span>
        ) : null}
        <div className="toolbar-spacer" />
        <Button
          variant="primary"
          icon="grid"
          disabled={!source || problem !== null || running}
          onClick={() => void run()}
        >
          Create N-up PDF
        </Button>
      </div>

      {loadError ? (
        <p className="tool-warning" role="alert">
          {loadError}
        </p>
      ) : null}

      <JobStatus
        state={job.state}
        onCancel={job.cancel}
        onDismiss={job.reset}
        doneLabel={
          typeof output?.sheets === 'number' ? `Created ${output.sheets} sheets` : 'Created'
        }
        action={
          resultPath ? (
            <Button
              size="sm"
              onClick={() => {
                void openPaths([resultPath]);
                navigate('view');
              }}
            >
              Open result
            </Button>
          ) : null
        }
      />

      {!source ? (
        <GlassPanel className="view-panel">
          <EmptyState
            icon="grid"
            title="Choose a PDF"
            description="Pick a file or drop one in this window, then set the layout and watch the preview."
            action={
              <Button variant="primary" icon="open" onClick={() => void choose()}>
                Choose PDF
              </Button>
            }
          />
        </GlassPanel>
      ) : (
        <div className="nup-layout">
          <GlassPanel className="nup-controls">
            <fieldset>
              <legend>Pages per sheet</legend>
              <SegmentedControl
                ariaLabel="Pages per sheet"
                options={PRESET_OPTIONS}
                value={form.preset}
                onChange={(preset) => setForm((previous) => applyPreset(previous, preset))}
              />
              {form.preset === 'custom' ? (
                <div className="num-row">
                  <NumberField
                    label="Rows"
                    value={form.rows}
                    min={1}
                    max={10}
                    integer
                    onChange={(rows) => patch({ rows })}
                  />
                  <NumberField
                    label="Columns"
                    value={form.cols}
                    min={1}
                    max={10}
                    integer
                    onChange={(cols) => patch({ cols })}
                  />
                </div>
              ) : null}
            </fieldset>

            <fieldset>
              <legend>Paper</legend>
              <div className="num-row">
                <Dropdown
                  ariaLabel="Paper size"
                  value={form.paper}
                  onChange={(paper) => patch({ paper })}
                  options={[
                    { value: 'a3', label: 'A3' },
                    { value: 'a4', label: 'A4' },
                    { value: 'a5', label: 'A5' },
                    { value: 'letter', label: 'Letter' },
                    { value: 'legal', label: 'Legal' },
                    { value: 'tabloid', label: 'Tabloid' },
                  ]}
                />
                <SegmentedControl
                  ariaLabel="Orientation"
                  value={form.orientation}
                  onChange={(orientation) => patch({ orientation })}
                  options={[
                    { value: 'auto', label: 'Auto' },
                    { value: 'portrait', label: 'Portrait' },
                    { value: 'landscape', label: 'Landscape' },
                  ]}
                />
              </div>
            </fieldset>

            <fieldset>
              <legend>Margins (mm)</legend>
              <div className="num-grid">
                <NumberField
                  label="Top"
                  value={form.marginTop}
                  min={0}
                  max={200}
                  step={0.5}
                  onChange={(marginTop) => patch({ marginTop })}
                />
                <NumberField
                  label="Right"
                  value={form.marginRight}
                  min={0}
                  max={200}
                  step={0.5}
                  onChange={(marginRight) => patch({ marginRight })}
                />
                <NumberField
                  label="Bottom"
                  value={form.marginBottom}
                  min={0}
                  max={200}
                  step={0.5}
                  onChange={(marginBottom) => patch({ marginBottom })}
                />
                <NumberField
                  label="Left"
                  value={form.marginLeft}
                  min={0}
                  max={200}
                  step={0.5}
                  onChange={(marginLeft) => patch({ marginLeft })}
                />
              </div>
            </fieldset>

            <fieldset>
              <legend>Spacing between pages (mm)</legend>
              <div className="num-row">
                <NumberField
                  label="Horizontal"
                  value={form.gutterX}
                  min={0}
                  max={100}
                  step={0.5}
                  onChange={(gutterX) => patch({ gutterX })}
                />
                <NumberField
                  label="Vertical"
                  value={form.gutterY}
                  min={0}
                  max={100}
                  step={0.5}
                  onChange={(gutterY) => patch({ gutterY })}
                />
              </div>
            </fieldset>

            <fieldset>
              <legend>Order</legend>
              <SegmentedControl
                ariaLabel="Fill order"
                value={form.slotOrder}
                onChange={(slotOrder) => patch({ slotOrder })}
                options={[
                  { value: 'row_major', label: 'Across, then down' },
                  { value: 'column_major', label: 'Down, then across' },
                ]}
              />
              <SegmentedControl
                ariaLabel="Reading direction"
                value={form.direction}
                onChange={(direction) => patch({ direction })}
                options={[
                  { value: 'left_to_right', label: 'Left to right' },
                  { value: 'right_to_left', label: 'Right to left' },
                ]}
              />
              <Dropdown
                ariaLabel="Page order"
                value={form.orderMode}
                onChange={(orderMode: OrderMode) => patch({ orderMode })}
                options={[
                  { value: 'sequential', label: 'Pages in order' },
                  { value: 'reverse', label: 'Pages reversed' },
                  { value: 'custom', label: 'Custom order' },
                ]}
              />
              {form.orderMode === 'custom' ? (
                <input
                  className="field"
                  aria-label="Custom page order"
                  placeholder="For example 1, 3-5, 2"
                  value={form.customOrder}
                  onChange={(event) => patch({ customOrder: event.target.value })}
                />
              ) : null}
              <Toggle
                label="Draw borders"
                description="A thin frame around each page"
                checked={form.drawBorders}
                onChange={(drawBorders) => patch({ drawBorders })}
              />
            </fieldset>
          </GlassPanel>

          <GlassPanel className="nup-preview">
            <div className="nup-preview-head">
              <span className="toolbar-note" aria-live="polite">
                {sheets > 0 ? `Sheet ${sheet + 1} of ${sheets}` : ''}
              </span>
              <div className="toolbar-group">
                <IconButton
                  icon="arrowUp"
                  label="Previous sheet"
                  disabled={sheet <= 0}
                  onClick={() => setSheet((value) => Math.max(0, value - 1))}
                />
                <IconButton
                  icon="arrowDown"
                  label="Next sheet"
                  disabled={sheet >= sheets - 1}
                  onClick={() => setSheet((value) => Math.min(sheets - 1, value + 1))}
                />
              </div>
            </div>
            <div className="nup-stage" aria-busy={loading}>
              {problem ? (
                <p className="tool-warning" role="alert">
                  {problem}
                </p>
              ) : previewUrl ? (
                <img
                  className={loading ? 'nup-img nup-img-loading' : 'nup-img'}
                  src={previewUrl}
                  alt={`Preview of sheet ${sheet + 1}`}
                />
              ) : (
                <Skeleton />
              )}
            </div>
          </GlassPanel>
        </div>
      )}

      <Dialog
        open={locked !== null}
        title="Password required"
        onClose={() => setLocked(null)}
        actions={
          <>
            <Button variant="ghost" onClick={() => setLocked(null)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              disabled={!password}
              onClick={() => locked && void load(locked.path, password)}
            >
              Unlock
            </Button>
          </>
        }
      >
        <div className="form-stack">
          <p>
            {locked?.retry ? 'That password was not correct.' : 'Enter the password for this file.'}
          </p>
          <input
            className="field"
            type="password"
            aria-label="Password"
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
        </div>
      </Dialog>
    </section>
  );
}
