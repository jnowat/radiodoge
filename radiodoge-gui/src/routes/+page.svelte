<script lang="ts">
  /**
   * RadioDoge GUI — Main SPA page.
   *
   * This is the root of the single-page application. It:
   *   1. Sets up Tauri event listeners (connection status, radio packets, stats)
   *   2. Manages tab state
   *   3. Renders the NavBar and the active tab content
   */

  import '../app.css';
  import { APP_VERSION } from '$lib/version';
  import { shortcutTarget, tabAfterDisconnect, startupTab, tabAfterConnect } from '$lib/navigation';
  import { loadPref, savePref, PREF_LAST_TAB } from '$lib/prefs';
  import { windowTitle } from '$lib/windowTitle';
  import { isMobileUserAgent } from '$lib/exportFile';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { setClipboardNotifier } from '$lib/clipboard';
  import { restoreBackendSpec } from '$lib/settings/chainBackends';
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';

  import NavBar from '$lib/components/NavBar.svelte';
  import ConnectionPanel from '$lib/components/ConnectionPanel.svelte';
  import Dashboard from '$lib/components/Dashboard.svelte';
  import WalletTab from '$lib/components/WalletTab.svelte';
  import SendTab from '$lib/components/SendTab.svelte';
  import ReceiveTab from '$lib/components/ReceiveTab.svelte';
  import HistoryTab from '$lib/components/HistoryTab.svelte';
  import MeshTab from '$lib/components/MeshTab.svelte';
  import AddressBook from '$lib/components/AddressBook.svelte';
  import SettingsTab from '$lib/components/SettingsTab.svelte';
  import GatewaysTab from '$lib/components/GatewaysTab.svelte';
  import DebugConsole from '$lib/components/DebugConsole.svelte';
  import Confetti from '$lib/components/Confetti.svelte';

  import {
    connection,
    setConnected,
    setConnecting,
    setReconnecting,
    setDisconnected,
    setError,
    updateStats,
    applyBoardSync,
    setGatewayOnline,
    setAddrConflict,
  } from '$lib/stores/connection.svelte';

  import { radio, addPacket, addSentPacket } from '$lib/stores/radio.svelte';

  import type {
    BoardSettings,
    ConnectionStatusEvent,
    IncomingPacket,
    RadioStats,
  } from '$lib/types';

  // ── Tab State ──────────────────────────────────────────────────────────────
  // The last tab the user picked is remembered across restarts. Automatic
  // switches (connect, disconnect, address conflict) do not overwrite it, so a
  // reconnect returns to where the user actually was.
  let lastPickedTab: string | null = loadPref<string | null>(PREF_LAST_TAB, null, (v) => typeof v === 'string');
  let activeTab = $state(startupTab(lastPickedTab));

  function pickTab(tab: string) {
    activeTab = tab;
    lastPickedTab = tab;
    savePref(PREF_LAST_TAB, tab);
  }

  function handleTabChange(tab: string) {
    pickTab(tab);
  }

  // ── Window title: version + live connection state (taskbar / Alt+Tab) ────
  const nodeLabel = $derived(
    connection.nodeAddress
      ? `${connection.nodeAddress.region}.${connection.nodeAddress.community}.${connection.nodeAddress.node}`
      : null,
  );
  $effect(() => {
    const title = windowTitle({
      version: APP_VERSION,
      status: connection.isConnected
        ? 'connected'
        : connection.isReconnecting
          ? 'reconnecting'
          : connection.isConnecting
            ? 'connecting'
            : connection.status,
      port: connection.portName,
      node: nodeLabel,
      gatewayMode: connection.gatewayMode,
    });
    if (typeof navigator !== 'undefined' && isMobileUserAgent(navigator.userAgent)) return;
    getCurrentWindow().setTitle(title).catch(() => { /* not in a Tauri window (e.g. vite dev in a browser) */ });
  });

  // ── App notice (clipboard failures, secret-clear countdown) ───────────────
  let notice = $state<{ text: string; kind: 'ok' | 'error' } | null>(null);
  let noticeTimer: ReturnType<typeof setTimeout> | null = null;
  function showNotice(text: string, kind: 'ok' | 'error') {
    notice = { text, kind };
    if (noticeTimer) clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = null), kind === 'error' ? 6000 : 4000);
  }

  // ── Debug Console ─────────────────────────────────────────────────────────
  let debugVisible = $state(false);

  function toggleDebugConsole() {
    debugVisible = !debugVisible;
  }

  // ── Confetti ───────────────────────────────────────────────────────────────
  let confetti: Confetti;

  function triggerConfetti() {
    confetti?.trigger();
  }


  // ── Easter Egg: Konami Code 🐕🌙 ──────────────────────────────────────────
  // ↑ ↑ ↓ ↓ ← → ← → B A — much secret, very hidden, wow
  const KONAMI = ['ArrowUp','ArrowUp','ArrowDown','ArrowDown','ArrowLeft','ArrowRight','ArrowLeft','ArrowRight','b','a'];
  let konamiBuffer = $state<string[]>([]);
  let konamiActivated = $state(false);
  let konamiMessage = $state('');

  function handleKeydown(e: KeyboardEvent) {
    // Ctrl+Shift+D → toggle Debug Console
    if (e.ctrlKey && e.shiftKey && e.key === 'D') {
      e.preventDefault();
      toggleDebugConsole();
      return;
    }

    // Ctrl+1…9 / Ctrl+0 jump to a tab; Ctrl+Tab / Ctrl+PageDown (and the Shift /
    // PageUp variants) cycle. Board-only tabs are skipped while disconnected.
    const target = shortcutTarget(e, activeTab, connection.isConnected);
    if (target) {
      e.preventDefault();
      pickTab(target);
      return;
    }

    // Konami code detection
    konamiBuffer = [...konamiBuffer, e.key].slice(-KONAMI.length);
    if (konamiBuffer.join(',') === KONAMI.join(',')) {
      konamiActivated = true;
      konamiBuffer = [];
      const msgs = [
        '🐕 Such secret! Very Konami. Much wow! 🌙',
        '🎮 You found the Easter egg! Very gamer. Such doge.',
        '🌙 To the moon! 🚀 Much hidden. Very code. Wow.',
        '🐾 Shiba detected! You are truly one of us. Such radio.',
      ];
      konamiMessage = msgs[Math.floor(Math.random() * msgs.length)];
      confetti?.trigger();
      setTimeout(() => { konamiActivated = false; konamiMessage = ''; }, 3500);
    }
  }

  // ── Tauri Event Listeners ─────────────────────────────────────────────────
  onMount(() => {
    const unlisteners: Array<() => void> = [];

    setClipboardNotifier(showNotice);

    // Re-apply the chain-backend list saved in Settings.
    void restoreBackendSpec();

    // Connection status changes from Rust backend
    listen<ConnectionStatusEvent>('connection-status', (event) => {
      const status = event.payload;
      switch (status.status) {
        case 'connecting':
          setConnecting(status.port ?? '');
          break;
        case 'connected':
          setConnected(status.port ?? '', status.nodeAddress ?? null, status.firmwareVersion);
          // From Connect, reopen the tab the user last picked (or Dashboard).
          activeTab = tabAfterConnect(activeTab, lastPickedTab);
          break;
        case 'reconnecting':
          setReconnecting(status.port ?? '');
          break;
        case 'disconnected':
          setDisconnected();
          // Only close tabs that need a board; History, Addresses, Mesh,
          // Gateways and Settings keep working without one.
          activeTab = tabAfterDisconnect(activeTab);
          break;
        case 'error':
          setError(status.message ?? 'Unknown connection error');
          break;
      }
    }).then(fn => unlisteners.push(fn));

    // Incoming LoRa packets
    listen<IncomingPacket>('radio-packet', (event) => {
      addPacket(event.payload);
    }).then(fn => unlisteners.push(fn));

    // Outgoing (TX) LoRa packets — emitted by Rust when we send a transaction
    listen<IncomingPacket>('radio-packet-tx', (event) => {
      addSentPacket(event.payload);
    }).then(fn => unlisteners.push(fn));

    // Radio statistics updates (every 2s when connected)
    listen<RadioStats>('radio-stats-update', (event) => {
      updateStats(event.payload);
    }).then(fn => unlisteners.push(fn));

    // Transaction sent success (triggers confetti from Rust)
    listen<string>('transaction-sent', () => {
      triggerConfetti();
    }).then(fn => unlisteners.push(fn));

    // v0.3.6 — Board-sync: board is source of truth.
    // App queries CMD_GET_SETTINGS (0x22) on connect; board replies with node addr + gateway_mode.
    listen<BoardSettings>('board-sync', (event) => {
      applyBoardSync(event.payload);
    }).then(fn => unlisteners.push(fn));

    // v0.3.6 — Gateway daemon status (radiodoge-cli daemon spawned/stopped)
    listen<{ online: boolean }>('gateway-status', (event) => {
      setGatewayOnline(event.payload.online);
    }).then(fn => unlisteners.push(fn));

    // v0.3.7 — Address conflict notification from board (0x25)
    //
    // The board emits this for *every* packet it hears from a node using its own
    // address, not once per conflict. Switching tabs unconditionally therefore
    // dragged the user to the Mesh tab on every such packet — repeatedly, and
    // out of whatever they were typing. Switch only on the transition into the
    // conflicted state; the warning itself stays visible via the flag.
    listen<{ detected: boolean }>('addr-conflict', (event) => {
      if (event.payload.detected) {
        const wasAlreadyConflicted = connection.addrConflict;
        setAddrConflict(true);
        if (!wasAlreadyConflicted) {
          activeTab = 'mesh';
        }
      }
    }).then(fn => unlisteners.push(fn));

    // Keyboard listener (Ctrl+Shift+D, tab shortcuts, Konami code)
    window.addEventListener('keydown', handleKeydown);

    // Cleanup all listeners on component destroy
    return () => {
      unlisteners.forEach(fn => fn());
      setClipboardNotifier(null);
      window.removeEventListener('keydown', handleKeydown);
    };
  });
