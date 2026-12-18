export type SessionId = string;

export interface ErrorDto {
  code: string;
  message: string;
}

export interface HistoryState {
  can_undo: boolean;
  can_redo: boolean;
  undo_label: string | null;
  redo_label: string | null;
  dirty: boolean;
}

export interface SessionSummary {
  id: SessionId;
  name: string;
  path: string;
  page_count: number;
  active: boolean;
  history: HistoryState;
}

export type Support = 'none' | 'partial' | 'full';

export interface BackendDescription {
  id: string;
  capabilities: Record<string, Support>;
}

export interface AppInfo {
  name: string;
  version: string;
  data_dir: string;
  log_dir: string;
  schema_version: number;
  engines: BackendDescription[];
}

export type Settings = Record<string, string>;

export interface RecentDocument {
  path: string;
  last_opened: number;
  page_count: number;
}

export interface ClearedHistory {
  recent_documents: number;
  operations: number;
}

export type Rect = [number, number, number, number];
export type Point = [number, number];

export interface PageView {
  id: number;
  source: number;
  page: number;
  rotation: number;
  width_pt: number;
  height_pt: number;
}

export type AnnotationColor = 'black' | 'white';

export type AnnotationKind =
  | { type: 'ink'; strokes: Point[][] }
  | { type: 'highlight'; rect: Rect }
  | { type: 'line'; from: Point; to: Point }
  | { type: 'arrow'; from: Point; to: Point }
  | { type: 'rectangle'; rect: Rect }
  | { type: 'ellipse'; rect: Rect }
  | { type: 'text'; rect: Rect; text: string; font_size: number };

export interface Annotation {
  id: number;
  page: number;
  kind: AnnotationKind;
  color: AnnotationColor;
  width: number;
  opacity: number;
}

export interface DocumentState {
  pages: PageView[];
  annotations: Annotation[];
  history: HistoryState;
}

export type EditCommand =
  | { type: 'move_pages'; ids: number[]; to: number }
  | { type: 'delete_pages'; ids: number[] }
  | { type: 'rotate_pages'; ids: number[]; degrees: number }
  | { type: 'duplicate_pages'; ids: number[] }
  | {
      type: 'insert_pages';
      path: string;
      password: string | null;
      pages: number[] | null;
      at: number;
    }
  | { type: 'add_annotation'; annotation: Annotation }
  | { type: 'remove_annotations'; ids: number[] }
  | { type: 'replace_annotation'; annotation: Annotation };

export interface PageHit {
  page_id: number;
  rects: Rect[];
}

export interface SourceSpec {
  path: string;
  password: string | null;
}

export interface FileCheck {
  path: string;
  page_count: number;
  error: ErrorDto | null;
}

export type PaperSize = 'a3' | 'a4' | 'a5' | 'letter' | 'legal' | 'tabloid';
export type Orientation = 'portrait' | 'landscape' | 'auto';
export type SlotOrder = 'row_major' | 'column_major';
export type ReadingDirection = 'left_to_right' | 'right_to_left';
export type PageOrder =
  { kind: 'sequential' } | { kind: 'reverse' } | { kind: 'custom'; pages: number[] };

export interface NUpConfig {
  rows: number;
  cols: number;
  paper: PaperSize;
  orientation: Orientation;
  margin_top: number;
  margin_right: number;
  margin_bottom: number;
  margin_left: number;
  gutter_x: number;
  gutter_y: number;
  slot_order: SlotOrder;
  direction: ReadingDirection;
  page_order: PageOrder;
  draw_borders: boolean;
}

export type JobEvent =
  | { event: 'started'; id: string; kind: string }
  | { event: 'progress'; id: string; done: number; total: number; message: string }
  | { event: 'finished'; id: string; output: Record<string, unknown> }
  | { event: 'failed'; id: string; error: ErrorDto }
  | { event: 'cancelled'; id: string };
