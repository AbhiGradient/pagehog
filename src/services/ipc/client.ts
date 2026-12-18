import { invoke } from '@tauri-apps/api/core';

import type {
  AppInfo,
  ClearedHistory,
  DocumentState,
  EditCommand,
  FileCheck,
  HistoryState,
  NUpConfig,
  PageHit,
  RecentDocument,
  SessionId,
  SessionSummary,
  Settings,
  SourceSpec,
} from './types';

export class IpcError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = 'IpcError';
    this.code = code;
  }
}

export function toIpcError(value: unknown): IpcError {
  if (value instanceof IpcError) return value;
  if (typeof value === 'object' && value !== null && 'code' in value && 'message' in value) {
    return new IpcError(String(value.code), String(value.message));
  }
  return new IpcError('ipc_unavailable', value instanceof Error ? value.message : String(value));
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toIpcError(error);
  }
}

async function callBinary(command: string, args: Record<string, unknown>): Promise<Blob> {
  try {
    const buffer = await invoke<ArrayBuffer>(command, args);
    return new Blob([buffer], { type: 'image/png' });
  } catch (error) {
    throw toIpcError(error);
  }
}

export const ipc = {
  appInfo: () => call<AppInfo>('app_info'),
  openSession: (path: string, password?: string) =>
    call<SessionSummary>('open_session', { path, password: password ?? null }),
  closeSession: (id: SessionId, force = false) => call<void>('close_session', { id, force }),
  activateSession: (id: SessionId) => call<void>('activate_session', { id }),
  moveSession: (id: SessionId, index: number) => call<void>('move_session', { id, index }),
  listSessions: () => call<SessionSummary[]>('list_sessions'),
  undoSession: (id: SessionId) => call<HistoryState>('undo_session', { id }),
  redoSession: (id: SessionId) => call<HistoryState>('redo_session', { id }),
  sessionState: (id: SessionId) => call<DocumentState>('session_state', { id }),
  editSession: (id: SessionId, command: EditCommand) =>
    call<DocumentState>('edit_session', { id, command }),
  renderPage: (id: SessionId, pageId: number, widthPx: number) =>
    callBinary('render_page', { id, pageId, widthPx }),
  searchSession: (id: SessionId, query: string, matchCase: boolean) =>
    call<PageHit[]>('search_session', { id, query, matchCase }),
  saveSession: (id: SessionId, destination: string, onlyPages: number[] | null = null) =>
    call<string>('save_session', { id, destination, overwrite: true, onlyPages }),
  checkFiles: (sources: SourceSpec[]) => call<FileCheck[]>('check_files', { sources }),
  startMerge: (sources: SourceSpec[], destination: string) =>
    call<string>('start_merge', { sources, destination, overwrite: true }),
  nupSheetCount: (source: SourceSpec, config: NUpConfig) =>
    call<number>('nup_sheet_count', { source, config }),
  nupPreview: (source: SourceSpec, config: NUpConfig, sheet: number, widthPx: number) =>
    callBinary('nup_preview', { source, config, sheet, widthPx }),
  startNup: (source: SourceSpec, config: NUpConfig, destination: string) =>
    call<string>('start_nup', { source, config, destination, overwrite: true }),
  cancelJob: (id: string) => call<boolean>('cancel_job', { id }),
  getSettings: () => call<Settings>('get_settings'),
  setSetting: (key: string, value: string) => call<Settings>('set_setting', { key, value }),
  listRecentDocuments: () => call<RecentDocument[]>('list_recent_documents'),
  clearHistory: () => call<ClearedHistory>('clear_history'),
};
