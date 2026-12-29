// Run: npm run test:unit
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { copyText, clearIfUnchanged, setClipboardNotifier, SECRET_CLEAR_MS } from '../src/lib/clipboard.ts';

function deps({ writeFails = false, fallbackOk = true } = {}) {
  const st = { clip: '', timers: [], cleared: [] };
  return {
    st,
    write: async (t) => { if (writeFails) throw new Error('denied'); st.clip = t; },
    read: async () => st.clip,
    fallback: (t) => { if (fallbackOk) st.clip = t; return fallbackOk; },
    setTimer: (fn, ms) => { st.timers.push({ fn, ms }); return st.timers.length; },
    clearTimer: (h) => st.cleared.push(h),
  };
}

test('copies via the Clipboard API', async () => {
  const d = deps();
  assert.equal(await copyText('DAddr', {}, d), true);
  assert.equal(d.st.clip, 'DAddr');
  assert.equal(d.st.timers.length, 0, 'non-sensitive copies never schedule a clear');
});

test('falls back to textarea copy when the API is refused', async () => {
  const d = deps({ writeFails: true });
  assert.equal(await copyText('x', {}, d), true);
  assert.equal(d.st.clip, 'x');
});

test('failure notifies once and returns false', async () => {
  const notes = [];
  setClipboardNotifier((m, k) => notes.push(k));
  const d = deps({ writeFails: true, fallbackOk: false });
  assert.equal(await copyText('x', {}, d), false);
  assert.deepEqual(notes, ['error']);
  setClipboardNotifier(null);
});

test('sensitive copies clear after the timeout only if unchanged', async () => {
  const notes = [];
  setClipboardNotifier((m) => notes.push(m));
  const d = deps();
  await copyText('secret-wif', { sensitive: true }, d);
  assert.equal(d.st.timers[0].ms, SECRET_CLEAR_MS);
  assert.match(notes[0], /cleared in 60 s/);
  d.st.timers[0].fn();
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(d.st.clip, '', 'secret wiped');

  await copyText('secret-2', { sensitive: true, clearAfterMs: 5 }, d);
  d.st.clip = 'something the user copied later';
  d.st.timers.at(-1).fn();
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(d.st.clip, 'something the user copied later', 'later copies are left alone');
  setClipboardNotifier(null);
});

test('a second secret copy replaces the pending clear', async () => {
  const d = deps();
  await copyText('a', { sensitive: true }, d);
  await copyText('b', { sensitive: true }, d);
  assert.equal(d.st.cleared.length >= 1, true);
});

test('clearIfUnchanged tolerates read errors', async () => {
  const d = deps();
  d.read = async () => { throw new Error('no read permission'); };
  assert.equal(await clearIfUnchanged('x', d), false);
});
