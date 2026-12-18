import type { AppInfo } from '../../services/ipc/types';

interface StatusPanelProps {
  info: AppInfo | null;
  failure: string | null;
}

export function StatusPanel({ info, failure }: StatusPanelProps) {
  if (failure) {
    return (
      <section className="glass settings-group" aria-live="polite">
        <h2 className="group-title">Backend unavailable</h2>
        <p className="muted">{failure}</p>
        <p className="muted">Run Pagehog through the desktop shell, not a plain browser.</p>
      </section>
    );
  }
  if (!info) {
    return (
      <section className="glass settings-group" aria-busy="true">
        <h2 className="group-title">Starting</h2>
      </section>
    );
  }
  return (
    <section className="glass settings-group" aria-live="polite">
      <h2 className="group-title">
        {info.name} {info.version}
      </h2>
      <dl className="facts">
        <dt>Data</dt>
        <dd>{info.data_dir}</dd>
        <dt>Logs</dt>
        <dd>{info.log_dir}</dd>
        <dt>Database schema</dt>
        <dd>{info.schema_version}</dd>
        <dt>PDF engines</dt>
        <dd>
          {info.engines
            .map((engine) => {
              const supported = Object.entries(engine.capabilities)
                .filter(([, support]) => support !== 'none')
                .map(([operation]) => operation);
              return `${engine.id} (${supported.join(', ') || 'none'})`;
            })
            .join('; ')}
        </dd>
      </dl>
    </section>
  );
}
