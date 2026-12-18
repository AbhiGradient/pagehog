import type { HTMLAttributes } from 'react';

import { cx } from './cx';

interface GlassPanelProps extends HTMLAttributes<HTMLDivElement> {
  level?: 1 | 2;
}

export function GlassPanel({ level = 1, className, ...rest }: GlassPanelProps) {
  return <div className={cx('glass', `glass-${level}`, className)} {...rest} />;
}
