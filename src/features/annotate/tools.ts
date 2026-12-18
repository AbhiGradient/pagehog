import type { IconName } from '../../ui';

export type ToolId =
  'select' | 'pen' | 'highlight' | 'eraser' | 'line' | 'arrow' | 'rectangle' | 'ellipse' | 'text';

export interface ToolInfo {
  id: ToolId;
  label: string;
  icon: IconName;
}

export const TOOLS: ToolInfo[] = [
  { id: 'select', label: 'Select and move', icon: 'cursor' },
  { id: 'pen', label: 'Pen', icon: 'pen' },
  { id: 'highlight', label: 'Highlighter', icon: 'highlighter' },
  { id: 'eraser', label: 'Eraser', icon: 'eraser' },
  { id: 'line', label: 'Line', icon: 'line' },
  { id: 'arrow', label: 'Arrow', icon: 'arrow' },
  { id: 'rectangle', label: 'Rectangle', icon: 'square' },
  { id: 'ellipse', label: 'Circle', icon: 'circle' },
  { id: 'text', label: 'Text', icon: 'text' },
];

export interface ToolStyle {
  width: number;
  opacity: number;
}

export const DEFAULT_STYLES: Record<ToolId, ToolStyle> = {
  select: { width: 2, opacity: 1 },
  pen: { width: 2, opacity: 1 },
  highlight: { width: 0, opacity: 0.3 },
  eraser: { width: 2, opacity: 1 },
  line: { width: 2, opacity: 1 },
  arrow: { width: 2, opacity: 1 },
  rectangle: { width: 2, opacity: 1 },
  ellipse: { width: 2, opacity: 1 },
  text: { width: 0, opacity: 1 },
};
