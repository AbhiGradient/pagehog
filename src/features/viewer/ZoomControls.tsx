import { IconButton } from '../../ui';
import { CSS_PIXELS_PER_POINT } from '../../utils/units';
import { nextZoom, type ZoomMode } from './layout';

interface ZoomControlsProps {
  mode: ZoomMode;
  scale: number;
  onChange: (mode: ZoomMode) => void;
}

export function stepZoomMode(scale: number, direction: 1 | -1): ZoomMode {
  return { kind: 'custom', zoom: nextZoom(scale / CSS_PIXELS_PER_POINT, direction) };
}

export function ZoomControls({ mode, scale, onChange }: ZoomControlsProps) {
  const percent = Math.round((scale / CSS_PIXELS_PER_POINT) * 100);
  return (
    <div className="toolbar-group" role="group" aria-label="Zoom">
      <IconButton
        icon="zoomOut"
        label="Zoom out"
        onClick={() => onChange(stepZoomMode(scale, -1))}
      />
      <span className="zoom-value" aria-live="polite">
        {percent}%
      </span>
      <IconButton icon="zoomIn" label="Zoom in" onClick={() => onChange(stepZoomMode(scale, 1))} />
      <IconButton
        icon="fitWidth"
        label="Fit width"
        aria-pressed={mode.kind === 'fit-width'}
        onClick={() => onChange({ kind: 'fit-width' })}
      />
      <IconButton
        icon="fitPage"
        label="Fit page"
        aria-pressed={mode.kind === 'fit-page'}
        onClick={() => onChange({ kind: 'fit-page' })}
      />
    </div>
  );
}
