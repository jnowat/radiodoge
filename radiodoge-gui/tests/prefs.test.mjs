// Run: npm run test:unit
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadPref, savePref } from '../src/lib/prefs.ts';
import { windowTitle } from '../src/lib/windowTitle.ts';
import { startupTab, tabAfterConnect, HOME_TAB } from '../src/lib/navigation.ts';

function fakeStorage() {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), map: m };
}

test('prefs round-trip and validate', () => {
  globalThis.localStorage = fakeStorage();
  const isFilter = (v) => v === 'all' || v === 'tx' || v === 'rx';
  assert.equal(loadPref('f', 'all', isFilter), 'all', 'missing -> fallback');
  savePref('f', 'rx');
  assert.equal(loadPref('f', 'all', isFilter), 'rx');
  savePref('f', 'bogus');
  assert.equal(loadPref('f', 'all', isFilter), 'all', 'invalid -> fallback');
  globalThis.localStorage.setItem('f', '{not json');
  assert.equal(loadPref('f', 'all', isFilter), 'all', 'corrupt -> fallback');
  savePref('raw', true);
  assert.equal(loadPref('raw', false, (v) => typeof v === 'boolean'), true);
});

test('prefs survive missing or throwing storage', () => {
  globalThis.localStorage = undefined;
  assert.equal(loadPref('x', 7, () => true), 7);
  savePref('x', 1);
  globalThis.localStorage = { getItem() { throw new Error('denied'); }, setItem() { throw new Error('quota'); } };
  assert.equal(loadPref('x', 7, () => true), 7);
  savePref('x', 1);
  delete globalThis.localStorage;
});

test('startup tab restores offline tabs only', () => {
  assert.equal(startupTab('history'), 'history');
  assert.equal(startupTab('send'), HOME_TAB);
  assert.equal(startupTab(null), HOME_TAB);
  assert.equal(startupTab('gone'), HOME_TAB);
});

test('connecting reopens the last picked tab from Connect only', () => {
  assert.equal(tabAfterConnect('connect', 'send'), 'send');
  assert.equal(tabAfterConnect('connect', null), 'dashboard');
  assert.equal(tabAfterConnect('connect', 'connect'), 'dashboard');
  assert.equal(tabAfterConnect('connect', 'gone'), 'dashboard');
  assert.equal(tabAfterConnect('history', 'send'), 'history');
});

test('window title reflects connection state', () => {
  const v = '0.3.120';
  assert.equal(windowTitle({ version: v, status: 'disconnected' }), 'RadioDoge v0.3.120 — not connected');
  assert.equal(windowTitle({ version: v, status: 'connecting', port: 'COM3' }), 'RadioDoge v0.3.120 — connecting to COM3…');
  assert.equal(windowTitle({ version: v, status: 'reconnecting', port: 'COM3' }), 'RadioDoge v0.3.120 — reconnecting (COM3)…');
  assert.equal(
    windowTitle({ version: v, status: 'connected', port: 'COM3', node: '10.0.1', gatewayMode: true }),
    'RadioDoge v0.3.120 — COM3 · node 10.0.1 · gateway',
  );
  assert.equal(windowTitle({ version: v, status: 'connected' }), 'RadioDoge v0.3.120 — connected');
  assert.equal(windowTitle({ version: v, status: 'error' }), 'RadioDoge v0.3.120 — connection error');
});
