export interface MergeEntry {
  key: number;
  path: string;
  password: string | null;
  pageCount: number;
  checking: boolean;
  error: { code: string; message: string } | null;
}

export function moveEntry<T>(items: T[], from: number, insertBefore: number): T[] {
  if (from < 0 || from >= items.length) return items;
  const next = [...items];
  const [moved] = next.splice(from, 1);
  const target = insertBefore > from ? insertBefore - 1 : insertBefore;
  next.splice(Math.max(0, Math.min(target, next.length)), 0, moved!);
  return next;
}

export function canMerge(entries: MergeEntry[]): boolean {
  return entries.length >= 2 && entries.every((entry) => !entry.checking && entry.error === null);
}

export function totalPages(entries: MergeEntry[]): number {
  return entries.reduce((sum, entry) => sum + (entry.error ? 0 : entry.pageCount), 0);
}
