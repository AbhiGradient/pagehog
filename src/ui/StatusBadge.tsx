import { cx } from './cx';
import { Icon, type IconName } from './icons';

export type StatusKind = 'success' | 'error' | 'warning' | 'busy' | 'neutral';

const ICONS: Record<StatusKind, IconName | null> = {
  success: 'check',
  error: 'warning',
  warning: 'alert',
  busy: null,
  neutral: null,
};

interface StatusBadgeProps {
  kind: StatusKind;
  children: string;
}

export function StatusBadge({ kind, children }: StatusBadgeProps) {
  const icon = ICONS[kind];
  return (
    <span className={cx('badge', `badge-${kind}`)} data-kind={kind}>
      {icon ? <Icon name={icon} size={14} /> : null}
      {kind === 'busy' ? <span className="badge-dot" aria-hidden="true" /> : null}
      {children}
    </span>
  );
}
