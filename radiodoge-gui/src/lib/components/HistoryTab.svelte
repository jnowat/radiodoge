<script lang="ts">
  import EmptyState from './EmptyState.svelte';
  import { errorMessage } from '$lib/errors';
  /**
   * History tab — show last 50 transaction history entries.
   * v0.3.6: Loaded from local JSON via Rust `get_history` command.
   * Much history. Very blockchain. Wow.
   */

  import { invoke } from '@tauri-apps/api/core';
  import { onMount, onDestroy } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import type { AddressBookEntry, TxHistoryEntry, TxInclusion } from '$lib/types';
  import { formatDateTime } from '$lib/types';
  import { historyToCsv, saveTextFile, timestampedName } from '$lib/exportFile';
  import { copyText } from '$lib/clipboard';

  let history = $state<TxHistoryEntry[]>([]);
  let isLoading = $state(false);
  let loadError = $state<string | null>(null);

  async function loadHistory() {
    isLoading = true;
    loadError = null;
    try {
      history = await invoke<TxHistoryEntry[]>('get_history');
    } catch (e: unknown) {
      loadError = e instanceof Error ? e.message : errorMessage(e);
    } finally {
      isLoading = false;
    }
  }

  onMount(() => {
    loadHistory();
  });

  // Reload history whenever a transaction is sent so the list updates
  // without requiring a manual Refresh click.
  const _txSentListener = listen<string>('transaction-sent', () => { loadHistory(); });
  onDestroy(() => { _txSentListener.then(fn => fn()); });

  // ── CSV export ───────────────────────────────────────────────────────────
  let exportNote = $state<string | null>(null);
  async function exportCsv() {
    exportNote = null;
    try {
      const name = timestampedName('history', 'csv');
      const how = await saveTextFile(name, historyToCsv(history), 'text/csv', 'RadioDoge transaction history');
      exportNote = how === 'shared'
        ? `Shared ${history.length} transaction${history.length === 1 ? '' : 's'}.`
        : `Saved ${history.length} transaction${history.length === 1 ? '' : 's'} to Downloads/${name}`;
    } catch (e: unknown) {
      exportNote = `Export failed: ${errorMessage(e)}`;
    }
    setTimeout(() => (exportNote = null), 5000);
  }

  function statusColor(status: string): string {
    return status === 'sent' ? 'var(--doge-neon)' : 'var(--doge-red)';
  }

  function statusIcon(status: string): string {
    return status === 'sent' ? '✅' : '❌';
  }

  // ── Lightweight SPV inclusion check ──────────────────────────────────────
  let verifyTxid = $state('');
  let verifying = $state(false);
  let verifyResult = $state<TxInclusion | null>(null);
  let verifyError = $state<string | null>(null);

  async function verifyTx() {
    const txid = verifyTxid.trim();
    verifyResult = null;
    verifyError = null;
    if (!/^[0-9a-fA-F]{64}$/.test(txid)) {
      verifyError = 'Enter a valid 64-hex-character transaction id.';
      return;
    }
    verifying = true;
    try {
      verifyResult = await invoke<TxInclusion>('verify_tx_inclusion', { txid });
    } catch (e: unknown) {
      verifyError = e instanceof Error ? e.message : errorMessage(e);
    } finally {
      verifying = false;
    }
  }

  let copiedTx = $state<Record<number, boolean>>({});
  async function copyAddr(addr: string, idx: number) {
    try {
      if (!(await copyText(addr))) return;
      copiedTx[idx] = true;
      setTimeout(() => { copiedTx[idx] = false; }, 1500);
    } catch { /* sandboxed / permission denied — fail silently */ }
  }

  let bookNotes = $state<Record<number, string>>({});
  let bookBusy = $state<Record<number, boolean>>({});

  async function saveHistoryAddr(addr: string, memo: string | undefined, idx: number) {
    bookNotes[idx] = '';
    bookBusy[idx] = true;
    try {
      const raw = await invoke<AddressBookEntry[]>('load_address_book');
      const entries = raw ?? [];
      if (entries.some((e) => e.address === addr)) {
        bookNotes[idx] = 'Already in Address Book';
        return;
      }
      const label = (memo?.trim() || `History ${addr.slice(0, 6)}…${addr.slice(-4)}`).slice(0, 64);
      const entry: AddressBookEntry = {
        id: String(Date.now()),
        label,
        address: addr,
        createdAt: Math.floor(Date.now() / 1000),
        notes: memo?.trim() || undefined,
      };
      await invoke('save_address_book', { entries: [entry, ...entries] });
      bookNotes[idx] = `Saved as "${label}"`;
    } catch (e: unknown) {
      bookNotes[idx] = errorMessage(e);
    } finally {
      bookBusy[idx] = false;
    }
  }
