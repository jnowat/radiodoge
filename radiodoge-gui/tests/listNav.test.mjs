// Run: npm run test:unit
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { listKey, filterAddressBook } from '../src/lib/listNav.ts';

test('arrow keys move and wrap', () => {
  assert.deepEqual(listKey('ArrowDown', 0, 3), { kind: 'move', index: 1 });
  assert.deepEqual(listKey('ArrowDown', 2, 3), { kind: 'move', index: 0 });
  assert.deepEqual(listKey('ArrowUp', 0, 3), { kind: 'move', index: 2 });
});

test('Home/End jump; out-of-range index is clamped', () => {
  assert.deepEqual(listKey('Home', 2, 3), { kind: 'move', index: 0 });
  assert.deepEqual(listKey('End', 0, 3), { kind: 'move', index: 2 });
  assert.deepEqual(listKey('ArrowDown', 9, 3), { kind: 'move', index: 0 });
});

test('Enter/Space pick, Escape closes even when empty, other keys pass through', () => {
  assert.deepEqual(listKey('Enter', 1, 3), { kind: 'pick' });
  assert.deepEqual(listKey(' ', 1, 3), { kind: 'pick' });
  assert.deepEqual(listKey('Escape', 0, 0), { kind: 'close' });
  assert.equal(listKey('ArrowDown', 0, 0), null);
  assert.equal(listKey('a', 0, 3), null);
});

const book = [
  { id: 1, label: 'Mom', address: 'DAbc111' },
  { id: 2, label: 'Coffee shop', address: 'DXyz222' },
  { id: 3, label: 'Mom work', address: 'DQrs333' },
];

test('filter matches label or address, case-insensitive, all words', () => {
  assert.deepEqual(filterAddressBook(book, '').map((e) => e.id), [1, 2, 3]);
  assert.deepEqual(filterAddressBook(book, '  ').map((e) => e.id), [1, 2, 3]);
  assert.deepEqual(filterAddressBook(book, 'mom').map((e) => e.id), [1, 3]);
  assert.deepEqual(filterAddressBook(book, 'MOM work').map((e) => e.id), [3]);
  assert.deepEqual(filterAddressBook(book, 'xyz2').map((e) => e.id), [2]);
  assert.deepEqual(filterAddressBook(book, 'nobody'), []);
});
