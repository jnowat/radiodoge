/**
 * App navigation model, shared by the sidebar (NavBar) and the page shell.
 *
 * One list of tabs drives the sidebar groups, the keyboard shortcuts and the
 * rule for what happens to the open tab when the board disconnects, so those
 * three can no longer drift apart.
 */

export type Tab = {
  id: string;
  icon: string;
  label: string;
  tooltip: string;
  /** Disabled until a board is connected. */
  needsBoard: boolean;
};

export type TabGroup = { title: string; tabs: Tab[] };

export const TAB_GROUPS: TabGroup[] = [
  {
    title: 'Device',
    tabs: [
      { id: 'connect', icon: '🔌', label: 'Connect', tooltip: 'Connect to a Heltec board over USB serial or BLE', needsBoard: false },
      { id: 'dashboard', icon: '📡', label: 'Dashboard', tooltip: 'Live radio stats: RSSI, SNR, packet counts', needsBoard: true },
      { id: 'mesh', icon: '🕸️', label: 'Mesh', tooltip: 'Nodes heard on the LoRa network', needsBoard: false },
      { id: 'receive', icon: '📥', label: 'Radio log', tooltip: 'Live TX/RX packet log', needsBoard: true },
      { id: 'gateways', icon: '🛰️', label: 'Gateways', tooltip: 'Gateway relay stats and the multi-gateway fleet', needsBoard: false },
    ],
  },
  {
    title: 'Wallet',
    tabs: [
      { id: 'wallet', icon: '👛', label: 'Wallet', tooltip: 'Create or import a Dogecoin wallet; balance and receive QR', needsBoard: true },
      { id: 'send', icon: '📤', label: 'Send', tooltip: 'Sign a transaction and relay it over LoRa', needsBoard: true },
      { id: 'history', icon: '📜', label: 'History', tooltip: 'Recent sends and their confirmations', needsBoard: false },
      { id: 'addrbook', icon: '📒', label: 'Addresses', tooltip: 'Saved, labelled Dogecoin addresses', needsBoard: false },
    ],
  },
  {
    title: 'App',
    tabs: [{ id: 'settings', icon: '⚙️', label: 'Settings', tooltip: 'LoRa radio, gateway, chain backends, theme', needsBoard: false }],
  },
];

/** Every tab in sidebar order. */
export const ALL_TABS: Tab[] = TAB_GROUPS.flatMap((g) => g.tabs);

/** The tab shown when nothing else applies (and after a board-only tab loses its board). */
export const HOME_TAB = 'connect';

export function findTab(id: string): Tab | undefined {
  return ALL_TABS.find((t) => t.id === id);
}

/** Can this tab be opened right now? Unknown ids are never available. */
export function isTabAvailable(id: string, connected: boolean): boolean {
  const tab = findTab(id);
  return !!tab && (!tab.needsBoard || connected);
}

/**
 * The tab to show after the board disconnects. Only tabs that need a board are
 * closed; History, Addresses, Mesh, Gateways and Settings stay where they are,
 * so a disconnect (or an unplugged cable) no longer throws away what the user
 * was reading or typing there.
 */
export function tabAfterDisconnect(active: string): string {
  return isTabAvailable(active, false) ? active : HOME_TAB;
}

/** Keyboard shortcut label for a tab: Ctrl+1 … Ctrl+9 for the first nine, Ctrl+0 for the tenth. */
export function shortcutFor(id: string): string | null {
  const i = ALL_TABS.findIndex((t) => t.id === id);
  if (i < 0 || i > 9) return null;
  return `Ctrl+${i === 9 ? 0 : i + 1}`;
}

/** The parts of a KeyboardEvent the shortcut resolver looks at. */
export type KeyLike = {
  key: string;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  metaKey: boolean;
};

/**
 * Resolve a tab-switching shortcut, or `null` if the key is not one (or the
 * target tab is disabled).
 *
 * - Ctrl+1 … Ctrl+9, Ctrl+0: jump to that tab in sidebar order.
 * - Ctrl+Tab / Ctrl+PageDown: next available tab (wraps).
 * - Ctrl+Shift+Tab / Ctrl+PageUp: previous available tab (wraps).
 *
 * Tabs that need a board are skipped while disconnected.
 */
export function shortcutTarget(e: KeyLike, active: string, connected: boolean): string | null {
  if (!e.ctrlKey || e.altKey || e.metaKey) return null;
  if (!e.shiftKey && /^[0-9]$/.test(e.key)) {
    const n = Number(e.key);
    const tab = ALL_TABS[n === 0 ? 9 : n - 1];
    return tab && isTabAvailable(tab.id, connected) ? tab.id : null;
  }
  let step = 0;
  if (e.key === 'Tab') step = e.shiftKey ? -1 : 1;
  else if (!e.shiftKey && e.key === 'PageDown') step = 1;
  else if (!e.shiftKey && e.key === 'PageUp') step = -1;
  if (step === 0) return null;
  const start = Math.max(0, ALL_TABS.findIndex((t) => t.id === active));
  for (let k = 1; k <= ALL_TABS.length; k++) {
    const tab = ALL_TABS[(start + step * k + ALL_TABS.length * k) % ALL_TABS.length];
    if (isTabAvailable(tab.id, connected)) return tab.id === active ? null : tab.id;
  }
  return null;
}

/**
 * Tab to open at startup from the last tab the user picked. No board is
 * connected yet, so a board-only tab starts on Connect (and is reopened by
 * {@link tabAfterConnect} once the board connects).
 */
export function startupTab(saved: string | null | undefined): string {
  return saved && isTabAvailable(saved, false) ? saved : HOME_TAB;
}

/**
 * Tab to show when a board connects. Leaves the user where they are unless they
 * are on Connect; then it reopens the tab they last picked, or Dashboard.
 */
export function tabAfterConnect(active: string, lastPicked: string | null | undefined): string {
  if (active !== HOME_TAB) return active;
  if (lastPicked && lastPicked !== HOME_TAB && findTab(lastPicked)) return lastPicked;
  return 'dashboard';
}