</script>

<div class="tab-page">

  <!-- ── Header ──────────────────────────────────────────────────────────── -->
  <div class="tab-header">
    <div>
      <h2 class="tab-title">📜 Transaction History</h2>
      <p class="tab-sub">
        Last {history.length} transactions sent from this device. Much records. Very immutable.
      </p>
    </div>
    <div style="display: flex; gap: 8px; flex-wrap: wrap; justify-content: flex-end;">
      <button
        onclick={exportCsv}
        disabled={history.length === 0}
        class="btn-ghost"
        title={history.length === 0 ? 'No transactions to export yet' : 'Export the history as a CSV file (opens in Excel, Sheets, etc.)'}
        style="font-size: var(--fs-sm);"
      >
        ⬇ Export CSV
      </button>
      <button
        onclick={loadHistory}
        disabled={isLoading}
        class="btn-ghost"
        title="Refresh transaction history from local storage"
        style="font-size: var(--fs-sm);"
      >
        {isLoading ? '⏳ Loading...' : '↺ Refresh'}
      </button>
    </div>
  </div>
  {#if exportNote}
    <p role="status" style="margin: -8px 0 12px 0; font-size: var(--fs-xs); color: {exportNote.startsWith('Export failed') ? 'var(--doge-red)' : 'var(--doge-neon)'};">
      {exportNote}
    </p>
  {/if}

  <!-- ── SPV inclusion check ─────────────────────────────────────────────── -->
  <div class="card-doge" style="padding: 14px 16px; margin-bottom: 20px;">
    <div style="font-size: var(--fs-base); font-weight: 700; margin-bottom: 4px;">🔎 Verify a transaction on-chain</div>
    <p style="margin: 0 0 10px 0; color: var(--doge-muted); font-size: var(--fs-sm);">
      Lightweight SPV check via your node or a public API — confirm a txid is mined and how deep, no full node needed.
    </p>
    <div style="display: flex; gap: 8px; flex-wrap: wrap;">
      <input
        bind:value={verifyTxid}
        placeholder="Transaction id (64 hex characters)"
        class="mono"
        aria-label="Transaction id to verify"
        style="flex: 1; min-width: 240px; font-size: var(--fs-sm); padding: 8px 10px; background: var(--doge-dark); border: 1px solid var(--doge-border); border-radius: 6px; color: var(--doge-text);"
        onkeydown={(e) => { if (e.key === 'Enter') verifyTx(); }}
      />
      <button onclick={verifyTx} disabled={verifying} class="btn-doge" style="font-size: var(--fs-sm);">
        {verifying ? '⏳ Checking…' : 'Verify'}
      </button>
    </div>
    {#if verifyError}
      <div style="margin-top: 10px; color: var(--doge-red); font-size: var(--fs-sm);" role="alert">❌ {verifyError}</div>
    {/if}
    {#if verifyResult}
      <div style="margin-top: 10px; font-size: var(--fs-sm);" role="status">
        {#if verifyResult.confirmed}
          <div style="color: var(--doge-neon); font-weight: 600;">
            ✅ Confirmed — {verifyResult.confirmations} confirmation{verifyResult.confirmations === 1 ? '' : 's'}
          </div>
          {#if verifyResult.blockHeight !== null}
            <div style="color: var(--doge-muted);">Block height: {verifyResult.blockHeight}</div>
          {/if}
          {#if verifyResult.blockHash}
            <div class="mono" style="color: var(--doge-subtle); overflow-wrap: anywhere;">Block: {verifyResult.blockHash}</div>
          {/if}
        {:else}
          <div style="color: var(--doge-red);">⏳ Not yet confirmed — unconfirmed or unknown to the explorer.</div>
        {/if}
      </div>
    {/if}
  </div>

  <!-- ── Error ─────────────────────────────────────────────────────────────── -->
  {#if loadError}
    <div style="
      padding: 12px 16px;
      background: rgba(255, 68, 68, 0.1);
      border: 1px solid rgba(255, 68, 68, 0.3);
      border-radius: 8px;
      color: var(--doge-red);
      font-size: var(--fs-base);
      margin-bottom: 20px;
    " role="alert">
      ❌ {loadError}
    </div>
  {/if}

  <!-- ── Empty state ───────────────────────────────────────────────────────── -->
  {#if !isLoading && history.length === 0}
    <EmptyState size="lg" icon="📭" title="No transactions yet" hint="Send your first Dogecoin over LoRa from the Send tab! Much potential. Very future. Wow." />

  {:else}
    <!-- ── Transaction list ──────────────────────────────────────────────── -->
    <div style="display: flex; flex-direction: column; gap: 10px;">
      {#each history as entry, i}
        <div
          class="card-doge"
          style="padding: 14px 16px;"
          aria-label="Transaction to {entry.toAddress}"
        >
          <div style="display: flex; align-items: flex-start; justify-content: space-between; gap: 12px; flex-wrap: wrap;">

            <!-- Left: status + amount -->
            <div style="display: flex; align-items: center; gap: 10px; flex-shrink: 0;">
              <span style="font-size: var(--fs-lg);" title="Status: {entry.status}">{statusIcon(entry.status)}</span>
              <div>
                <div style="font-family: var(--font-mono); font-weight: 700; font-size: var(--fs-md); color: var(--doge-yellow);">
                  {entry.amountDoge.toFixed(8)} DOGE
                </div>
                <div style="font-size: var(--fs-xs); color: {statusColor(entry.status)}; font-weight: 600; text-transform: uppercase;">
                  {entry.status}
                </div>
              </div>
            </div>

            <!-- Right: timestamp -->
            <div
              style="font-size: var(--fs-xs); color: var(--doge-subtle); text-align: right; flex-shrink: 0;"
              title={new Date(entry.timestamp * 1000).toISOString()}
            >
              {formatDateTime(entry.timestamp)}
            </div>
          </div>

          <!-- Recipient address -->
          <div style="
            display: flex;
            align-items: center;
            gap: 6px;
            margin-top: 10px;
            background: var(--doge-dark);
            border: 1px solid var(--doge-border);
            border-radius: 6px;
            padding: 6px 10px;
          ">
            <span style="font-size: var(--fs-2xs); color: var(--doge-muted); flex-shrink: 0;">→</span>
            <span
              class="mono"
              style="flex: 1; font-size: var(--fs-xs); color: var(--doge-text); overflow: hidden; text-overflow: ellipsis; white-space: nowrap;"
              title={entry.toAddress}
            >
              {entry.toAddress}
            </span>
            <button
              onclick={() => copyAddr(entry.toAddress, i)}
              class="btn-ghost"
              title="Copy recipient address"
              style="padding: 2px 8px; font-size: var(--fs-2xs); flex-shrink: 0;"
            >
              {copiedTx[i] ? '✅' : '📋'}
            </button>
            <button
              type="button"
              onclick={() => void saveHistoryAddr(entry.toAddress, entry.memo, i)}
              disabled={!!bookBusy[i]}
              class="btn-ghost"
              title="Save recipient to the Address Book"
              style="padding: 2px 8px; font-size: var(--fs-2xs); flex-shrink: 0;"
            >
              {bookBusy[i] ? '…' : 'Save'}
            </button>
          </div>
          {#if bookNotes[i]}
            <p style="margin: 4px 0 0 0; font-size: var(--fs-2xs); color: var(--doge-muted);">{bookNotes[i]}</p>
          {/if}

          <!-- Memo (if any) -->
          {#if entry.memo}
            <div style="
              margin-top: 6px;
              font-size: var(--fs-xs);
              color: var(--doge-muted);
              font-style: italic;
              padding-left: 4px;
            ">
              💬 {entry.memo}
            </div>
          {/if}
        </div>
      {/each}
    </div>

    <p style="text-align: center; color: var(--doge-subtle); font-size: var(--fs-xs); margin-top: 16px;">
      Showing {history.length} most recent transactions · Stored locally · Much transparent. Such doge.
    </p>
  {/if}
</div>
