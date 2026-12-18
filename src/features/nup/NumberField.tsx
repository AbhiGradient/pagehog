import { useEffect, useState } from 'react';

interface NumberFieldProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  integer?: boolean;
  unit?: string;
  onChange: (value: number) => void;
}

export function NumberField({
  label,
  value,
  min,
  max,
  step = 1,
  integer,
  unit,
  onChange,
}: NumberFieldProps) {
  const [text, setText] = useState(String(value));
  useEffect(() => {
    setText(String(value));
  }, [value]);
  const commit = (raw: string) => {
    const parsed = Number(raw);
    if (raw.trim() === '' || !Number.isFinite(parsed)) {
      setText(String(value));
      return;
    }
    const clamped = Math.min(max, Math.max(min, integer ? Math.round(parsed) : parsed));
    setText(String(clamped));
    if (clamped !== value) onChange(clamped);
  };
  return (
    <label className="num-field">
      <span>{label}</span>
      <span className="num-input">
        <input
          className="field"
          inputMode="decimal"
          type="number"
          min={min}
          max={max}
          step={step}
          value={text}
          aria-label={label}
          onChange={(event) => setText(event.target.value)}
          onBlur={(event) => commit(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter') commit(event.currentTarget.value);
          }}
        />
        {unit ? <em>{unit}</em> : null}
      </span>
    </label>
  );
}
