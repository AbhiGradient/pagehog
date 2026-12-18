import { cx } from './cx';

interface SkeletonProps {
  variant?: 'line' | 'block';
  className?: string;
}

export function Skeleton({ variant = 'line', className }: SkeletonProps) {
  return <div className={cx('skeleton', `skeleton-${variant}`, className)} aria-hidden="true" />;
}
