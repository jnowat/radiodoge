/**
 * Keyboard handling and filtering for small pick-lists (the Send tab's
 * address-book picker). Pure functions so they can be unit-tested without a DOM.
 */

export type ListKeyResult =
  | { kind: 'move'; index: number }
  | { kind: 'pick' }
  | { kind: 'close' }
  | null;

/**
 * What a key does in a list of `count` options with `index` focused:
 * ArrowDown/ArrowUp move (wrapping), Home/End jump, Enter/Space pick,
 * Escape closes. Anything else is `null` (let the browser handle it).
 */
export function listKey(key: string, index: number, count: number): ListKeyResult {
  if (key === 'Escape') return { kind: 'close' };
  if (count <= 0) return null;
  const i = Math.min(Math.max(index, 0), count - 1);
  switch (key) {
    case 'ArrowDown':
      return { kind: 'move', index: (i + 1) % count };
    case 'ArrowUp':
      return { kind: 'move', index: (i - 1 + count) % count };
    case 'Home':
      return { kind: 'move', index: 0 };
    case 'End':
      return { kind: 'move', index: count - 1 };
    case 'Enter':
    case ' ':
      return { kind: 'pick' };
    default:
      return null;
  }
}

/**
 * Filter address-book entries by a free-text query. Every whitespace-separated
 * word must appear (case-insensitively) in the label or the address. An empty
 * query returns the list unchanged.
 */
export function filterAddressBook<T extends { label: string; address: string }>(
  entries: T[],
  query: string,
): T[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) return entries;
  return entries.filter((e) => {
    const hay = `${e.label ?? ''} ${e.address ?? ''}`.toLowerCase();
    return words.every((w) => hay.includes(w));
  });
}
