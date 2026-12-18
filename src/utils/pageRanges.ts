export function parsePageSequence(text: string, pageCount: number): number[] | string {
  const trimmed = text.trim();
  if (trimmed === '') return 'Enter at least one page.';
  const result: number[] = [];
  for (const part of trimmed.split(/[\s,]+/).filter(Boolean)) {
    const match = /^(\d+)(?:-(\d+))?$/.exec(part);
    if (!match) return `"${part}" is not a page or a range.`;
    const start = Number(match[1]);
    const end = match[2] === undefined ? start : Number(match[2]);
    if (start < 1 || end < 1 || start > pageCount || end > pageCount) {
      return `Page ${Math.max(start, end)} is outside 1 to ${pageCount}.`;
    }
    const step = start <= end ? 1 : -1;
    for (let page = start; page !== end + step; page += step) result.push(page - 1);
    if (result.length > 100_000) return 'That order is too long.';
  }
  return result;
}
