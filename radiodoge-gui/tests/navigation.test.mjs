// Run: npm run test:unit
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  ALL_TABS,
  TAB_GROUPS,
  HOME_TAB,
  isTabAvailable,
  tabAfterDisconnect,
  shortcutFor,
  shortcutTarget,
} from '../src/lib/navigation.ts';

const k = (key, mods = {}) => ({ key, ctrlKey: true, shiftKey: false, altKey: false, metaKey: false, ...mods });

test('tab ids are unique and every group is non-empty', () => {
  const ids = ALL_TABS.map((t) => t.id);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(TAB_GROUPS.every((g) => g.tabs.length > 0));
  assert.equal(ALL_TABS[0].id, HOME_TAB);
});

test('board-only tabs are unavailable while disconnected', () => {
  assert.equal(isTabAvailable('send', false), false);
  assert.equal(isTabAvailable('send', true), true);
  assert.equal(isTabAvailable('history', false), true);
  assert.equal(isTabAvailable('nope', true), false);
});

test('disconnect only closes tabs that need a board', () => {
  assert.equal(tabAfterDisconnect('send'), HOME_TAB);
  assert.equal(tabAfterDisconnect('dashboard'), HOME_TAB);
  assert.equal(tabAfterDisconnect('history'), 'history');
  assert.equal(tabAfterDisconnect('addrbook'), 'addrbook');
  assert.equal(tabAfterDisconnect('settings'), 'settings');
  assert.equal(tabAfterDisconnect('bogus'), HOME_TAB);
});

test('shortcut labels follow sidebar order', () => {
  assert.equal(shortcutFor('connect'), 'Ctrl+1');
  assert.equal(shortcutFor(ALL_TABS[8].id), 'Ctrl+9');
  assert.equal(shortcutFor('settings'), 'Ctrl+0');
  assert.equal(shortcutFor('nope'), null);
});

test('Ctrl+digit jumps to available tabs only', () => {
  assert.equal(shortcutTarget(k('1'), 'settings', false), 'connect');
  assert.equal(shortcutTarget(k('0'), 'connect', false), 'settings');
  assert.equal(shortcutTarget(k('2'), 'connect', false), null, 'Dashboard needs a board');
  assert.equal(shortcutTarget(k('2'), 'connect', true), 'dashboard');
});

test('modifiers other than Ctrl are ignored', () => {
  assert.equal(shortcutTarget(k('1', { ctrlKey: false }), 'connect', true), null);
  assert.equal(shortcutTarget(k('1', { altKey: true }), 'connect', true), null);
  assert.equal(shortcutTarget(k('1', { shiftKey: true }), 'connect', true), null);
  assert.equal(shortcutTarget(k('x'), 'connect', true), null);
});

test('Ctrl+Tab cycles through available tabs and wraps', () => {
  // Disconnected: connect -> mesh (dashboard skipped)
  assert.equal(shortcutTarget(k('Tab'), 'connect', false), 'mesh');
  assert.equal(shortcutTarget(k('PageDown'), 'connect', true), 'dashboard');
  assert.equal(shortcutTarget(k('Tab'), 'settings', true), 'connect', 'wraps forward');
  assert.equal(shortcutTarget(k('Tab', { shiftKey: true }), 'connect', true), 'settings', 'wraps back');
  assert.equal(shortcutTarget(k('PageUp'), 'mesh', false), 'connect');
});
