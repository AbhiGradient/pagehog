import { getCurrentWebview } from '@tauri-apps/api/webview';
import { open, save } from '@tauri-apps/plugin-dialog';
import { useEffect, useRef } from 'react';

const PDF_FILTER = [{ name: 'PDF documents', extensions: ['pdf'] }];

export async function pickPdfs(multiple: boolean): Promise<string[]> {
  const picked = await open({ multiple, directory: false, filters: PDF_FILTER });
  if (picked === null) return [];
  return Array.isArray(picked) ? picked : [picked];
}

export async function pickSavePath(defaultName: string): Promise<string | null> {
  return save({ defaultPath: defaultName, filters: PDF_FILTER });
}

export function isPdfPath(path: string): boolean {
  return path.toLowerCase().endsWith('.pdf');
}

export function useFileDrop(onFiles: (paths: string[]) => void, enabled = true): void {
  const handler = useRef(onFiles);
  handler.current = onFiles;
  useEffect(() => {
    if (!enabled) return;
    let unlisten: (() => void) | undefined;
    let disposed = false;
    try {
      getCurrentWebview()
        .onDragDropEvent((event) => {
          if (event.payload.type === 'drop') {
            const pdfs = event.payload.paths.filter(isPdfPath);
            if (pdfs.length > 0) handler.current(pdfs);
          }
        })
        .then((stop) => {
          if (disposed) stop();
          else unlisten = stop;
        })
        .catch(() => undefined);
    } catch {
      return;
    }
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [enabled]);
}
