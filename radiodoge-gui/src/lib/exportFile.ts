/**
 * Saving app data to a file, shared by every export button (Debug Console log,
 * Radio log packets, Address Book, transaction history).
 *
 * Desktop (Windows) always downloads the file. On Android, where a WebView
 * anchor download can silently do nothing, the native share sheet is offered
 * first (it routes to Files / Downloads / any app), falling back to a download.
 */

export type SaveResult = 'shared' | 'downloaded';

/** True for phone/tablet WebViews (Android, iOS). */
export function isMobileUserAgent(ua: string): boolean {
  return /Android|iPhone|iPad|iPod/i.test(ua);
}

/** `radiodoge-<what>-YYYY-MM-DDTHH-MM-SS.<ext>` (UTC, filename-safe). */
export function timestampedName(what: string, ext: string, now: Date = new Date()): string {
  return `radiodoge-${what}-${now.toISOString().slice(0, 19).replace(/:/g, '-')}.${ext}`;
}

export async function saveTextFile(
  filename: string,
  text: string,
  mime: string,
  title = 'RadioDoge export',
): Promise<SaveResult> {
  const blob = new Blob([text], { type: mime });
  const mobile = typeof navigator !== 'undefined' && isMobileUserAgent(navigator.userAgent ?? '');
  if (mobile && typeof navigator.share === 'function') {
    try {
      const file = new File([blob], filename, { type: mime });
      if (navigator.canShare?.({ files: [file] })) {
        await navigator.share({ files: [file], title });
        return 'shared';
      }
    } catch (err) {
      // Cancelled (AbortError) or unsupported: fall through to a download.
      if ((err as DOMException)?.name !== 'AbortError') {
        console.warn('[export] share failed, falling back to download:', err);
      }
    }
  }
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.style.display = 'none';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  // Revoking in the same tick can cancel the download in some WebViews.
  setTimeout(() => URL.revokeObjectURL(url), 1000);
  return 'downloaded';
}

/**
 * One CSV cell (RFC 4180). Quotes cells containing a comma, quote or newline,
 * and neutralises spreadsheet formulas: a cell starting with = + @ (or a
 * non-numeric -) is prefixed with an apostrophe so Excel shows it as text.
 */
export function csvCell(value: string | number | null | undefined): string {
  if (value === null || value === undefined) return '';
  let s = String(value);
  if (/^[=+@\t\r]/.test(s) || (s.startsWith('-') && Number.isNaN(Number(s)))) s = `'${s}`;
  if (/[",\r\n]/.test(s)) s = `"${s.replace(/"/g, '""')}"`;
  return s;
}

export function toCsv(rows: (string | number | null | undefined)[][]): string {
  return rows.map((r) => r.map(csvCell).join(',')).join('\r\n') + '\r\n';
}

/** DOGE amount without float noise or exponent notation (max 8 decimals). */
export function formatDogeAmount(amount: number): string {
  if (!Number.isFinite(amount)) return '';
  return amount.toFixed(8).replace(/\.?0+$/, '');
}

export type HistoryRow = {
  timestamp: number;
  toAddress: string;
  amountDoge: number;
  memo?: string;
  status: string;
};

/** Transaction history as CSV: one header row, timestamps in UTC ISO-8601. */
export function historyToCsv(entries: HistoryRow[]): string {
  const rows: (string | number | null | undefined)[][] = [
    ['time_utc', 'status', 'to_address', 'amount_doge', 'memo'],
  ];
  for (const e of entries) {
    const t = new Date(e.timestamp * 1000);
    rows.push([
      Number.isNaN(t.getTime()) ? '' : t.toISOString(),
      e.status,
      e.toAddress,
      formatDogeAmount(e.amountDoge),
      e.memo ?? '',
    ]);
  }
  return toCsv(rows);
}
