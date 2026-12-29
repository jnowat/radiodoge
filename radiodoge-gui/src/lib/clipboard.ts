/**
 * One clipboard helper for every Copy button.
 *
 * - Falls back to a hidden-textarea copy when the async Clipboard API is
 *   unavailable or refused (some WebViews), instead of silently doing nothing.
 * - Reports failures through a single app-level notice, so a Copy click is
 *   never a silent no-op.
 * - **Secrets** (WIF private key, recovery phrase) are wiped from the clipboard
 *   after {@link SECRET_CLEAR_MS}, but only if the clipboard still holds that
 *   exact secret, so anything copied afterwards is left alone.
 */

export const SECRET_CLEAR_MS = 60_000;

export type ClipboardDeps = {
  write: (text: string) => Promise<void>;
  read: () => Promise<string>;
  fallback: (text: string) => boolean;
  setTimer: (fn: () => void, ms: number) => unknown;
  clearTimer: (handle: unknown) => void;
};

export type CopyOptions = {
  /** Clear the clipboard after a while if it still holds this text. */
  sensitive?: boolean;
  clearAfterMs?: number;
};

type Notifier = (message: string, kind: 'ok' | 'error') => void;
let notifier: Notifier | null = null;

/** Register the app-level notice (called once by the page shell). */
export function setClipboardNotifier(fn: Notifier | null): void {
  notifier = fn;
}

function textareaCopy(text: string): boolean {
  if (typeof document === 'undefined') return false;
  const ta = document.createElement('textarea');
  ta.value = text;
  ta.setAttribute('readonly', '');
  ta.style.position = 'fixed';
  ta.style.opacity = '0';
  document.body.appendChild(ta);
  ta.select();
  let ok = false;
  try {
    ok = document.execCommand('copy');
  } catch {
    ok = false;
  }
  document.body.removeChild(ta);
  return ok;
}

export const browserDeps: ClipboardDeps = {
  write: (t) => navigator.clipboard.writeText(t),
  read: () => navigator.clipboard.readText(),
  fallback: textareaCopy,
  setTimer: (fn, ms) => setTimeout(fn, ms),
  clearTimer: (h) => clearTimeout(h as ReturnType<typeof setTimeout>),
};

let pendingClear: unknown = null;

/**
 * Copy `text`. Resolves `true` on success. On failure it also shows the app
 * notice, so callers only need to show their own "Copied" feedback.
 */
export async function copyText(
  text: string,
  opts: CopyOptions = {},
  deps: ClipboardDeps = browserDeps,
): Promise<boolean> {
  let ok = false;
  try {
    await deps.write(text);
    ok = true;
  } catch {
    ok = deps.fallback(text);
  }
  if (!ok) {
    notifier?.('Could not copy to the clipboard. Select the text and press Ctrl+C instead.', 'error');
    return false;
  }
  if (opts.sensitive) {
    const ms = opts.clearAfterMs ?? SECRET_CLEAR_MS;
    if (pendingClear !== null) deps.clearTimer(pendingClear);
    pendingClear = deps.setTimer(() => {
      pendingClear = null;
      void clearIfUnchanged(text, deps);
    }, ms);
    notifier?.(`Copied. The clipboard will be cleared in ${Math.round(ms / 1000)} s.`, 'ok');
  }
  return true;
}

/** Empty the clipboard only if it still holds `secret`. Returns whether it cleared. */
export async function clearIfUnchanged(secret: string, deps: ClipboardDeps = browserDeps): Promise<boolean> {
  try {
    if ((await deps.read()) !== secret) return false;
    await deps.write('');
    return true;
  } catch {
    return false;
  }
}
