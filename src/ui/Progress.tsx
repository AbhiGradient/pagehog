interface ProgressProps {
  label: string;
  value?: number;
}

function clamp(value: number): number {
  return Math.min(1, Math.max(0, value));
}

export function ProgressBar({ label, value }: ProgressProps) {
  const determinate = value !== undefined;
  const fraction = determinate ? clamp(value) : 0;
  return (
    <div
      className="progress"
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={determinate ? Math.round(fraction * 100) : undefined}
      data-indeterminate={!determinate}
    >
      <div
        className="progress-fill"
        style={determinate ? { transform: `scaleX(${fraction})` } : undefined}
      />
    </div>
  );
}

export function ProgressRing({ label, value }: ProgressProps) {
  const determinate = value !== undefined;
  const fraction = determinate ? clamp(value) : 0.28;
  const radius = 15;
  const circumference = 2 * Math.PI * radius;
  return (
    <svg
      className="ring"
      width="36"
      height="36"
      viewBox="0 0 36 36"
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={determinate ? Math.round(fraction * 100) : undefined}
      data-indeterminate={!determinate}
    >
      <circle className="ring-track" cx="18" cy="18" r={radius} fill="none" strokeWidth="3" />
      <circle
        className="ring-fill"
        cx="18"
        cy="18"
        r={radius}
        fill="none"
        strokeWidth="3"
        strokeLinecap="round"
        strokeDasharray={`${circumference * fraction} ${circumference}`}
        transform="rotate(-90 18 18)"
      />
    </svg>
  );
}
