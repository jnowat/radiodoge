/**
 * Small UI preferences kept in localStorage (last tab, Radio log filters).
 * Every read is validated, so a stale or hand-edited value falls back to the
 * default instead of breaking the UI, and storage errors (private mode, quota)
 * are ignored.
 */

export function loadPref<T>(key: string, fallback: T, isValid: (v: unknown) => boolean): T {
  try {
    const raw = globalThis.localStorage?.getItem(key);
    if (raw == null) return fallback;
    const v: unknown = JSON.parse(raw);
    return isValid(v) ? (v as T) : fallback;
  } catch {
    return fallback;
  }
}

export function savePref(key: string, value: unknown): void {
  try {
    globalThis.localStorage?.setItem(key, JSON.stringify(value));
  } catch {
    /* storage unavailable */
  }
}

/** Keys, in one place so they cannot collide. */
export const PREF_LAST_TAB = 'rd-last-tab';
export const PREF_RADIOLOG_FILTER = 'rd-radiolog-filter';
export const PREF_RADIOLOG_RAW = 'rd-radiolog-raw';
