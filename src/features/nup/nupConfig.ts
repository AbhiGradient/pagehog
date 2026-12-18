import type { NUpConfig, PageOrder } from '../../services/ipc/types';
import { parsePageSequence } from '../../utils/pageRanges';
import { mmToPoints } from '../../utils/units';

export type PresetId = '2' | '4' | '6' | '8' | '9' | '16' | 'custom';
export type OrderMode = 'sequential' | 'reverse' | 'custom';

export const PRESETS: Record<Exclude<PresetId, 'custom'>, { rows: number; cols: number }> = {
  '2': { rows: 1, cols: 2 },
  '4': { rows: 2, cols: 2 },
  '6': { rows: 2, cols: 3 },
  '8': { rows: 2, cols: 4 },
  '9': { rows: 3, cols: 3 },
  '16': { rows: 4, cols: 4 },
};

export interface NUpForm {
  preset: PresetId;
  rows: number;
  cols: number;
  paper: NUpConfig['paper'];
  orientation: NUpConfig['orientation'];
  marginTop: number;
  marginRight: number;
  marginBottom: number;
  marginLeft: number;
  gutterX: number;
  gutterY: number;
  slotOrder: NUpConfig['slot_order'];
  direction: NUpConfig['direction'];
  orderMode: OrderMode;
  customOrder: string;
  drawBorders: boolean;
}

export const DEFAULT_FORM: NUpForm = {
  preset: '2',
  rows: 1,
  cols: 2,
  paper: 'a4',
  orientation: 'auto',
  marginTop: 10,
  marginRight: 10,
  marginBottom: 10,
  marginLeft: 10,
  gutterX: 5,
  gutterY: 5,
  slotOrder: 'row_major',
  direction: 'left_to_right',
  orderMode: 'sequential',
  customOrder: '',
  drawBorders: false,
};

export function applyPreset(form: NUpForm, preset: PresetId): NUpForm {
  if (preset === 'custom') return { ...form, preset };
  return { ...form, preset, ...PRESETS[preset] };
}

export function toConfig(form: NUpForm, pageCount: number): NUpConfig | string {
  let pageOrder: PageOrder = { kind: 'sequential' };
  if (form.orderMode === 'reverse') pageOrder = { kind: 'reverse' };
  if (form.orderMode === 'custom') {
    const parsed = parsePageSequence(form.customOrder, pageCount);
    if (typeof parsed === 'string') return parsed;
    pageOrder = { kind: 'custom', pages: parsed };
  }
  const numbers = [
    form.marginTop,
    form.marginRight,
    form.marginBottom,
    form.marginLeft,
    form.gutterX,
    form.gutterY,
  ];
  if (numbers.some((value) => !Number.isFinite(value) || value < 0)) {
    return 'Margins and spacing must be zero or more.';
  }
  return {
    rows: form.rows,
    cols: form.cols,
    paper: form.paper,
    orientation: form.orientation,
    margin_top: mmToPoints(form.marginTop),
    margin_right: mmToPoints(form.marginRight),
    margin_bottom: mmToPoints(form.marginBottom),
    margin_left: mmToPoints(form.marginLeft),
    gutter_x: mmToPoints(form.gutterX),
    gutter_y: mmToPoints(form.gutterY),
    slot_order: form.slotOrder,
    direction: form.direction,
    page_order: pageOrder,
    draw_borders: form.drawBorders,
  };
}