</script>

<!-- Confetti overlay (renders above everything else) -->
<Confetti bind:this={confetti} />

<!-- Debug Console (hidden by default, toggle via Ctrl+Shift+D or footer button) -->
<DebugConsole bind:visible={debugVisible} />

<!-- App notice: clipboard failures and the secret-clear countdown -->
{#if notice}
  <div class="app-notice {notice.kind}" role={notice.kind === 'error' ? 'alert' : 'status'} aria-live="polite">
    {notice.kind === 'error' ? '⚠️' : '📋'} {notice.text}
  </div>
{/if}

<!-- Konami code Easter egg toast 🐕 -->
{#if konamiActivated}
  <div
    class="konami-activated"
    style="
      position: fixed;
      bottom: 48px;
      left: 50%;
      transform: translateX(-50%);
      background: linear-gradient(135deg, var(--doge-yellow), var(--doge-orange));
      color: #000;
      font-weight: 700;
      padding: 14px 28px;
      border-radius: 50px;
      font-size: var(--fs-md);
      z-index: 9999;
      box-shadow: 0 4px 24px rgba(245, 197, 24, 0.5);
      max-width: 92vw;
      text-align: center;
      animation: slide-up 0.3s ease;
    "
    role="status"
    aria-live="assertive"
  >
    {konamiMessage}
  </div>
{/if}

<!-- App shell -->
<div class="app-shell">
  <!-- Navigation bar (sticky top) -->
  <div class="app-body">
  <NavBar {activeTab} onTabChange={handleTabChange} />

  <!-- Tab content area (scrollable) -->
  <main class="app-main" aria-label="Main content">
    {#if activeTab === 'connect'}
      <ConnectionPanel />
    {:else if activeTab === 'dashboard'}
      <Dashboard />
    {:else if activeTab === 'wallet'}
      <WalletTab />
    {:else if activeTab === 'send'}
      <SendTab onTriggerConfetti={triggerConfetti} />
    {:else if activeTab === 'receive'}
      <ReceiveTab />
    {:else if activeTab === 'history'}
      <HistoryTab />
    {:else if activeTab === 'mesh'}
      <MeshTab />
    {:else if activeTab === 'addrbook'}
      <div class="tab-page">
        <AddressBook />
      </div>
    {:else if activeTab === 'gateways'}
      <GatewaysTab />
    {:else if activeTab === 'settings'}
      <SettingsTab />
    {/if}
  </main>
  </div>

  <!-- Status bar (bottom) — responsive, truncates long device paths -->
  <footer class="app-footer">
    <!-- Left: version + connection info (truncates to fit) -->
    <div class="footer-left">
      <span class="footer-version">RadioDoge v{APP_VERSION}</span>
      <span class="footer-sep" aria-hidden="true">|</span>
      {#if connection.isConnected}
        <span class="footer-port">
          🟢 {connection.portName}{connection.nodeAddress != null
            ? ` · ${connection.nodeAddress.region}.${connection.nodeAddress.community}.${connection.nodeAddress.node}`
            : ''}
        </span>
        <span class="footer-stats">↑{connection.stats?.packetsSent ?? 0} ↓{connection.stats?.packetsReceived ?? 0}</span>
      {:else}
        <span class="footer-disconnected">🔴 Not connected</span>
      {/if}
    </div>
    <!-- Right: debug toggle + slogan (slogan hidden on narrow screens) -->
    <div class="footer-right">
      <button
        onclick={toggleDebugConsole}
        aria-label="Toggle debug console"
        title="Toggle Debug Console (Ctrl+Shift+D)"
        class="debug-toggle"
        class:on={debugVisible}
      >
        🐛
      </button>
      <span class="footer-slogan">such decentralize. wow 🐕</span>
    </div>
  </footer>
</div>

<style>
  /* ── App shell ───────────────────────────────────────────────────────────── */
  .app-shell {
    display: flex;
    flex-direction: column;
    /* 100svh = small viewport height: accounts for dynamic browser chrome on
       mobile while falling back to 100vh on older engines. Tauri Android fills
       the full window so both values are equivalent, but svh is explicit. */
    height: 100vh;
    height: 100svh;
    height: 100dvh; /* dynamic viewport height: adjusts as Android chrome shows/hides */
    background: var(--doge-dark);
    overflow: hidden;
  }

  .app-body {
    flex: 1;
    display: flex;
    min-height: 0;
  }

  @media (max-width: 860px) {
    .app-body { flex-direction: column; }
  }

  .app-main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    /* Ensure -webkit-overflow-scrolling: touch for smooth inertia on Android */
    -webkit-overflow-scrolling: touch;
  }

  /* ── Bottom status bar ───────────────────────────────────────────────────── */
  .app-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 28px;
    height: auto;
    background: var(--doge-nav);
    border-top: 1px solid var(--doge-border);
    padding: 3px clamp(8px, 3vw, 16px);
    padding-bottom: max(3px, env(safe-area-inset-bottom, 0px));
    gap: clamp(4px, 1.5vw, 8px);
    font-size: clamp(0.6rem, 1.8vw, 0.7rem);
    color: var(--doge-subtle);
    flex-shrink: 0;
    overflow: hidden; /* never let footer grow and push content out */
  }

  /* Left group takes all available space; overflowing text gets ellipsis */
  .footer-left {
    display: flex;
    align-items: center;
    gap: clamp(4px, 1.5vw, 8px);
    flex: 1 1 0;
    min-width: 0; /* critical: allows flex children to shrink below content size */
    overflow: hidden;
  }

  .footer-version {
    white-space: nowrap;
    flex-shrink: 0;
  }

  .footer-sep {
    flex-shrink: 0;
    opacity: 0.4;
  }

  /* The device path span — this is the one that must truncate */
  .footer-port {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
    flex: 1 1 0;
    color: var(--doge-neon);
  }

  .footer-stats {
    white-space: nowrap;
    flex-shrink: 0;
    opacity: 0.8;
  }

  .footer-disconnected {
    white-space: nowrap;
    flex-shrink: 0;
  }

  /* Right group: debug button + slogan — shrinks but never overflows left */
  .footer-right {
    display: flex;
    align-items: center;
    gap: clamp(4px, 1.5vw, 8px);
    flex-shrink: 0;
    margin-left: clamp(4px, 1.5vw, 8px);
  }

  .footer-slogan {
    white-space: nowrap;
    color: var(--doge-yellow);
    font-style: italic;
  }

  /* Hide slogan on phones narrower than 520px — it's just flavour text */
  @media (max-width: 520px) {
    .footer-slogan { display: none; }
  }
  .debug-toggle {
    background: transparent; border: 1px solid transparent; border-radius: 4px;
    color: var(--doge-subtle); cursor: pointer; font-size: var(--fs-2xs);
    padding: 2px 7px; font-family: var(--font-mono); transition: all 0.15s; flex-shrink: 0;
  }
  .debug-toggle:hover { color: var(--doge-text); }
  .debug-toggle.on { background: rgba(245, 197, 24, 0.15); border-color: var(--doge-yellow); color: var(--doge-yellow); }
  .debug-toggle:focus-visible { outline: 2px solid var(--focus-ring); outline-offset: 1px; }

  .app-notice {
    position: fixed;
    bottom: 48px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 9998;
    max-width: min(92vw, 560px);
    padding: 10px 16px;
    border-radius: 10px;
    font-size: var(--fs-sm);
    background: var(--doge-card);
    color: var(--doge-text);
    border: 1px solid var(--doge-border);
    box-shadow: 0 4px 18px rgba(0, 0, 0, 0.35);
  }
  .app-notice.ok { border-color: var(--doge-neon); }
  .app-notice.error { border-color: var(--doge-red); }
</style>
