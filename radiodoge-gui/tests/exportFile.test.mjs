// Run: npm run test:unit
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  isMobileUserAgent,
  timestampedName,
  csvCell,
  toCsv,
  formatDogeAmount,
  historyToCsv,
} from '../src/lib/exportFile.ts';
import { formatDateTime } from '../src/lib/types/index.ts';

test('mobile detection', () => {
  assert.equal(isMobileUserAgent('Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit'), true);
  assert.equal(isMobileUserAgent('Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/131'), false);
});

test('timestamped file names are UTC and filename-safe', () => {
  const d = new Date(Date.UTC(2026, 11, 28, 21, 5, 9));
  assert.equal(timestampedName('history', 'csv', d), 'radiodoge-history-2026-12-28T21-05-09.csv');
});

test('csv cells are quoted and formula-safe', () => {
  assert.equal(csvCell('plain'), 'plain');
  assert.equal(csvCell(null), '');
  assert.equal(csvCell(12.5), '12.5');
  assert.equal(csvCell('a,b'), '"a,b"');
  assert.equal(csvCell('say "hi"'), '"say ""hi"""');
  assert.equal(csvCell('line1\nline2'), '"line1\nline2"');
  assert.equal(csvCell('=HYPERLINK("x")'), '"\'=HYPERLINK(""x"")"');
  assert.equal(csvCell('+1'), "'+1");
  assert.equal(csvCell('-5'), '-5', 'negative numbers stay numeric');
  assert.equal(csvCell('-cmd'), "'-cmd");
});

test('toCsv uses CRLF rows', () => {
  assert.equal(toCsv([['a', 'b'], [1, 2]]), 'a,b\r\n1,2\r\n');
});

test('DOGE amounts avoid float noise and exponents', () => {
  assert.equal(formatDogeAmount(0.1 + 0.2), '0.3');
  assert.equal(formatDogeAmount(1e-8), '0.00000001');
  assert.equal(formatDogeAmount(42), '42');
  assert.equal(formatDogeAmount(NaN), '');
});

test('history CSV has a header and one row per entry', () => {
  const csv = historyToCsv([
    { timestamp: 1798491600, toAddress: 'DTestAddr1', amountDoge: 12.5, memo: 'coffee, thanks', status: 'sent' },
    { timestamp: 1798495200, toAddress: 'DTestAddr2', amountDoge: 1, status: 'failed' },
  ]);
  const lines = csv.trimEnd().split('\r\n');
  assert.equal(lines[0], 'time_utc,status,to_address,amount_doge,memo');
  assert.equal(lines[1], '2026-12-28T21:00:00.000Z,sent,DTestAddr1,12.5,"coffee, thanks"');
  assert.equal(lines[2], '2026-12-28T22:00:00.000Z,failed,DTestAddr2,1,');
});

test('history dates include the day, not just the time', () => {
  const s = formatDateTime(1798491600);
  assert.match(s, /2026|26/);
  assert.notEqual(s, new Date(1798491600 * 1000).toLocaleTimeString());
});
