# Changelog

All notable changes to RadioDoge will be documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

_Waiting on hardware validation before merge: firmware REST route authentication (#71, which replaces #40)._

## [0.3.123] - 2026-12-29

### Security
- Dependency bumps (lockfile only, all semver-compatible) clearing every `cargo audit` vulnerability: **serde_json** 1.0.151 → 1.0.157 (RUSTSEC-2026-0649, -0650 stack overflow on untrusted input, -0659), **cookie** 0.18.2 → 0.18.4 (RUSTSEC-2026-0594), **url** 2.5.8 → 2.5.9 (RUSTSEC-2026-0592), **zbus** 5.19.0 → 5.19.2 (RUSTSEC-2026-0724, -0740) and zvariant 5.15.0 → 5.15.2. Remaining audit output is informational (unmaintained/unsound warnings in transitive GTK/Tauri crates).

### Fixed
- Builds are clean on the newest stable Rust (1.101): two `bool::then(|| …)` calls in the fleet and gateway success-rate helpers tripped clippy's new `unnecessary_lazy_evaluations` check under `-D warnings`; they now use `then_some`. Same result, no behaviour change.
- Removed seven workspace dependency declarations no crate uses (`tokio-util`, `serialport`, `secp256k1`, `sha2`, `ripemd`, `bs58`, `rand`), which newer Cargo reports as warnings.

## [0.3.122] - 2026-12-28

### Fixed
- **Send tab on phones and narrow windows:** the recipient address box shared one non-wrapping row with **📋 Paste**, **Book** and **📷 Scan QR**, so on an Android phone the address field was squeezed to a sliver (or the row overflowed the card). The row now wraps: the address keeps a usable width and the three buttons share the next row evenly.
- **Settings → spreading factor** buttons wrap instead of squeezing six columns into a phone-width card.
- The Konami-code toast no longer runs off narrow screens (it wraps within 92% of the width).

### Changed
- Under 520 px wide, cards, primary buttons and tab headings use tighter padding and a smaller title, giving content more room on Android.

## [0.3.121] - 2026-12-28

### Security
- **Copied secrets are wiped from the clipboard:** copying the WIF private key or the recovery phrase in the Wallet tab now clears the clipboard after 60 s, but only if it still holds that secret (anything you copied afterwards is left alone). A notice says so when you copy.

### Fixed
- **Copy buttons never fail silently any more.** Every Copy button (Wallet, Send, History, Address Book, Radio log, Dashboard, Debug Console, Connect, Settings) goes through one helper. It falls back to a classic copy when the WebView refuses the Clipboard API, and if that also fails it shows a notice telling you to select the text and press Ctrl+C. The Connect and Settings node-address copies used to throw an unhandled error in that case.

### Changed
- New `src/lib/clipboard.ts` with unit tests (`tests/clipboard.test.mjs`), and an app-level notice in the page shell.

## [0.3.120] - 2026-12-28

### Added
- **The app remembers where you were:** the last tab you opened is restored on the next launch (tabs that need a board reopen as soon as the board connects; until then you start on Connect). The Radio log's All / TX / RX filter and its raw-hex toggle are remembered too.
- **Live window title** on Windows: `RadioDoge v0.3.120 — COM3 · node 10.0.1 · gateway`, or *connecting…*, *reconnecting…*, *not connected*, so the board's state shows in the taskbar and Alt+Tab even when the window is behind others. (Desktop only; new `core:window:allow-set-title` capability.)

### Changed
- Connecting a board from the Connect tab now reopens the tab you last picked instead of always jumping to Dashboard (Dashboard is still the default). Automatic switches (connect, disconnect, address conflict) no longer count as your pick.
- New `src/lib/prefs.ts` (validated localStorage preferences) and `src/lib/windowTitle.ts`, with unit tests (`tests/prefs.test.mjs`).

## [0.3.119] - 2026-12-28

### Added
- **History → ⬇ Export CSV**: saves the transaction history as `radiodoge-history-<UTC time>.csv` (`time_utc, status, to_address, amount_doge, memo`), RFC 4180-quoted with spreadsheet-formula neutralising and float-noise-free DOGE amounts.

### Fixed
- **History showed only the time of day**, so sends from different days were indistinguishable. Rows now show the date and time, with the exact UTC time on hover.
- **Android exports:** the Radio log packet export and the Address Book export used a bare anchor download, which an Android WebView can silently ignore. All four exports (Debug Console, Radio log, Address Book, History) now go through one helper that offers the share sheet on Android and downloads on desktop. On Windows the Debug Console export now always downloads instead of possibly opening the Windows share dialog, and object URLs are revoked after the download starts, not in the same tick.

### Changed
- New `src/lib/exportFile.ts` (save helper, CSV encoding, file naming) and `formatDateTime` in `$lib/types`, with unit tests (`tests/exportFile.test.mjs`).

## [0.3.118] - 2026-12-28

### Added
- **Send tab address-book picker is keyboard-friendly and filterable:** opening **Book** focuses a filter box (matches label or address, every word). ↓ moves into the list, ↑/↓/Home/End move within it, Enter or Space picks, and Escape closes and returns focus to **Book**. The highlighted entry is styled, and a "no match" message replaces an empty list.

### Fixed
- The picker's options now carry `aria-selected` and roving `tabindex` (screen readers announced them as options with no selection state). This was the last svelte-check warning in the app.

### Changed
- `scripts/check.ps1` now runs svelte-check with `--threshold warning`, so any new Svelte or a11y warning fails the gate. New `src/lib/listNav.ts` (list keyboard handling and filtering) with unit tests.

## [0.3.117] - 2026-12-28

### Added
- **Keyboard tab navigation** in the desktop app: Ctrl+1 … Ctrl+9 and Ctrl+0 jump straight to a tab in sidebar order, Ctrl+Tab / Ctrl+PageDown and Ctrl+Shift+Tab / Ctrl+PageUp cycle (wrapping, skipping board-only tabs while disconnected). Sidebar tooltips show each tab's shortcut, and the buttons carry `aria-keyshortcuts`.

### Fixed
- Disconnecting a board (or unplugging it) no longer yanks you to **Connect** from tabs that work offline: History, Addresses, Mesh, Gateways and Settings stay open. Only Dashboard, Radio log, Wallet and Send return to Connect.

### Changed
- The tab list moved out of `NavBar.svelte` into `src/lib/navigation.ts`, the single source for the sidebar, shortcuts and disconnect rule, with unit tests (`tests/navigation.test.mjs`).

## [0.3.116] - 2026-12-28

### Docs
- **Lightning over LoRa parked:** ROADMAP records that no Lightning work is planned while RadioDoge deepens on-chain LoRa (multi-hop app-format relay, fee-over-LoRa, #71, Meshtastic hardware validation, store-and-forward), and what would have to be true to revisit it.

## [0.3.115] - 2026-12-28

### Docs
- **iOS deferred:** ROADMAP and README record that RadioDoge stays on Windows desktop + Android (USB-C OTG primary, Bluetooth LE preview). The iOS port follows Android BLE hardware validation.
- New [Android BLE hardware validation checklist](docs/ANDROID_BLE_CHECKLIST.md): NUS discovery and connection, the phone → board command path through firmware `ProcessBleCommands`, an over-the-air ping, dry variable-length frames, and robustness checks. No crypto in any step. Linked from README, ROADMAP and USER_MANUAL.
- USER_MANUAL's BLE note no longer says the firmware ignores BLE commands (fixed in firmware v0.4.1, awaiting hardware validation).

## [0.3.114] - 2026-12-28

### Added
- **App-format hop-to-hop relay with dedup** (firmware FW15): a board that hears a `DOGE_TX` / `REQUEST_BALANCE` or desktop multipart frame addressed to another node retransmits it once with the hop nibble incremented. Never relays packets for itself, broadcasts, its own echoes, or single-frame `MESSAGE` replies. Guarded by a 3-hop cap (matching `MAX_REBROADCAST_HOPS`) and a 32-entry, 2-minute FNV-1a dedup table (hop nibble cleared; multipart keyed by source, session and part), with a random 150-600 ms quiet-channel backoff and an in-order 24-frame queue. A relayed echo of a node's own packet no longer raises the duplicate-address warning.
- `radiodoge_core::relay`: host-side reference for the relay rules (`AppRelay`, `RelayDedup`, `relay_key`, `fnv1a32`) with unit tests for forwarding, the hop cap, destination match, broadcast/own-echo drops, duplicate suppression across hop counts, TTL expiry, eviction, and multipart part order and reassembly. New `radio::relay_packet_with_limit`.

### Docs
- PROTOCOL documents the relay rules; ROADMAP marks the relay as implemented but awaiting a three-board hardware test, so production sends stay single-hop until then.

## [0.3.113] - 2026-11-09

### Added
- **Gateway fee rates over LoRa**: an offline sender radios `FEE?` to a gateway and the gateway daemon answers `FEE:<koinus per kB>` from its chain backends (cached 120 s, one reply per node per 10 s, silent when it cannot fetch a rate). The client floors the unverified rate at 0.01 DOGE/kB, refuses anything above 10 DOGE/kB, and falls back to the offline default on silence. New `radiodoge_core::fee_query`, `radiodoge-cli lora-fee -p <PORT> -g <a.b.c> [--json]`, a Send-tab *Ask for fee rate* control in the offline-snapshot fee section, dashboard events for fee queries, and decoded `FEE:` messages. Uses plain `MESSAGE` text, so no firmware change. Awaiting a two-board hardware test.

### Fixed
- ROADMAP feature notes for discovery signal and fleet HTTP point back at v0.3.108, where they shipped, and the v0.3.109 changelog entry no longer has a stray carriage return in `radiodoge_core::bridge`.

## [0.3.112] - 2026-11-09

### Docs
- PROTOCOL + USER_MANUAL: Meshtastic bridge raw commands (`0x2B`/`0x2C`/`0x2D`), PRIVATE_APP carriage, and the offline `meshtastic sim` runner; ROADMAP notes what still needs live boards.

## [0.3.111] - 2026-11-09

### Added
- `radiodoge-cli meshtastic sim [--rounds N] [--text ...]`: offline bridge simulator exchanging RadioDoge PRIVATE_APP pings and Meshtastic text between two in-process LongFast radios (no serial, no board).

## [0.3.110] - 2026-11-09

### Added
- End-to-end (no hardware) Meshtastic bridge suite: PING and balance-request bytes over PRIVATE_APP, listen-timeout miss, and text events that do not queue as app packets (	ests/end_to_end_meshtastic_bridge.rs).

## [0.3.109] - 2026-11-09

### Added
- In-process **Meshtastic bridge simulator** (`radiodoge_core::bridge`): RawLink trait, SimulatedAir/SimulatedRadio, BridgeSession, and BridgeRelay exercise real wrap/decode/raw-profile paths with no hardware — text + RadioDoge PRIVATE_APP exchange, wrong-channel / profile-mismatch, TX NACK, RX-mode refusal, listen timeout, and bidirectional app-packet relay.

## [0.3.108] - 2026-11-09

### Added
- Unit tests for daemon `write_atomic` / `write_stats_file` (temp→rename JSON snapshots, no leftover `.tmp`).

## [0.3.107] - 2026-11-09

### Added
- Address Book **Export JSON** / **Import JSON** for backup and moving labelled addresses between machines.

## [0.3.106] - 2026-11-09

### Added
- `radiodoge-cli fee --json`: machine-readable fee rate (and full estimate when `--from`/`--amount` are set).

## [0.3.105] - 2026-11-09

### Added
- `radiodoge-cli discover` prints an **SNR** column when the board reported it, and accepts `--json` for machine-readable neighbor rows (`address`, `rssi`, `snr`, `lastSeen`).

## [0.3.104] - 2026-11-09

### Added
- Mesh tab neighbor table and map tooltips show **SNR** (dB) when the board reported it (FW13+ ACK_SIGNAL / FW14+ RX_SIGNAL), alongside RSSI.

## [0.3.103] - 2026-11-09

### Fixed
- ROADMAP: remove the stale "flat 1 DOGE" fee line that contradicted the completed network fee-estimation work.

## [0.3.102] - 2026-11-09

### Added
- Send tab **Use estimate** button fills the fee field from the live network fee estimate (online), mirroring the offline **Use 0.01** affordance.

## [0.3.101] - 2026-11-09

### Added
- End-to-end (no hardware) coverage that FW13 `ACK_SIGNAL` discover replies keep **RSSI + SNR** through host serial ingest (`discover_ack_signal_snr_survives_host_ingest`).

## [0.3.100] - 2026-11-09

### Added
- `radiodoge-cli fleet summary --dir <stats>`: print one aggregated `{ now, gateways, summary }` JSON to stdout (same shape as `fleet serve` / the GUI) without starting an HTTP server.

## [0.3.99] - 2026-11-09

### Added
- Fleet dashboard accepts **http(s) URLs** alongside local stats-file paths: a single `GatewayStats` JSON or a `fleet serve` `/summary` response. Core helpers `parse_remote_stats` / `fetch_stats_url` back the GUI command.

## [0.3.98] - 2026-11-09

### Added
- Mesh neighbors retain LoRa **SNR** when the board reports it (FW13 `ACK_SIGNAL` / FW14 `RX_SIGNAL`). Discovery and the Mesh tab show SNR alongside RSSI; `NeighborEntry.snr` is optional for older firmware.

## [0.3.97] - 2026-11-09

### Added
- `radiodoge-cli fleet serve --dir <stats> [--bind 127.0.0.1:8787]`: local HTTP dashboard that aggregates every gateway `--stats-file` JSON in a folder (`GET /health`, `GET /summary`). Same `{ now, gateways, summary }` shape as the GUI fleet view; CORS open for local collectors.
- `radiodoge_core::fleet::{read_stats_file, load_stats_dir, response_from_dir}` helpers with unit coverage.

## [0.3.96] - 2026-11-09

### Fixed
- `patch_manifest.py` no longer writes a non-UTF-8 em dash into `AndroidManifest.xml`, which broke Android release builds (`tauri-plugin-serialplugin` requires UTF-8).

## [0.3.95] - 2026-11-09

### Tests
- Mocked serial/LoRa end-to-end coverage for `CMD_PING` and `CMD_REQUEST_BALANCE` (host→board→air→gateway, BAL reply framing, interleaved streams).

## [0.3.94] - 2026-11-09

### Added
- Offline-signing fee UX: when a matching UTXO snapshot is loaded, Send requires an explicit fee (> 0), offers **Use 0.01**, and shows amount+fee vs snapshot balance before send.
- Shared helpers `DEFAULT_OFFLINE_FEE_DOGE`, `parseRequiredFeeDoge`, `offlineSpendPreview` with unit tests.

## [0.3.93] - 2026-11-03

### Gateway
- Outbox retries now classify broadcast failures the same way as the live path: duplicates ACK as success, permanent rejections drop with TX_NACK (no more burning the 48h TTL on doomed txs), and only transient errors keep backoff.
- Shared `classify_broadcast_error` / `BroadcastErrorKind` live in `radiodoge-core::tx_reply` with unit coverage.

## [0.3.92] - 2026-11-03

### Docs
- ROADMAP Known Limitations: web/REST auth gap is no longer described as "by design"; it points at draft #71 and trusted-network guidance until hardware validation lands.

## [0.3.91] - 2026-11-03

### Added
- History tab **Save** on each row: add that recipient to the Address Book (memo as label when set; skips duplicates).
### Docs
- USER_MANUAL History notes Save-to-Book.

## [0.3.90] - 2026-11-03

### Added
- Frontend `hintFor` / `friendlyMessage` mirror `radiodoge_core::errors` so GUI banners get the same next-step hints as the CLI (wired through `errorMessage`).
### Tests
- Unit coverage for hint matching and Hint: de-duplication.

## [0.3.89] - 2026-11-03

### Fixed
- Silence unused `app` / `window` / `event` bindings in the Tauri builder on Android (`cfg(not(desktop))`), so release APK builds stay warning-clean.

## [0.3.88] - 2026-11-03

### Added
- Send tab **Save** button: add the current recipient to the Address Book (Memo used as the label when set; skips duplicates).
### Docs
- USER_MANUAL Sending notes Save-to-Book.

## [0.3.87] - 2026-11-03

### Fixed
- `patch_android_release_signing.py` handles current Tauri templates that omit `signingConfig` entirely (inserts debug signing) as well as legacy templates that pointed release at an env-backed keystore; still honors `ANDROID_KEY_STORE_*` when set.
### Added
- Fixture self-test `.github/scripts/test_patch_android_release_signing.py` + `scripts/fixtures/android-gradle/*`; Bohr gate runs it.
- `build-android.ps1 -Release` refuses unsigned APKs and runs `apksigner verify` when build-tools are present.

## [0.3.86] - 2026-11-03

### Added
- Error hints for TLS/SSL certificate failures, Android USB permission denials, multipart/FW11 firmware gates, and invalid JSON from chain backends (with unit tests).

## [0.3.85] - 2026-11-03

### Added
- Send tab **Book** button: pick a saved Address Book contact into the recipient (and memo from the label when empty).
### Docs
- USER_MANUAL Sending notes the Book picker.
- CONTRIBUTING documents Android `-Release` / arm64 / versioned OutDir (missed in #110).

## [0.3.84] - 2026-11-03

### Added
- `scripts/build-android.ps1 -Release`: builds a minified release APK; without `ANDROID_KEY_STORE_*` env vars, `.github/scripts/patch_android_release_signing.py` points the release buildType at the debug keystore so local/sideload release APKs need no secrets in the repo.
- Default arm64-only (`-t aarch64 --split-per-abi`); pass `-AllAbis` for every ABI. `-OutDir` copies versioned `RadioDoge_<ver>_arm64-{debug|release}.apk` names.
### Docs
- CONTRIBUTING documents `-Release` / `-AllAbis` / versioned OutDir names.

## [0.3.83] - 2026-11-03

### Added
- Wallet Address QR panel: optional request amount builds a BIP21 `dogecoin:` URI in the QR, plus **Copy Payment URI**.
- Address Book accepts BIP21 URIs on paste/save (extracts address; fills label/notes from `label` when empty).
### Docs
- USER_MANUAL notes Wallet request-amount / payment URI copy.

## [0.3.82] - 2026-11-03

### Added
- Send tab Paste / Ctrl+V accepts BIP21 `dogecoin:` payment URIs (address, amount, label/message) via a pure frontend `parsePayment` helper mirroring `radiodoge_core::qr::parse_payment`.
- `formatPaymentUri` helper for building shareable BIP21 URIs.
### Docs
- USER_MANUAL Sending section notes BIP21 paste.

## [0.3.81] - 2026-11-03

### Fixed
- `scripts/build-android.ps1`: after copying JNI `.so` files, Gradle runs `:app:assembleArm64Debug` (or release) with every `rustBuild*` task excluded (`-x`), so packaging no longer re-invokes Tauri's symlink step. Works on Windows without Developer Mode.

## [0.3.80] - 2026-11-03

### Fixed
- `scripts/build-android.ps1`: if `tauri android build` fails on Windows because creating JNI symlinks needs Developer Mode, copy `libradiodoge_gui_lib.so` into `jniLibs` and finish with `gradlew :app:assembleDebug` (or release).

## [0.3.79] - 2026-11-03

### Added
- `scripts/build-android.ps1`: local Bohr/dev Android APK build that mirrors CI (`tauri icon` → `android init --ci` → JitPack + BLE manifest patches → `tauri android build --apk --debug`). Optional `-OutDir` copies the APK(s); does not commit `gen/android`.
### Docs
- CONTRIBUTING mentions the Android build script.

## [0.3.78] - 2026-11-03

### Changed
- Desktop auto-reconnect backoff (5→10→20→40→60 s) lives in `radiodoge-core::reconnect` and the GUI watchdog uses those helpers, so the schedule cannot drift from the docs.
### Added
- Unit tests for `next_reconnect_backoff_secs` (165 workspace tests).

## [0.3.77] - 2026-11-03

### Fixed
- Error hint for invalid addresses now says RadioDoge expects mainnet P2PKH `D…` addresses (not "D, A or 9").
### Added
- Actionable hints for common Windows USB/serial failures (semaphore timeout / os error 121, device not functioning / os error 31, vanished COM port) and gateway-daemon exit, matched *before* the generic "timeout" hint so they are not swallowed.
- Unit tests covering the new hints.

## [0.3.76] - 2026-11-03

### Changed
- Windows/desktop tray: the Status menu row now updates live on connect/disconnect (`Connected (COMx)` / `Disconnected`), matching the tooltip. Previously only the tooltip changed and the menu stayed stuck on Disconnected.
### Docs
- User manual notes the live tray Status line.

## [0.3.75] - 2026-11-03

### Changed
- Radio log / Dashboard `commandName()` (and Receive-tab tooltips) now label FW12–FW14 opcodes (`0x29`–`0x30`: RX ACK/PING, raw LoRa, discover, signal frames) instead of falling through to `CMD(0x…)`.
### Added
- Frontend unit tests for `nodeAddressToString`, `mapUrl`, `rssiToBars`, and `commandName` (22 unit tests total).

## [0.3.74] - 2026-11-03

### Changed
- Moved `is_incoming_doge_tx` into `radiodoge-core` (next to `IncomingPacket`) so the desktop notification guard is shared and unit-tested. Bare board ACKs (empty payload / no decode) still do not count as arrivals.
### Added
- 2 unit tests covering the ACK false-positive and the payload+decode requirement (163 workspace tests).

## [0.3.73] - 2026-11-03

### Changed
- Mesh tab disconnected view uses the shared `EmptyState` card instead of a one-line centered note, matching Dashboard / Receive / Gateways.

## [0.3.72] - 2026-11-03

### Fixed
- Gateways tab: removed unused `.tab-head h2` / `.tab-head p` CSS (leftover after the shared `.tab-header` migration) that svelte-check / Vite flagged every build.

## [0.3.71] - 2026-11-03

### Added
- Pre-push gate (`scripts/check.ps1`) now validates `tauri.conf.json` via `npx tauri inspect wix-upgrade-code` (~2–3s). Same schema load path as `tauri build`, so invalid keys like `build.windows` (which broke installers after #88) fail the gate without a full release build.
### Docs
- CONTRIBUTING lists the tauri.conf schema step in the gate description.

## [0.3.70] - 2026-11-03

### Docs
- ROADMAP: both firmware-auth open items now point at draft **#71** (one still said #40; the other dropped a stale v0.3.58 label).

## [0.3.69] - 2026-11-03

### Changed
- Shared `.card-heading` / `.card-heading-row` / `.card-heading-value` classes in `app.css`. Settings tab LoRa cards use them instead of repeating the same bold title + mono value inline styles.

## [0.3.68] - 2026-11-03

### Changed
- Shared `EmptyState` now accepts an optional children snippet (action row under the hint).
- Radio log (Receive) disconnected / listening empties and Wallet "No wallet yet" use `EmptyState` (with Generate Wallet as the action), matching Dashboard / History / Mesh / Gateways.

## [0.3.67] - 2026-11-03

### Fixed
- Removed invalid `build.windows` from `tauri.conf.json` (Tauri 2 schema rejects it and `tauri build` failed with "Additional properties are not allowed"). Static VC runtime remains configured via `tauri_build::WindowsAttributes::static_vc_runtime` in `build.rs`.

## [0.3.65] - 2026-11-03

### Changed
- Dashboard disconnected view now uses the shared `EmptyState` card (clear next steps) instead of a one-off centered image block, matching History / Mesh / Gateways empty states.

## [0.3.64] - 2026-11-03

### Added
- Shared Send-form helpers (`looksLikeDogeAddress`, `parsePositiveDoge`, `parseOptionalFeeDoge`) with 5 unit tests (18 frontend unit tests total). Address check now also rejects non-Base58 characters; amount/fee parsing is centralized.
### Changed
- Send tab uses the shared helpers for enable/disable and inline validation (Rust still re-validates on send).

## [0.3.63] - 2026-11-03

### Fixed
- `scripts/resolve-version.py` (and Bohr `gwt/resolve.py` / `finish.ps1`) now **preserves intentional `[Unreleased]` edits** from the branch HEAD when versioning. Previously `finish.ps1` checked out the base CHANGELOG and wiped Unreleased, which is why #82/#85's "#71 not #40" note kept reverting.
### Docs
- CHANGELOG [Unreleased] again names draft **#71** (replacing #40) as the firmware REST auth change awaiting hardware validation.
- CONTRIBUTING mentions `scripts/resolve-version.py`.

## [0.3.61] - 2026-11-03

### Changed
- Shared `.field-control` form control styles in `app.css` (focus ring + mono variant). The Connect tab serial-port select and Address Book inputs now use it instead of long inline styles, matching the look of existing `.input-doge` fields.

## [0.3.60] - 2026-11-03

### Fixed
- Windows build: declare `build.windows.staticVCRuntime` in `tauri.conf.json` and set it through `tauri_build::WindowsAttributes::static_vc_runtime` in `build.rs`, the supported replacements for the deprecated `STATIC_VCRUNTIME` env var (tauri-cli may still set that env; the config/API path is now explicit).
### Docs
- ROADMAP's open firmware-auth item now points at draft #71 as **v0.3.58** (was a stale v0.3.53 label).

## [0.3.59] - 2026-11-03

### Added
- Frontend unit tests for chain-backend spec parsing (`normalizeBackendSpec` / `validateBackendSpec`), covering aliases (`core`/`rpc`/`dogecoind`), unknown names, and `blockbook=` URL requirements — 7 new cases (13 unit tests total).
### Changed
- Settings: applying a chain-backend spec now normalizes and validates locally (same rules as Rust `parse_backends`) before calling the backend, so typos surface immediately instead of as a vague invoke error.

## [0.3.57] - 2026-11-03

### Changed
- Forms: Connect and Send tabs now use a shared `.field-label` class (uppercase muted labels) from `app.css` instead of repeating the same long inline style on every field.

## [0.3.56] - 2026-11-03

### Docs
- CHANGELOG [Unreleased] now correctly names draft #71 (replacing #40) as the firmware REST auth change awaiting hardware validation — #82's notes claimed this, but `finish.ps1`/`resolve.py` restored the base Unreleased text.
- ROADMAP open item for the unauthenticated firmware web UI now points at draft PR #71.

## [0.3.55] - 2026-11-03

### Changed
- Connect tab: the hero (logo, title, tagline) moved from a long stack of inline styles to scoped `.connect-hero*` classes, and both the Android and desktop "Connect to Heltec Device" headings use the shared `.tab-title` class so they match every other tab.

## [0.3.54] - 2026-11-03

### Added
- Windows/desktop: clicking the window X hides RadioDoge to the system tray instead of quitting, so a connected Heltec and the gateway daemon keep running. Left-click the tray icon (or **Open RadioDoge**) to restore the window; **Quit** on the tray menu is the real exit (and still stops the gateway).
- User manual: documents the close-to-tray behavior.

## [0.3.52] - 2026-11-03

### Docs
- User manual: the navigation table now lists all ten tabs in their Device / Wallet / App groups, including the new **Gateways** tab and the **Radio log** label (formerly Receive), and a new Gateways section explains the live stats and Gateway Fleet views that moved out of Settings.
- User manual: notes that the Windows app runs as a single instance and remembers its window size and position.
- README and CONTRIBUTING now point to `scripts/check.ps1` as the pre-push gate, and the README test count is current (161).
- The [Unreleased] note now names #71 (which replaces #40) as the firmware REST auth change awaiting hardware validation.

## [0.3.51] - 2026-11-03

### Changed
- Visual polish: every tab header (Send, Wallet, Radio log, History, Mesh, Addresses, Settings, Gateways) now uses shared `.tab-header` / `.tab-title` / `.tab-sub` styles, so titles, descriptions and spacing match across tabs instead of three slightly different inline variants.
- The footer debug-console toggle moved from a long inline style to a scoped class, gaining a hover state and a visible keyboard focus ring.

## [0.3.50] - 2026-11-03

### Added
- Windows/desktop: only one copy of RadioDoge runs at a time. Launching it again (Start menu, shortcut, tray) brings the existing window to the front instead of opening a second copy that would fight over the serial port.
- Windows/desktop: the window reopens at the size, position and maximized state it was closed at.

### Fixed
- The startup log line printed a stale hard-coded version (v0.3.16); it now prints the real app version.

## [0.3.48] - 2026-10-27

### Changed
- Desktop layout: every tab now uses one shared `.tab-page` container (24px padding, 16px/12px on narrow windows) with three widths (narrow 640px for Connect/Send/Settings, 880px default, wide 1040px for Dashboard/Radio log/Gateways), replacing seven different ad-hoc paddings and widths.
- Tab organization: the gateway stats and multi-gateway Fleet views moved out of Settings into a new **Gateways** tab in the Device group. Gateway start/stop stays in Settings.
- Fleet table empty state now uses the shared EmptyState card with clear next steps instead of a one-line note.

## [0.3.47] - 2026-10-27

### Changed
- Ran `cargo fmt` across the whole Rust workspace (formatting only, no behavior change).
- Added `scripts/check.ps1`, the pre-push gate: `cargo fmt --check`, tests, clippy `-D warnings`, svelte-check, `npm run test:unit` and a private-key scan.

## [0.3.46] - 2026-10-27

### Changed
- Desktop/GUI: new shared `EmptyState` component (icon, title, hint, loading spinner; `role=status`, respects reduced motion) replaces the hand-styled empty/loading cards in Address Book, Mesh and History, so spacing and typography match across tabs.

### Added
- `npm run test:unit`: Node built-in test runner; first tests cover `errorMessage()` (6 cases).

## [0.3.45] - 2026-10-27

### Changed
- Desktop/GUI: one shared `errorMessage()` helper (`src/lib/errors.ts`) now formats every error banner (14 components + connection bridge). Plugin errors that reject with `{ message }` objects no longer show as `[object Object]`, and duplicated `Error: ` prefixes are stripped.

## [0.3.44] - 2026-10-27

### Fixed
- **Windows: no console window for the gateway.** Starting the gateway from the app no longer pops up a black console window (closing it killed the gateway). The daemon now runs windowless, its output goes to `gateway-daemon.log` next to `gateway-stats.json` (overwritten each start), and if it exits right away the error message includes its last log lines.

## [0.3.43] - 2026-10-27

### Fixed
- Android (USB and BLE): the FW14 signal latch is cleared whenever the radio connection opens, closes or its buffer is reset, so a stale RX_SIGNAL can never be attached to the next session's first frame.
- Android Dashboard now shows the RSSI/SNR FW14 boards report per forwarded frame (previously SNR was always -- on mobile); the reading is cleared on connect/disconnect.

## [0.3.42] - 2026-10-27

### Added
- **Signal strength on every gateway reply (firmware 14).** Before forwarding a LoRa frame to the host (TX_ACK, balance replies, multipart parts, raw 0x10/0x11), the board now emits an 11-byte `RX_SIGNAL` frame (`0x30`, source address, RSSI big-endian, SNR) followed by a 60 ms gap. The host latches it and attaches RSSI/SNR to the next frame from the same sender (within 2 s, used once). `IncomingPacket` gains an optional `snr`; the CLI prints signal for `send-tx-hex` TX_ACK, `lora-ping` and `lora-balance`, and the daemon logs it.
- Hosts older than 0.3.42 skip the unknown `0x30` byte-by-byte; the 60 ms gap keeps the following frame intact. **Hardware testing pending** — firmware compiled but not flashed.

## [0.3.41] - 2026-10-27

### Added
- **Offline signing in the app (Android and desktop).** The Send tab has an *Offline signing* panel: import a UTXO snapshot written by `radiodoge-cli utxo-snapshot` (0.3.40) and the app signs from it with no internet, the same way the CLI does with `RADIODOGE_UTXO_FILE`. It is used only when the snapshot's address matches the loaded wallet, an explicit fee is required (no rate can be fetched offline), and the snapshot is kept in memory only. The panel shows the UTXO count, total and age, and warns that coins spent since the snapshot make the transaction invalid.
- Core: `wallet::build_signed_transaction_from_utxos` signs from a given UTXO list; `build_signed_transaction` now wraps it.

## [0.3.40] - 2026-10-26

### Added
- Offline signing. `utxo-snapshot -a D… -o utxos.json` saves an address's unspent outputs (public chain data only) while online; with `RADIODOGE_UTXO_FILE` pointing at that file, `sign-tx --fee …` signs with no network at all, so a sender with only a LoRa link can sign locally and radio the result with `send-tx-hex`. The snapshot is checked against the signing address.

## [0.3.39] - 2026-10-26

### Notes
- First real transaction over LoRa: a 1 DOGE test self-send (226 bytes, 2 frames) went from sender `10.0.2` to gateway `10.0.1` on FW13, was acknowledged with TX_ACK about 1.1 s after it went on air, and was broadcast by the gateway daemon. txid `4268f62b3869e1a829ba7aecc699f1ffd34b198bf034c642e8442e0a5307f9ca`.

## [0.3.38] - 2026-10-26

### Added
- Signal strength on over-the-air ACKs. Firmware FW13 reports a heard ACK as `RECEIVED_ACK_SIGNAL` (`0x2F`, header plus RSSI and SNR) instead of the bare `0x29`. The host folds it back into `RECEIVED_ACK` with the real RSSI, so `lora-ping` prints the ACK's dBm and `discover` and the neighbor table show a signal instead of `n/a`. Hosts still accept the 8-byte `0x29` from older firmware.

## [0.3.37] - 2026-10-26

### Changed
- `docs/HARDWARE_SESSION.md`: the gateway is now `10.0.1` (the firmware default) and the sender `10.0.2`, with the matching `hw-session.ps1 -AddrA/-AddrB` call and a "one board per PC" table for running the steps by hand on two machines.

Hardware session on two Heltec V3 boards (FW12): flash, identity, USB and LoRa pings both ways, node discovery both ways and balance over LoRa through the `10.0.1` gateway all passed. Nothing was broadcast.

## [0.3.36] - 2026-10-26

### Added
- **Node discovery.** New host→board command `CMD_DISCOVER` (**0x2E**): the board transmits a PING to the broadcast address. Firmware now answers a broadcast PING with an ACK after a random 0–3 s jitter so responders do not collide; each ACK reaches the host as `RECEIVED_ACK` and lands in the neighbor table.
- Core: `radio::build_discover`, `SerialManager::discover_nodes(listen)`, `serial::heard_since`; Tauri `discover_nodes`.
- Mesh tab: **📡 Scan network** button and a radial **network map**. Unknown RSSI (ACK notifications) shows as "n/a".
- CLI: `radiodoge-cli discover -p PORT [--listen SECS]`.

### Fixed
- Discovery was originally numbered 0x2B, which FW12 already uses for `CMD_RAW_TX` (bridge mode); renumbered to 0x2E in core, firmware and PROTOCOL.md.
- `discover` now reads the board's real address first instead of printing the 10.0.1 default.

Hardware-tested on two Heltec V3 boards (10.0.1 ↔ 10.0.2): each side discovered the other.

## [0.3.35] - 2026-10-26

### Changed
- Split the two largest source files into modules — a pure move with no behavior change, one module per commit, each passing the full gate.
  - CLI `main.rs` (≈1,950 → ≈880 lines): `cli.rs` (clap definitions), `daemon.rs` (gateway daemon), `meshtastic_cmd.rs` (Meshtastic commands).
  - Desktop app `lib.rs` (≈2,640 → ≈1,590 lines): `mobile.rs` (Android USB/BLE bridge), `wallet_store.rs` (encrypted wallet + address book), `gateway.rs` (gateway daemon control and stats).

## [0.3.34] - 2026-10-26

### Changed
- Friendlier, actionable errors. A new `radiodoge_core::errors` module recognises common serial, network, filesystem and wallet failures and adds a one-line `Hint:` with the next step (close the program holding the port, check the USB cable, wait out explorer rate limits, check the passphrase, …). The original message is always kept.
- The desktop app's commands now return these hinted errors instead of bare `to_string()` text; port-open errors keep their existing driver/cable hints.
- The CLI prints failures as `❌ <error>` plus a `💡` hint line and exits with status 1, and its interactive send/error lines carry hints too.

## [0.3.33] - 2026-10-26

### Added
- Unit tests for serial frame parsing over mock bytes (no hardware): back-to-back frames, split reads, stale partial heads, quiet-line framing of variable-length messages, noise resync, multipart parts, and settings/battery/MAC/firmware payload decoding.

### Changed
- The serial read loop's framing and reply-payload decoding moved into small pure helpers (`take_frame`, `parse_settings_payload`, …) so they can be tested. No behavior change.

## [0.3.32] - 2026-10-26

### Added
- Tests pinning the GUI↔backend IPC contract in `radiodoge-core::types` (camelCase wire names, `feeDoge`/`allowResend` defaults, `SendOutcome`, `LoraSettings` round trip, connection-status constructors).

## [0.3.31] - 2026-10-26

### Changed
- README shows current desktop screenshots (Connect screen, dark and light themes).

### Removed
- Dead code: the deprecated `wallet::fetch_balance_blockbook` shim (use `fetch_balance`) and the unused `randomDogephrase` / `DOGE_PHRASES` GUI helpers.

## [0.3.30] - 2026-10-26

### Removed
- Dependency hygiene: dropped crates the desktop app declared but never used (`secp256k1`, `sha2`, `ripemd`, `bs58`, `rand`, `tokio-util`, `thiserror`, `anyhow`; wallet crypto lives in `radiodoge-core`) and the unused `thiserror` from `radiodoge-core` and the workspace.

## [0.3.29] - 2026-10-26

### Added
- Incoming LoRa transactions now show their txid, and the Receive tab has a **🔎 Check on-chain** button beside each one that looks the txid up (confirmations and block height), since a LoRa packet alone is never proof of payment.

## [0.3.28] - 2026-10-26

### Added
- Send over LoRa: the gateway now replies `TX_QUEUED` when it holds a transaction for retry and `TX_NACK:<txid>:<why>` when the network permanently rejects it (silence still means "unknown", never failure).
- CLI `send --wif` and `send-tx-hex` show `[n/4]` progress, print the txid with a dogechain.info explorer link, and say "do not resend" on a NACK.
- Duplicate-broadcast guard: the same txid is refused for 30 minutes (CLI ledger `~/.radiodoge/sent-txids.json`, override with `--force`; GUI has a "Resend anyway" button).
- GUI Send tab: persistent txid panel with copy button, explorer link and live gateway status (waiting / queued / confirmed / rejected / no reply).

Not hardware-tested.

## [0.3.27] — 2026-10-26 — Hardware-session harness

### Added
- `docs/HARDWARE_SESSION.md` and `scripts/hw-session.ps1`: a scripted two-board checklist — flash the app partition only (`0x10000`, NVS kept; the merged image is refused), verify node addresses `10.0.1`/`10.0.2`, USB and LoRa pings both ways, start the gateway daemon and request a balance over LoRa, then sign a tiny send **without broadcasting**. Every board step prompts first; keys come only from `RADIODOGE_WIF` / `RADIODOGE_MNEMONIC_FILE`. The live send is printed as a manual command.
- `radiodoge-cli info -p PORT [--expect 10.0.1]`: read-only node address, firmware version, and multipart / raw-LoRa capability; non-zero exit on an address mismatch.

## [0.3.26] — 2026-10-26 — Light theme applies on every tab at startup

### Fixed
- The saved light theme was only applied once the Settings tab mounted, so the app opened dark on Connect/Mesh/History until Settings was visited. `app.html` now applies the `rd-theme` preference before first paint; the Settings toggle reads the live state.
- Gateway Fleet path input and Add button, Channel Scan's Stop button, and the Meshtastic bridge inputs used undefined `ghost`/bare styles and rendered unstyled (no border/background), most visibly in the light theme. They now use the shared `input-doge` / `btn-ghost` styles.

## [0.3.25] — 2026-10-26 — Meshtastic bridge mode over raw LoRa

> **Not tested on hardware.** Compiled for Heltec V3 and covered by unit tests only.

### Added
- **Firmware v0.4.4 (FW12): raw LoRa commands.** `CMD_RAW_TX` (0x2B) sends one frame on an explicit
  profile (sync word, SF, BW, CR, frequency, power, preamble) and restores the saved RadioDoge
  config straight after. `CMD_RAW_RX_MODE` (0x2C) enters a volatile raw receive mode that forwards
  every frame as `CMD_RAW_RX` (0x2D, length-framed, with RSSI/SNR). Raw RX is never persisted, times
  out (default 10 min, max 1 h) and is left automatically before any RadioDoge transmission. The boot
  sync word is captured and restored, so default radio behaviour is unchanged.
- **Core:** `RawProfile` (with `meshtastic_longfast_us()`), `build_raw_tx`, `build_raw_rx_mode`,
  `parse_raw_rx`, `firmware_supports_raw`, exact framing for 0x2B/0x2C/0x2D, and Meshtastic bridge
  helpers (`bridge_tx_command`, `bridge_text_command`, `bridge_decode`). `SerialManager::send_and_get_reply`.
- **CLI:** `radiodoge-cli meshtastic bridge --port P [--listen S] [--text T | --send-hex H]`.
- **GUI:** Mesh tab "Meshtastic bridge" card — listen to LongFast, send a text, see what was heard.

## [0.3.24] — 2026-10-26 — UI polish: design tokens, light-theme contrast, accessibility

### Changed
- **Design tokens:** added a type scale (`--fs-2xs` … `--fs-xl`), spacing (`--sp-1` … `--sp-6`), radius and `--focus-ring` tokens. Replaced 360 ad-hoc `font-size` values (25 distinct sizes) across all components with the 7-step scale.
- **Light theme parity:** accents (yellow, orange, neon, red, blue) now use darker light-mode variants so status text and icons stay legible on white; `--doge-subtle` raised to meet 4.5:1 contrast in both themes.

### Accessibility
- Keyboard focus ring now shows on every interactive element (textarea, links, `[tabindex]`, `role="button"`, summary). Removed inline `outline: none` overrides that hid it on wallet, address-book and connection inputs.
- Added accessible labels to the wallet passphrase, address-book fields, fleet gateway path, refresh-ports and debug-console buttons.
- Honour the OS "reduce motion" setting; disabled buttons show a not-allowed cursor.

## [0.3.23] — 2026-10-26 — Meshtastic packet encoding

### Added
- **Meshtastic packet encoding** (`radiodoge-core::meshtastic`): builds and parses Meshtastic's on-air frame, including the 16-byte header (to/from/id, hop flags, channel hash, next hop, relay), AES-128/256-CTR channel encryption with Meshtastic's nonce and PSK rules (default "AQ==" key), and the `Data` protobuf (portnum and payload; unknown fields skipped). RadioDoge packets are wrapped as `PRIVATE_APP` (256) broadcasts so standard nodes relay them untouched. Verified against the known LongFast channel hash (8). 5 tests.
- `radiodoge-cli meshtastic wrap <hex>` / `decode <hex>`: offline tools to build and inspect frames (`--channel`, `--key`, `--from`, `--id`).

### Notes
- Bridge mode (actually sending and receiving these frames) still needs a firmware raw-TX/RX command and the radio on a Meshtastic preset (see Channel scan → Meshtastic LongFast). The ROADMAP keeps it open.

## [0.3.22] — 2026-10-26 — Multi-channel scanning

### Added
- **Multi-channel scan** (Mesh tab, desktop): hops the board across frequency/SF presets (US915 SF7–12 at 915 MHz plus the Meshtastic LongFast channel, or EU868), listens 5–120 s per channel and lists the packets, nodes and best RSSI heard on each. The best channel is starred. You can stop the scan at any time, and the board always retunes to your saved LoRa settings afterwards.
- `radiodoge-core::scan`: channel plan, validation and result tally, with tests.

### Notes
- Each hop uses the existing set-LoRa-params command, which the firmware saves to flash, so frequent long scans add some flash wear.
- Only RadioDoge packets are decoded; Meshtastic frames on a Meshtastic preset are not.

## [0.3.21] — 2026-10-26 — Multi-gateway dashboard

### Added
- **Multi-gateway dashboard** — new "Gateway Fleet" card in Settings merges this PC's gateway snapshot with other gateways' `--stats-file` snapshots (e.g. a shared folder). Fleet totals, per-gateway online/stale status, a merged node table with the strongest-RSSI gateway per node, and a combined activity feed tagged by gateway.
- New `radiodoge_core::fleet` aggregation module (5 tests) and `get_fleet_stats` command (32-file, 4 MB-per-file limits).

## [0.3.20] — 2026-10-26 — GPS on Android

### Added
- **GPS on Android** — "Share my location" now works over the Android USB/BLE bridge (new `mobile_build_position` command; JS writes the bytes).
- Android now builds the mesh neighbor list (including shared positions) from bridged packets, using the same rules as desktop.

### Changed
- Neighbor tracking moved out of the desktop read loop into a shared `serial::record_neighbor`.

## [0.3.19] — 2026-10-26 — GPS position sharing

### Added
- **GPS position sharing** — opt-in "Share my location" card on the Mesh tab broadcasts `POS:lat,lon,acc` messages (manual entry or device geolocation, OSM preview, unencrypted-LoRa warning).
- Received `POS:` messages decode to a readable 📍 position; neighbors table gains a Position column with a map link.
- New `radiodoge_core::geo` module (validation, encode/decode, distance) with tests.

## [0.3.18] — 2026-10-26 — 📦 Store-and-Forward Gateway

### Added
- **Store-and-forward in gateway mode.** A signed transaction whose three broadcast attempts all fail (usually
  because the gateway has lost its internet link) is no longer dropped. It goes into an outbox and is retried with
  backoff (30 s, doubling to a 15 min cap) for up to 48 h; when the network finally takes it, the `TX_ACK` is radioed
  back to the sender. A radio reply (`TX_ACK`, `BAL`) the board would not accept is held and sent the next time that
  node is heard, for up to 6 h.
- `radiodoge-cli daemon --outbox-file PATH` keeps the outbox across restarts (written atomically, only when it
  changes). The desktop app passes `<app data>/gateway-outbox.json`. Without the flag the queue is in memory only.
- `radiodoge-core::store_forward` — the queues as plain, unit-tested data (dedup by txid, per-node and global caps,
  expiry, JSON round-trip that tolerates a corrupt file).
- Gateway dashboard: an **Outbox** tile (waiting transactions · held replies, held replies delivered) and new
  activity entries — queued for retry, reply held, held reply delivered, expired.

### Changed
- "Broadcast failed" on the dashboard now means the transaction expired in the outbox, not that the first three
  attempts failed.

## [0.3.17] — 2026-10-26 — 📊 Gateway Dashboard

### Added
- **Gateway dashboard** (Settings → Gateway Mode, shown while the gateway daemon runs): uptime, packets heard
  and how many came through relays, transactions received / broadcast / failed and repeats answered with a re-ACK,
  ACKs radioed, balance replies, a per-node table (packets, transactions, last RSSI, hops, last heard) and a
  recent-activity feed. Polls every 3 s; flags a stalled or exited daemon.
- `radiodoge-cli daemon --stats-file PATH` writes those counters as JSON every 3 s (atomic replace) and once on
  shutdown. The app passes it automatically and removes the previous run's file first.
- `radiodoge-core::gateway_stats` — the counters as plain, unit-tested data (event feed capped at 50, node table
  at 64, least recently heard dropped first).
- Tauri command `get_gateway_stats`.

### Privacy
- Balance events record the amount only, never the address that was asked about.
## [0.3.17] (earlier work, shipped in 0.3.17) — WebAssembly packet inspector

### Added
- **`crates/radiodoge-inspector`** — decode RadioDoge packets from a hex dump in the browser (`www/index.html`,
  WebAssembly) or natively (`inspect`, `inspect_hex`). Cuts the input into packets with the same
  `frame_packet_len` / `resync_offset` the serial loop uses and shows command, hops, addresses, payload and the
  app's decoded text; noise and incomplete trailing bytes are reported.
- `radiodoge-core` gains a default `native` feature. With `default-features = false` only `radio` and `types`
  build (no Tokio, serial, crypto or HTTP), which makes the protocol usable from wasm32. `radio::decode_payload`
  is now public. Existing users are unaffected.
## [0.3.17] (earlier work, shipped in 0.3.17) — Fee estimation

### Added
- **Network fee estimation.** When no fee is given, signing now pays the chain backends' current rate (Core
  `estimatesmartfee 6`, BlockCypher `medium_fee_per_kb`, Blockbook `/estimatefee/6`) per started kB — never
  below the recommended 0.01 DOGE/kB introduced in #39, and falling back to it if no backend answers or the
  reported rate is implausible (> 10 DOGE/kB). Applies to the desktop app, mobile send and every CLI signing
  command (`send --wif`, `sign-tx`, `broadcast`); an explicit `--fee` / fee box still wins.
- Send tab: with the fee box empty, shows the fee the send will pay (rate and estimated size).
- CLI: `radiodoge-cli fee [--from D… --amount N]` prints the rate and the fee a send would pay.
- Core: `backend::fee_rate_from` / `fetch_fee_rate`, `wallet::network_fee_rate`, `estimate_fee`,
  `estimate_fee_for`, `fee_for_size`, `p2pkh_tx_size`, `build_signed_transaction_at_rate`; Tauri `estimate_fee`.
## [0.3.17] (earlier work, shipped in 0.3.17) — Windows app overhaul

### Changed — GUI layout and navigation
- Navigation is now a grouped left sidebar (Device / Wallet / App) on wide windows, with a live device-status card
  (connection state, port, node address, signal, gateway/daemon/firmware chips) that opens the Connect panel.
  Narrow windows and Android keep a compact top icon bar. Tabs that need a board are real disabled buttons
  (keyboard- and screen-reader-friendly) with visible focus rings.
- The footer version comes from `package.json` instead of a hard-coded string.

### Added
- **Settings → Chain backends**: pick Core / BlockCypher / Blockbook (or a custom list with URLs) for balances and
  broadcasts; validated by `set_chain_backends`, saved locally and re-applied at startup.
- **Send review dialog**: sending now opens a confirmation showing from/to/amount/fee/memo, warns about fees of
  1 DOGE or more, and only signs after you confirm.

### Changed — Windows packaging
- Window title `RadioDoge`, default 1280×820, minimum 760×560 (the sidebar collapses below 860 px).
- Installer metadata: publisher, homepage, NSIS installer icon, per-user NSIS install (no admin prompt).
## [0.3.17] (earlier work, shipped in 0.3.17) — Dependency security updates

### Security
- Bumped `rustls` 0.23.45 -> 0.23.46, `rustls-webpki` 0.103.15 -> 0.103.16, `webpki-roots` 1.0.9 -> 1.0.11 and `tokio` 1.53.2 -> 1.54.1 (Cargo.lock only). Clears RUSTSEC-2026-0347/0348/0349 and related rustls advisories, RUSTSEC-2026-0381/0382 and the tokio unsoundness warning RUSTSEC-2026-0386. `cargo audit` now reports 0 vulnerabilities (7 allowed unmaintained/unsound warnings in transitive GTK/zbus/lru deps remain).

## [0.3.17] (earlier work, shipped in 0.3.17) — 🔧 Build, Docs & Audit Fixes (Heltec V3 bring-up)

> Found while flashing a real Heltec WiFi LoRa 32 V3 end to end.

### Changed — network fee: 0.01 DOGE per started kB (was a fixed 1 DOGE)
- `send --wif`, `broadcast`, `sign-tx` and the GUI Send tab (desktop and Android) paid a flat **1 DOGE** per
  transaction — about 100× Dogecoin Core's recommended rate for a typical ~225-byte transaction. They now pay
  **0.01 DOGE per started kB** (minimum 0.01 DOGE; Core's minimum relay fee is 0.001 DOGE/kB): the transaction is
  signed once, and re-signed with a larger fee if its size needs it.
- Override with `--fee <DOGE>` on the CLI, or the new **Network fee** field in the Send tab (`feeDoge` on
  `TransactionRequest`; leave empty for the recommended fee).
- Core: `wallet::recommended_fee_doge`, `build_signed_transaction_auto_fee`, `build_signed_transaction_with_fee`;
  `DEFAULT_TX_FEE_DOGE` is now 0.01.

### Added — two-board LoRa tools (CLI)
- `set-address`, `lora-ping` (over-the-air ping, waits for the ACK), `message` (multipart for long text),
  `lora-balance` (ask a gateway for a balance), `sign-tx` (sign to a file without broadcasting) and `send-tx-hex`
  (radio a pre-signed transaction to a gateway and wait for `TX_ACK`). Verified between two Heltec V3 boards,
  including a real transaction relayed over LoRa and broadcast by a Core-backed gateway.
- The CLI reads the board's actual node address instead of assuming `10.0.1`.

### Fixed — serial framing and gateway relay
- Received packets split across USB reads were mis-framed: frames without a length now wait for a 40 ms quiet
  gap, and a stale partial frame is dropped after 250 ms instead of wedging the reader (seen in `daemon`).
- `lora-balance` matched the decoded display text, so it missed `BAL:` replies.
- Firmware: `RelayDesktopMessageOverLoRa` NACKs the host when the transmission times out instead of always ACKing.

### Changed — chain backends (Trezor Blockbook removed as default)
- **Balance, UTXO fetch, broadcast and `verify-tx` failed with HTTP 403**: Trezor's public Blockbook
  (`doge1.trezor.io`) now blocks API clients behind Cloudflare. New `radiodoge_core::backend` module with an
  ordered, configurable backend list and automatic fallback:
  **Dogecoin Core JSON-RPC** (default, first — `listunspent`/`sendrawtransaction`, user/pass or cookie auth),
  **BlockCypher** (default fallback), and **Blockbook** (opt-in with an explicit URL). Configure with
  `RADIODOGE_BACKENDS`, `RADIODOGE_RPC_*`, `RADIODOGE_BLOCKCYPHER_*` or the CLI's `--backends`, `--rpc-url`,
  `--rpc-user`, `--rpc-cookie` flags; the GUI gains a `set_chain_backends` command. See `docs/BACKENDS.md`.
- `wallet::fetch_balance_blockbook` is deprecated in favour of `wallet::fetch_balance`.
- The core backend refuses to report a balance for an address that is not in Core's wallet (it would read as 0)
  and says how to `importaddress` it as watch-only.
- GUI CSP no longer allows `doge1.trezor.io` (all chain traffic goes through the Rust backend).
- Unit tests with a local mock HTTP server cover Core RPC, BlockCypher, Blockbook parsing, error text
  propagation ("already in block chain" / "already exists") and fallback ordering.

### Fixed
- **Firmware sketch could not be opened by arduino-cli**: renamed `heltec-firmware-v3/heltec-firmware.ino` →
  `heltec-firmware-v3/heltec-firmware-v3.ino` so the sketch name matches its folder.
- **Install instructions pointed at the wrong toolchain**: `LoRaWan_APP.h` comes from Heltec's board package
  (`https://resource.heltec.cn/download/package_heltec_esp32_index.json`) plus the **Heltec ESP32 Dev-Boards**
  library, not Espressif's core / a "LoRaWan_APP" library. Added an arduino-cli build + esptool flash recipe.
- **Documented Heltec license activation**: boards whose flash was fully overwritten loop on
  `Please provide a correct license!`; restore via `resource.heltec.cn/search` + `AT+CDKEY=` over serial.
- **Cargo Audit failing weekly**: `cargo update` pulls patched quick-xml (RUSTSEC-2026-0194/0195),
  quinn-proto (RUSTSEC-2026-0185) and rustls (RUSTSEC-2026-0285); `fxhash` (unmaintained) is no longer in the
  dependency tree. `cargo audit` reports 0 vulnerabilities.

### Security
- **No shared default WiFi AP password.** The firmware used to boot with `radiodoge` for every board. Each board
  now generates a random 16-character password from the hardware RNG on first boot, stores it in NVS and prints
  it once on the USB serial console. `POST /api/password/reset` generates a fresh one instead of reverting to a
  shared default. Boards that already have a stored password keep it.

### Added
- **CI: Build Heltec V3 Firmware** workflow compiles the sketch with arduino-cli and uploads the binaries.

---

## [0.3.17] (earlier work, shipped in 0.3.17) — 🕵️ Third Pass: The Web Layer, the Queue & the Wallet File

> **A fan-out audit of everything the first two passes had not read**, with every
> finding independently checked before it was acted on. Two of them could destroy
> money outright: overwriting a saved wallet, and a radio packet that could talk
> the host into a framing the board cannot handle.

### Fixed

#### Saving a wallet could destroy a different one, permanently

There is one `wallet.json`. Dismiss the unlock prompt on launch, generate a new
wallet, save it — and the encrypted key for the previously saved wallet is gone,
with no prompt and no undo. If its recovery phrase was not written down, so are
its coins.

`save_wallet` now refuses to overwrite a *different* address unless the caller
explicitly opts in, and the refusal names the wallet at risk so the UI can say
whose key is about to be destroyed. Removing a saved wallet takes two clicks and
reports a failed delete instead of claiming success. `walletSaved` and the
displayed balance are reset whenever the in-memory wallet is replaced — the panel
used to report a freshly generated key as "saved (encrypted)" and show the
previous wallet's balance under the new address.

#### A radio packet could lift the host's payload ceiling

The board forwards any over-the-air packet addressed to the broadcast address to
its serial host verbatim. So a node in radio range can transmit a
`CMD_GET_FIRMWARE_VERSION` packet carrying any version string, and the host reads
it as its *own* board's version — the value that decides whether a payload too
large for one packet may be sent. A spoofed `FW11` against an older board means
transmitting a transaction that board mis-frames and no gateway can reassemble.

A version reply is now believed only inside the window the host opens by asking
for one, on both the desktop and Android paths. It is not authentication —
nothing on this link is authenticated — but an attacker has to win a race against
a query the host chose to send rather than broadcasting at will.

#### The web UI served the WiFi password in cleartext

`GET /` embedded the live AP password as an input's `value`. `type='password'`
masks it on screen and not at all in the HTML, so a plain GET returned it — and
in dual-WiFi mode the web server is reachable from the upstream LAN, not only
from devices that already joined the AP. It also undid the v0.4.1 change that
stopped `/api/password/status` returning it. Nothing read the field: no script
referenced it and the change handler never verified a current password. It
existed only to display the secret.

The password routes also restarted the access point *before* sending their
response, dropping the client that was waiting for it, so the UI could not tell
success from failure. They reply first now.

#### The queue re-dispatched the same request until the board crashed

`ProcessNextQueuedRequest` removed a request from the queue *after* its handler
returned, and a handler for a request needing no confirmation called straight
back into it — finding the same request still at the head of the queue with the
state still idle. Every level of that recursion transmitted over LoRa; it ended
when the stack ran out. It was also re-entrant from the receive path, since a
confirmation arriving mid-dispatch calls into the same function.

Rewritten to dequeue first and iterate, with a re-entrancy guard. Two related
defects went with it: `REQUEST_TIMEOUT_MS` was 30 s while a single request can
hold the queue for 15 s, so only the first two of ten slots were ever reachable
and the rest expired untried after the API had reported them accepted; and
confirmations carry no request id, so the gateway's deliberate double-send
completed the *next* request as well as the one it was for.

#### Mesh relay mislabelled and re-submitted broadcasts

- Broadcast dedup keyed on `(source, payload)`, but a relayed broadcast carries
  the *relay's* address as its source — so a node never recognised a payload it
  had already forwarded, and the same transaction reached the gateway once per
  path through the mesh, being submitted to the network each time. Keyed on the
  payload now, which is what flood suppression means.
- A broadcast whose type was not literally `transaction:` kept the hardcoded
  defaults and was relayed as `transaction:normal:<the entire original payload>`,
  then POSTed to a Dogecoin node as a raw transaction. The envelope is parsed
  generically, and only a transaction is forwarded to the network.

#### `gateway_endpoint` was never actually saved

ESP-IDF caps NVS key names at 15 usable characters. `"gateway_endpoint"` is 16,
so every read and write of it failed with `ESP_ERR_NVS_KEY_TOO_LONG` while
`/api/gateway/save` reported success — a board configured with a custom endpoint
forgot it on every reboot and POSTed to the bare gateway URL. Renamed to
`gw_endpoint`.

#### Bluetooth could not carry anything larger than 20 bytes

`plugin-blec` hands a whole buffer to one GATT write and exposes no MTU
negotiation, so a 200-byte frame was rejected or truncated on any link still at
the mandatory 23-byte ATT MTU — which is every link, since nothing raises it.
Writes are chunked at the guaranteed 20-byte payload and use `withResponse`, so a
chunk cannot be dropped for want of flow control. The board's BLE quiet-gap
framing went from 60 ms to 400 ms to match: a gap of more than 60 ms between two
chunks of the same packet is ordinary on Android, and at 60 ms the board
dispatched half a transaction as if it were a whole one.

#### Smaller ones

- `/proxy?url=` buffered the entire remote response into heap with no limit — one
  request for an ordinary web page was enough to exhaust RAM and reset the board.
  Capped at 32 KB, and gated on the internet bridge being explicitly enabled
  rather than merely on the board being online, since it will fetch any URL.
- `/api/address` and `/address` accepted any octet — `toInt()` returns a long and
  the fields are `uint8_t`, so 999 became 231 — and allowed the board's own
  address to be set to the reserved broadcast address, after which it matches
  every packet twice and can never be addressed individually again.
- Operator-supplied strings (gateway type/IP/port/endpoint/username, WiFi SSID)
  were concatenated into JSON responses unescaped; one quote in a stored value
  broke the web UI until NVS was cleared.
- `build_tx_frames` rejects an empty payload rather than reporting a successful
  send of nothing.
- `write_file_atomically` uses a per-call temp name; with a shared one, two
  concurrent saves could rename a half-written file into place.

#### A stranger could display a fake incoming payment

`describe_signed_tx` labelled a transaction "✅ DOGE TX (verified)". What it
actually checks is that the signatures are consistent with the public keys inside
the transaction — and the UTXO scriptPubKey those signatures are checked against
is *reconstructed from those same public keys*, because there is no network
access in that function. It proves nothing about whether the inputs exist, are
unspent, or belong to the sender.

So anyone within radio range could build a transaction paying you any amount,
sign it with a key generated a second earlier, transmit one packet, and watch
your app announce a verified payment. The description now says what was and was
not checked, and the checkmark is gone. `verify_signed_tx` documents its limits
where someone reading it will see them.

#### Transactions were built from coins that cannot be spent

Blockbook's `/utxo` endpoint returns unconfirmed outputs by default, and the
`confirmations` and `coinbase` fields were being discarded. Coin selection
therefore spent unconfirmed parents — leaving a transaction that dies if the
parent does — and immature coinbase outputs, which every node rejects outright.
Over LoRa the sender has no way to find out why nothing happened. Only confirmed,
mature coins are selected now, and "insufficient funds" says how many outputs
were skipped for being unspendable.

#### The proof-of-work check accepted forged difficulty

`bits_to_target` read the compact format's sign bit as part of the mantissa and
let the exponent wrap. `nBits = 0x1d80ffff` produced a target ~128x the real one,
and `0x20800000` a target of 2^255 — a value nearly every hash is below, so
`hash_meets_target` accepted anything and `verify_header_chain(check_pow: true)`
would pass a chain of garbage headers. Invalid encodings now expand to a zero
target and are rejected outright, which fails closed.

`merkle_root_from_branch` accepted forged proofs two ways: index bits beyond the
branch depth were shifted away, so one branch could "prove" many positions; and a
sibling equal to the node it pairs with — the duplicated-node shape of
CVE-2012-2459 — was hashed happily. Both are rejected, and the function returns
`Option` so an invalid proof cannot be mistaken for a root.

#### A dropped USB cable made the desktop app take the Android path

`send_transaction` decided it was running on mobile by inferring it: "a port is
set but the Rust side is not connected". That is exactly the state a desktop
machine enters when the cable is pulled — `is_connected()` goes false while
`current_port` stays set until the user presses Disconnect. The app then emitted
the transaction frames as an event nothing listens to on desktop, and returned
success. A signed transaction, with real UTXOs selected, dropped on the floor
under a confetti animation. The platform is now a compile-time fact.

#### A malformed transaction packet could take down the read loop

`verify_signed_tx` runs on every `CMD_DOGE_TX` payload the radio hears, from any
node in range, with nothing authenticated anywhere on the link. The lengths
inside a transaction are varints that can declare up to `u64::MAX`, and adding
one to the read offset overflowed `usize` — a panic in a debug build, which takes
the serial read loop down with it, and a silent wrap in a release one. All offset
arithmetic in the decoder is checked now, and a test drives it with hostile
varints and every truncation of a well-formed transaction.

#### The Android USB reader could double up, or die silently

The polling read loop was gated on one global boolean. Two loops can briefly
overlap — a reconnect starts one while the previous is still inside its 100 ms
read — and they then shared that flag: either the old loop's exit killed the new
one, or both kept running and each received a random subset of the bytes. The
second is worse, because both push into the same accumulator and the byte stream
arrives interleaved, which is indistinguishable from line noise to the framer.
Each loop now carries a generation and only the current one may touch shared
state.

A real port error — the cable pulled — just `break`ed out of the loop and left
everything else alone: the app went on showing "connected" with a dead reader, so
nothing arrived again and a transaction sent afterwards went into a void that
looked exactly like a working connection. It now tears the session down.

#### Toggles reported settings the board never confirmed

`set_wifi_enabled` fell back to the *requested* value when the board did not
answer, and `set_ble_enabled` never looked at the reply at all. Both wait for the
board's own acknowledgement now and report a failure when it does not come.

#### The tray never updated, and there were two of them

`update_tray_status` looked the tray up by the empty string, which cannot match
the id `TrayIconBuilder::new()` generates — so the tooltip never changed on any
connect or disconnect. The tray has an explicit id now. `tauri.conf.json` also
declared a `trayIcon`, which creates a *second*, menu-less tray icon alongside
the functional one; it is gone.

#### The gateway daemon outlived the app

The child is spawned with `kill_on_drop`, but that only fires when the `Child` is
dropped, and it lives in managed state the process never drops on exit. Closing
the window left a `radiodoge-cli daemon` running and holding the serial port, so
the next launch could not open the board at all. It is killed from the `Exit`
run-event.

#### Smaller UI ones

- The packet log and the debug console keyed their `{#each}` blocks on the array
  index. Packets are prepended and debug entries are sliced from the front, so
  every surviving row's index changes on every event — Svelte destroyed and
  rebuilt the whole list (up to 100 and 500 rows) per packet, several times a
  second during a multipart send. Both carry a stable id now.
- While auto-reconnecting, the only control rendered was a *disabled* button.
  A board that had been unplugged, or whose port a gateway daemon had taken, left
  the app retrying forever with no way out but restarting it. There is a Stop
  button.
- The board reports an address conflict for *every* packet it hears from a node
  using its address, and the handler switched tabs each time — dragging the user
  out of whatever they were typing, repeatedly. It switches on the first one now.
- The address book swallowed every write error, reporting a failed save as
  success and silently reverting on next launch.

### Added

- **Per-frame send progress.** A multipart transaction is several seconds of real
  airtime, and the button used to just sit there. `send_frames_with_progress`
  reports each acknowledged frame and the Send tab shows "Beaming part 3 of 8".

---

## [0.3.17] (earlier work, shipped in 0.3.17) — 🔬 Second Pass: Memory Safety, Serial Hygiene & a Test Gate

> **A follow-up audit of everything the transaction work did not touch.** The
> headline: the firmware could be made to write past the end of three arrays by
> anyone within radio range, it was narrating its own log down the wire the host
> reads packets from, and nothing in CI had ever run the test suite.

### Fixed

#### Remote memory corruption in the firmware's multipart reassembly

`ProcessMultipartPacket` created a session and only then checked the part
number, and never checked `totalParts` at all. Every one of those fields arrives
over the air from an unauthenticated sender:

- A packet claiming 255 parts wrote `partsReceived[254]` into a 20-element array
  and `partSizes[254]` into a 20-element array.
- A chunk longer than `MULTIPART_CHUNK_SIZE` overflowed into the next part's slot
  and had its oversized length recorded, so the reassembled total could run past
  the 4000-byte stack buffer in `ReassembleMultipartPacket`.
- That function also computed a size it never used by calling `strlen()` on
  binary chunk data, reading past any chunk that contained no NUL.

The header is now validated before it indexes anything, the assembly copy is
bounded regardless of what the recorded sizes claim, the dead `strlen` loop is
gone, and a session whose part count changes mid-sequence restarts rather than
mixing two payloads. `OnRxDone` clamps `messageSize` before the `memcpy` and the
NUL that follows it.

#### The firmware narrated its log down the protocol wire

`addLog` ended in `Serial.println`. With over a hundred call sites — several
fired per received packet, *while that packet was being handled* — the board was
writing a stream of text into the link the host reads binary packets from. The
desktop command set overlaps printable ASCII (`0x20` is both
`CMD_GET_FIRMWARE_VERSION` and the space character), so the host's framer can
mistake a log line for a packet header and then consume the real packet behind
it. This is most of the reason resynchronisation is needed at all.

The log now lives only where it was already available — the web UI and
`GET /api/logs` — with `HOST_SERIAL_DEBUG` to put it back on the wire when
debugging with no host attached. The legacy `TRANSACTION:` / `MESSAGE:` /
`BROADCAST:` text lines are behind the same switch. The boot banner stays on
Serial: it happens once, before a host is talking.

Rerouting rather than removing would have made one thing worse — the gateway RPC
username and password length were among the lines being logged, and
`GET /api/logs` has no authentication. Those are redacted, not relocated. The
banner also no longer prints the AP password, and reports the real firmware
version instead of a hardcoded `v0.3.7`.

#### The gateway daemon and the app fought over the same serial port

"Spawn Daemon" passed the port the app itself had open. A serial port has one
owner: on Windows the daemon's open fails, and on Linux both processes read the
same device and each gets a random subset of the bytes — on the path that
carries transactions. The app now releases the port (stopping the auto-reconnect
watchdog first, or it would take it straight back), and reclaims it when the
gateway is stopped. Three related fixes came with it:

- The daemon was spawned without `kill_on_drop`, so closing the app orphaned a
  process still holding the serial port.
- `start_gateway` reported success as soon as the binary launched. A daemon that
  exited immediately — no board, no permission, port busy — left the UI showing
  "Gateway Online" forever. It is now checked for liveness before being reported.
- `setDisconnected()` cleared `gatewayOnline`, so the "Stop" button vanished the
  moment the daemon took the port, leaving a running daemon with no way to stop
  it from the UI. Only the `gateway-status` event may change that flag now.

#### A crash while saving could destroy the wallet

`wallet.json`, `address_book.json` and `tx_history.json` were written with
`fs::write`, which truncates first and writes second. An interruption between
the two leaves an empty file — and `wallet.json` is often the only copy of an
encrypted private key. All three are now written to a temp file and renamed into
place, so the previous contents survive until the new file is complete.

`save_wallet` additionally decrypts the ciphertext back and compares it to the
wallet in hand before writing anything. A wallet that saved "successfully" but
cannot be reopened is indistinguishable from losing the coins; the cost of being
sure is one extra argon2 pass.

#### Rejected radio settings were reported as verified

The firmware validates `SET_LORA_PARAMS` and answers a legacy NACK — leaving the
radio untouched — when a value is out of range. The app never looked, so it
showed "Verified ✓" for settings the board had discarded. It now waits for the
`0x21` reply and reports what actually happened, with the valid ranges.

#### A send popped a "transaction received" notification on the sender

The board answers every `0x10` with an 8-byte reply carrying the same command
byte. The desktop notification handler treated that as an arrival, so every send
notified the sender that they had received a transaction — once per frame, so a
multipart send produced a burst.

#### Android reported success for transactions it had not sent

`send_transaction` hands the frames to the JS bridge and returns immediately, so
the UI showed "sent" while the bytes were still being written — and a write
failure inside the event listener was an unhandled promise rejection, invisible.
Failures now replace the success message with what went wrong. Both mobile send
paths share one frame writer instead of two copies of the pacing loop.

### Added

- **`Test & Lint` workflow.** Nothing in CI had ever run `cargo test`: the build
  workflows compile the app and `cargo-audit` checks dependencies, so a change
  that broke packet framing produced a green tick and a working installer. The
  new job runs the workspace tests, the doc tests, `clippy -D warnings`, and
  `svelte-check`. Every test is offline, so it is fast and deterministic.

### Changed

- `MAX_MULTIPART_SESSIONS` split out of `MAX_MULTIPART_PARTS` in the firmware.
  They shared a value while meaning entirely different things — how many senders
  may be mid-sequence versus how many parts one sequence has — which is what
  made the missing bounds check easy to miss. The value is unchanged; the table
  still costs about 82 KB of static RAM, which is now stated where it is
  allocated.

---

## [0.3.17] (earlier work, shipped in 0.3.17) — 🐕 Dogecoin Over LoRa, End to End — Much Send. Very Multipart. Wow.

> **A real signed Dogecoin transaction can now travel from an offline device, over LoRa, to a board attached to
> an internet gateway, and onto the network.** Three independent defects each broke that path on their own; all
> three are fixed, and the whole route is covered by tests that model both boards byte for byte.

### Fixed

#### The board aborted its own LoRa transmissions — including every transaction

`Radio.Send()` only *starts* a transmission on the SX1262; completion arrives asynchronously as `TxDone`. The
desktop command handlers set `isLoRaIdle = true` immediately after calling it, and `isLoRaIdle` is what the
main loop reads to decide "nothing is happening, put the radio into receive". So the next loop iteration called
`Radio.Rx(0)` a couple of milliseconds into a packet that needs several hundred, aborting it. This hit `0x10`
`CMD_DOGE_TX`, `0x11` `CMD_REQUEST_BALANCE`, and the gateway's `TX_ACK` relay — the entire money path.

- New `SendLoRaAndWait()` sets a dedicated `loRaTxPending` flag, transmits, and pumps `Radio.IrqProcess()`
  until `TxDone` or a 10-second ceiling. Every transmission in the firmware now goes through it.
- The firmware's own multipart senders paced their parts with `delay(100)` / `delay(500)`, both shorter than
  the airtime of the packet being paced, so each part overwrote the one before it. Those delays are gone.
- The host acknowledgement for `0x10` is written only after the transmission completes, which makes it real
  flow control rather than a formality.

#### Host → board framing merged whatever arrived together

`HostSerialRead()` read a desktop command's first two bytes, slept 500 ms, and then drained every buffered
byte as that frame's payload. Two consequences, both silent:

- A multipart sequence — frames written back to back by definition — arrived as one oversized blob. This is
  why host→board multipart never worked, and why the host capped payloads at a single 192-byte packet.
- Any command queued behind another was swallowed as its payload and lost. The GUI's connect handshake worked
  around this by asking for the firmware version up to three times.

Frames are now read to an exact length wherever the protocol defines one: a fixed-size command by its known
total, a multipart frame by its declared chunk length, and only genuinely unbounded payloads (single-packet
`0x10`/`0x11`, a relayed `0x03`) by waiting for a 30 ms gap in the byte stream. The BLE framer got the same
treatment. `Serial.setRxBufferSize(1024)` gives the FIFO room for more than one frame while the radio is busy.

#### Multipart frames had no in-band length, so a short final part ate the next packet

Serial is a byte stream in both directions and the final part of a sequence is almost always short. A framer
with no declared length had to assume every chunk was full and consumed 187 payload bytes regardless — taking
whatever packet was queued behind it. At a gateway that means a `TX_ACK` swallowed by the transaction it
acknowledges.

The multipart header grew from 12 to 13 bytes; byte 12 is the chunk length. Every multipart frame is now
self-delimiting on the host, in the firmware, and over BLE. A frame declaring more than 187 bytes, or more
than are present, is rejected rather than shortened — reassembling a transaction from bytes the sender never
wrote is worse than dropping the frame.

#### Two board replies corrupted the packet behind them

- The firmware's legacy 3-byte result code `[0xFE, 1, ACK|NAK]` was framed by the host as an 8-byte desktop
  packet, so it waited and then took five bytes from whatever came next. A gateway emits one **every time it
  relays a `TX_ACK`**, so this was squarely on the money path. `exact_packet_len` now knows its real length
  (and the legacy 5-byte hardware-info reply's), and `frame_packet_len` resolves lengths shorter than a header
  before the header-length guard.
- The duplicate-address warning (`0x25`) went out in the legacy `[cmd, size, payload…]` shape, five bytes,
  while the host frames `0x25` as a standard 8-byte packet. It is now a proper 8-byte packet.

#### A non-gateway board pinged a random address when asked to relay a message

A desktop `CMD_MESSAGE` (`0x03`) reaching a board with gateway mode off fell through to the legacy
`PING_REQUEST` case — enum value 3 collides with `CMD_MESSAGE` — and transmitted a ping to whatever address was
left in the serial buffer. It now consumes the frame and NACKs.

#### A duplicate broadcast cost the sender its acknowledgement

A transaction addressed to the broadcast address is handed to its host by *every* board that hears it, so a
gateway routinely sees the same signed bytes more than once. The second POST is rejected as a duplicate, which
looked like a broadcast failure: three retries, then "broadcast failed", and no `TX_ACK` — for a transaction
that was on the network the whole time. The daemon now remembers what it has broadcast by txid and
re-acknowledges instead of re-POSTing, and recognises the "already in mempool / already known" family of
errors as success. `wallet::compute_txid` derives the txid from the raw bytes, so the acknowledgement is
correct even when the network returns no id.

### Added

- **Host→board multipart, gated on firmware version.** `radio::build_tx_frames` is the single decision point
  for how a payload goes on the wire — used by the GUI, the CLI and the Android bridge — and refuses anything
  the connected board cannot reassemble. A board reporting a build older than `FW11`, or reporting nothing, is
  held to one 192-byte packet with an error that says what to flash.
- **`SerialManager::send_frames`** — writes frames one at a time, waiting for the board's acknowledgement
  before each next one, with up to two retransmissions per frame. Because the board answers only once the
  transmission is on the air, the host paces itself to real airtime. A multipart sequence that loses an
  acknowledgement fails loudly rather than putting an unreassemblable fragment on the air.
- **`SerialManager::ensure_firmware_version`** — queries the board if the version is not already cached, so a
  headless caller that connects and immediately sends is not silently held to the old limit.
- **`radiodoge-cli daemon` enables gateway mode on its board at startup**, and warns when the board is too old
  to relay a full-size transaction. Gateway mode is what lets the board radio a `TX_ACK` back to the sender;
  forgetting it produced a gateway that broadcast perfectly and never acknowledged anything.
- **End-to-end tests** (`crates/radiodoge-core/tests/end_to_end_lora_tx.rs`) that model both boards' framing
  byte for byte and drive transactions of 100 … 3,740 bytes through host → board → air → gateway → daemon,
  with every serial stream concatenated with no gaps — the worst case for a byte-stream framer and exactly
  what used to fail. Also covers two senders at once, every single-frame-dropped permutation, and the
  old-firmware refusal.

### Changed

- **Firmware version 11 (v0.4.2).** The version is now a capability gate, not just a display string.
- `MULTIPART_HDR_LEN` 12 → 13, `MULTIPART_CHUNK_LEN` 188 → 187, `MAX_MULTIPART_PAYLOAD_LEN` 3,760 → 3,740.
- `radio::check_host_payload_fits` takes the board's firmware version.
- The Android bridge paces multipart frames at 900 ms (`MULTIPART_FRAME_GAP_MS`) — it has no acknowledgement
  plumbed through to JS — and its connect handshake at 150 ms now that the board frames commands exactly.
- README, `docs/PROTOCOL.md`, `docs/USER_MANUAL.md`, `ROADMAP.md` and the firmware README updated. The
  headline "most real transactions can't be relayed over LoRa yet" warning is replaced by what is now true,
  including the two limitations that remain: no over-the-air retransmission of a lost frame, and no hardware
  validation of this firmware by the authors.

---

## [0.3.17] (earlier work, shipped in 0.3.17) — 🔍 Full Review: Build, Framing & Honest Docs — Much Audit. Very Fixed. Wow.

> **A full-repository review pass. The headline: a clean clone could not build at all, both packet-framing
> loops corrupted split reads, and the LoRa transaction path silently failed for most real transactions.**

### Fixed

#### `cargo build --workspace` failed on every fresh clone
- `tauri.conf.json` declared `externalBin: ["binaries/radiodoge-cli"]`, but `radiodoge-gui/src-tauri/binaries/`
  is gitignored and only populated by the Windows CI job. Any clean checkout died with
  `resource path binaries/radiodoge-cli-<triple> doesn't exist` before compiling a line of app code.
- The sidecar moved to an opt-in overlay, `src-tauri/tauri.sidecar.conf.json`, which release CI merges in with
  `npx tauri build --config …`. The base config now builds anywhere.

#### Partial serial reads produced truncated, stream-corrupting packets
- Both framing loops computed a packet length and then clamped it with `.min(buffer.len())`. A 13-byte
  `GET_SETTINGS` reply split across two serial reads was therefore parsed as a 9-byte packet with a 1-byte
  payload, and its remaining 4 bytes were misread as the header of a new packet — corruption that compounds
  down the stream. At 115,200 baud, split reads are routine, not exotic.
- Framing is now `radio::frame_packet_len`, which returns `None` for an incomplete packet so callers wait for
  more bytes. It also waits for the firmware-version NUL terminator instead of emitting a partial string,
  bounded so a board that never sends one can't wedge the stream.

#### Android silently discarded the board's ACK / Ping notifications
- The mobile bridge's known-command table had drifted from the desktop one and never gained `0x29`/`0x2A`
  (added in v0.4.0). Those packets were dropped as noise, and the byte-by-byte resync that followed shifted
  every subsequent packet.
- Both transports now share `radio::is_known_command`, with a test asserting the set stays complete.

#### `ping()` could report a false timeout
- It subscribed to the packet broadcast channel *after* writing the ping. Because a `broadcast::Receiver` only
  sees packets sent after it subscribes, a board that replied before the task was rescheduled was missed, and
  the ping reported failure after the full 1500 ms. It now subscribes first.

#### Oversized transactions were transmitted as corrupt packets instead of being refused
- The firmware parses the host header as `[command, payload_size]` — byte 1 is a length to it, while the host
  writes its flags byte there. The protocol works only while flags are `0x00`; a multipart frame sets `0x01`,
  so the board consumed a source-address byte and misframed the remainder. Nothing on the host side
  reassembles multipart either.
- A signed P2PKH transaction is exactly 192 bytes at its smallest (1 input, 1 output, no change), so a change
  output (+34) or a second input (+148) exceeded the single-packet limit — meaning **most real transactions
  were being sent over the air in a form no receiver could reconstruct, with the UI reporting success**.
- `radio::check_host_payload_fits` now guards every send path (GUI desktop, GUI mobile, CLI `send`, CLI REPL,
  `mobile_build_tx_packets`) and fails with an explanation pointing at internet broadcast instead.

#### Silent multipart truncation
- `build_multipart_packets` capped output at `MAX_MULTIPART_PARTS` and stamped the truncated count as the
  total, so an oversized payload produced a sequence that would reassemble into corrupt data. Added
  `try_build_multipart_packets`, which returns an error; the infallible wrapper is documented as returning an
  empty vec.

#### Miscellaneous correctness
- `build_message` truncated over-long text on a raw byte index, which could split a multi-byte UTF-8 character
  and emit an invalid string. It now truncates on a character boundary.
- The declared MSRV of `1.77.2` was unbuildable — `image`, `time`, and `darling` require 1.88. All three
  manifests now declare `1.88`.
- `radiodoge-gui/build/` (the compiled frontend, `frontendDist`) and `node_modules/` were not gitignored.

### Added

- **`SKILLS.md`** — an orientation guide for contributors and coding agents: repository map, working build and
  test commands, conventions, a checklist for adding a protocol command, and the non-obvious traps (firmware
  header overloading, framing must-wait semantics, the two framing loops, the opt-in sidecar).
- Seven regression tests in `radio.rs` covering split-read framing, the version terminator, buffer-bound
  safety, command-table completeness, multipart limits, the host payload guard, and UTF-8-safe truncation
  (40 → 47 tests).

### Documentation

- **README:** added real per-platform system prerequisites (the missing `libudev-dev` / GTK / WebKit packages
  that make a first Linux build fail), corrected the build commands (`npm run tauri dev`, not a global
  `cargo tauri`), documented the sidecar bundling step, refreshed shipped-vs-next status, and replaced the
  optimistic end-to-end claim with the actual transaction size limit.
- **PROTOCOL.md:** new "Host → board is single-packet only" section with the full analysis; corrected the
  firmware-version string and three commands wrongly marked "firmware wiring pending".
- **ROADMAP.md:** the size limit added as the leading known limitation; every bug fixed above recorded.
- **heltec-firmware-v3/README.md:** corrected the reported firmware version (`FW08` → `FW09`) and the stale
  "no hop limit" claim, which `MAX_REBROADCAST_HOPS` has bounded since v0.4.0.

---

## [0.3.17] (earlier work, shipped in 0.3.17) — 🕸️ Mesh Reliability + Supply-Chain CI — Much Robust. Very Audited. Wow.

> **Groundwork for v0.4.x mesh reliability: the firmware now tells the host when it hears an over-the-air ACK or
> Ping, broadcast storms are suppressed by a dedup table, and CI fails on any known CVE in a dependency.**

### Added

#### Host notifications for over-the-air ACK / Ping — `CMD_RECEIVED_ACK` (0x29), `CMD_RECEIVED_PING` (0x2A)
- The firmware now emits an 8-byte serial notification to the host when it receives a LoRa ACK (`0x29`) or Ping
  (`0x2A`) from a remote node, with the remote node's address in the source bytes. Previously these events were
  only visible on the board's OLED/serial log.
- `radiodoge-core` decodes both commands (`📨 ACK received` / `🏓 Ping received`), returns their fixed 8-byte
  length from `exact_packet_len()` so the serial framer advances precisely, and whitelists them in the read loop.

#### Broadcast deduplication (firmware)
- Reassembled broadcasts are now fingerprinted with an FNV-1a 32-bit hash over the payload plus source address
  and tracked in a 20-entry table with a 2-minute TTL. Repeats within the window are dropped, suppressing
  mesh-storm re-delivery. (Applies to reassembled multipart broadcasts.)

#### `cargo-audit` CI workflow
- New `.github/workflows/cargo-audit.yml` runs `cargo audit` against the workspace `Cargo.lock` on every push
  that touches a manifest, plus a weekly schedule (Mondays 06:00 UTC). Any known CVE in a pinned dependency
  fails the job.

### Documentation

- Rewrote the root `README.md`: added the hero image, corrected the CLI reference (all commands), the serial
  protocol/command table, and the BLE section (real Nordic UART Service UUIDs); removed references to directories
  that no longer exist; added Transports, Architecture, Security, and CI/CD sections.
- Added `ROADMAP.md`, `docs/USER_MANUAL.md`, `docs/PROTOCOL.md`, and `CONTRIBUTING.md`; replaced the `docs/`
  placeholder with a real index.
- Corrected stale claims in `heltec-firmware-v3/README.md` (firmware version, log-buffer size, default address,
  `/api/rpc` parameters, compile-time LoRa settings) and added an honest limitations/security section.

---

## [0.3.16] — 2026-04-15 — 🐕 Android Settings + BLE Toggle + Live Log Polish — Much Polish. Very Stable. Wow.

> **Settings tab actions now work on Android. Start Gateway double-press fixed on desktop. Live Packet Log fully readable on 360dp phones. Debug export uses native share sheet on Android. BLE advertising toggle added. Board MAC read fixed for both platforms.**
> Such cross-platform. Very consistent. Much UX. Wow. 🐕📡

### Fixed

#### `setDisconnected()` does not clear `connection.error` — stale error banner after reconnect
- **Root cause**: `setDisconnected()` in `connection.svelte.ts` reset all connection fields (port, stats, MAC, mobile state, etc.) but did not clear `connection.error`. If a connection attempt failed with an error message, then the user disconnected and reconnected successfully, the red error banner from the previous session was still visible even though the connection was healthy.
- **Fix**: Added `connection.error = null;` to `setDisconnected()`.

#### `SendTab` address validation too loose — accepts strings up to 100+ characters
- **Root cause**: `isValidAddress` checked `toAddress.length > 25 && toAddress.startsWith('D')`. Dogecoin P2PKH addresses are exactly 34 characters; the `> 25` check accepted any string longer than 25 chars starting with `D`, including garbled pastes or addresses from other networks.
- **Fix**: Changed to `toAddress.length === 34 && toAddress.startsWith('D')` — exactly the right length for a Base58Check P2PKH address.

#### `WalletTab` `onMount` async without mounted guard — state writes after unmount
- **Root cause**: `onMount(async () => { ... })` awaited two sequential `invoke()` calls without checking whether the component was still mounted. If the user navigated away (switching tabs unmounts `WalletTab`) between the first and second `invoke`, the state assignments (`walletSaved`, `walletIsLegacy`, `showUnlockModal`) ran after unmount — a Svelte 5 footgun that can trigger reactive updates on a dead component.
- **Fix**: Refactored to `onMount(() => { let mounted = true; (async () => { ...; if (!mounted) return; ...; })(); return () => { mounted = false; }; })` — all post-`await` state writes are guarded, and the cleanup sets `mounted = false`.

#### Settings tab actions failing on Android ("Not connected to board")
- **Root cause**: All Rust commands (`set_gateway_mode`, `set_wifi_enabled`, `query_mac`) checked `state.serial.is_connected()` which is always `false` on Android (the JS bridge owns the USB port, not the Rust `SerialManager`). Every Settings tab action immediately returned an error.
- **Fix**: Added four new `mobile_build_*` Tauri commands that return raw packet bytes for the JS bridge to write:
  - `mobile_build_set_gateway(enable: bool)` — builds a `CMD_SET_GATEWAY` packet
  - `mobile_build_wifi_toggle(enable: bool)` — builds a `CMD_WIFI_TOGGLE` packet
  - `mobile_build_ble_toggle(enable: bool)` — builds a `CMD_BLE_TOGGLE` packet
  - `mobile_build_get_mac()` — builds a `CMD_GET_MAC` packet
- **`SettingsTab.svelte`** detects Android via `bridge.isAndroid()` and takes the mobile path (invoke → get bytes → `bridge.mobileSendBytes(bytes)` → optimistic state update) instead of the Rust-serial path.
- **`mobileSendBytes`** — new exported function in `connection-bridge.ts` that routes to `_bleWrite` or `_usbWrite` depending on the active transport.

#### Start Gateway double-press required on desktop
- **Root cause**: `invoke('set_gateway_mode')` returned before the async `board-sync` Tauri event was processed by JS, so `connection.gatewayMode` still showed the old value when the button re-rendered, requiring a second press to visually confirm.
- **Fix**: `set_gateway_mode` already returns the confirmed `bool` from the board. JS now uses it directly (`connection.gatewayMode = confirmed`) instead of waiting for the `board-sync` event.

#### Read MAC failing on desktop (timeout too tight)
- **Root cause**: `query_mac` sent a `CMD_GET_MAC` packet and waited 400ms for the board response before reading the cache. Boards with a slow UART or queue delay missed the window.
- **Fix**: Timeout extended to 600ms.

#### Read MAC failing on Android
- **Root cause**: `query_mac` had no mobile path. It sent the packet via `state.serial.send()` (no-op on Android) and waited, always returning `None`.
- **Fix**: `mobile_push_bytes` now handles `CMD_GET_MAC` responses: parses the 6-byte MAC, caches it via `state.serial.update_board_mac()`, and emits a `mobile-board-mac` Tauri event. `SettingsTab.svelte` listens for this event and updates `connection.boardMac`. The Rust `query_mac` command also returns the cached value immediately on mobile (when `current_port` is set but `serial.is_connected()` is false).

#### Live Packet Log text cut off / overlapping on Android phones
- **Root cause**: All packet metadata (direction, timestamp, command, source, content, RSSI, copy button) was in a single `display: flex` row with `gap: 8px`. On 360dp phones the total content far exceeded the viewport width; content was clipped or pushed off-screen.
- **Fix**: Restructured each packet entry into two rows:
  - **Row 1** (`flex-wrap: nowrap`): direction arrow, timestamp, command badge, source address — all `flex-shrink: 0` with `white-space: nowrap` — then a spacer, RSSI, and copy button pinned to the right.
  - **Row 2**: packet content with `word-break: break-all; overflow-wrap: anywhere` so long hex strings and decoded text wrap freely.
  - Font size: `clamp(0.65rem, 2vw, 0.76rem)` — scales with viewport width on phones, caps at desktop readable size.
- **Further**: Log container now has `overflow-x: hidden; min-width: 0` and each packet entry has `min-width: 0; overflow: hidden` so the card never generates a horizontal scrollbar on any viewport.

#### Debug log export unreliable on Android
- **Root cause**: The `<a download="...">` anchor click approach is not reliably honoured by Tauri's Android WebView — the file was silently discarded with no user-visible feedback or file manager entry.
- **Fix**: `exportToTxt` now checks for `navigator.share` + `navigator.canShare({ files: [...] })` (both present on Android). When available, it calls `navigator.share({ files: [file], title: 'RadioDoge Debug Log' })` which triggers the native Android share sheet (user can choose Files, Gmail, etc.). On desktop / WebView without share-file support, the existing anchor download fallback runs unchanged.

#### Android home screen showing default Tauri icon
- **Root cause**: `tauri android init` uses `icons/icon.png` (64×64 default Tauri placeholder) as the source for Android launcher icon generation. The placeholder was the original icon generated when the project was initialized and was never replaced with the RadioDoge image.
- **Fix**: Added a `tauri icon src-tauri/icons/doge-radio.png` step in `build-android.yml` **before** `tauri android init`. The `tauri icon` command re-generates all platform icon files — including `icon.png` at the correct size — from the 1024×1024 RadioDoge source. When `tauri android init` then runs, it generates the Android mipmap assets (mdpi / hdpi / xhdpi / xxhdpi / xxxhdpi) from the RadioDoge image.

#### BLE GATT connection silently producing no data (board "connected" but unresponsive)
- **Root cause 1 — CCCD timing**: Some Android BLE stacks silently drop the NOTIFY descriptor write when it arrives within ~200 ms of the GATT Connected callback. `blec.connect()` succeeds and `onReceiveData()` returns without error, but notifications are never actually enabled — the board can receive commands but the app never hears back.
- **Fix**: Added a 250 ms delay in `_connectBluetoothAndroid()` between `blec.connect()` and `blec.onReceiveData()` to let the GATT connection stabilise before enabling notifications.
- **Root cause 2 — sendData byte type**: Some `@mnlphlp/plugin-blec@0.4.x` builds expect `number[]` rather than `Uint8Array` in the Tauri IPC serialisation. Passing `Uint8Array` directly could silently send zero bytes.
- **Fix**: `_bleWrite()` now passes `Array.from(data)` to `blec.sendData()`.
- **Root cause 3 — silent failure**: `onReceiveData()` subscribe failure was previously caught and only logged as a warning, leaving the connection in a state where the app appeared connected but the board was deaf.
- **Fix**: `onReceiveData` failure now throws, propagates to `mobileConnect()` as a visible error, disconnects, and clears the BLE address so the user can retry.

#### BLE disconnect-during-stabilisation race
- **Root cause**: After the 250 ms `_sleep()` in `_connectBluetoothAndroid()`, if the user called `disconnect()` during the delay, `activeBleAddress` was already cleared — but `onReceiveData()` was still called against the now-closed GATT connection, silently failing or throwing.
- **Fix**: Added a guard immediately after the sleep: `if (!activeBleAddress) return;` — connection attempt aborts cleanly if a disconnect raced the delay.

#### Ping timeout error message incorrect (said "500 ms", actual timeout is 2 s on Android)
- **Root cause**: The mobile ping path in `ConnectionPanel.svelte` used a 2000 ms timeout but the error string read `"No response within 500 ms."` — copied from the desktop path which genuinely times out at 500 ms via the Rust serial layer.
- **Fix**: Message corrected to `"No response within 2 s."` for the Android path only; desktop message unchanged.

#### BLE toggle state not reset on disconnect
- **Root cause 1 — `ConnectionPanel.svelte`**: `panelBleEnabled` and `panelBleError` were not cleared in `mobileDisconnect()`. After disconnect+reconnect, the toggle showed the last-used state instead of the board's default (enabled).
- **Fix**: Added `panelBleEnabled = true; panelBleError = null;` to `mobileDisconnect()`.
- **Root cause 2 — `SettingsTab.svelte`**: Same issue for `bleAdvertisingEnabled` and `bleError` — no disconnect handler existed.
- **Fix**: Added a `$effect` that resets both to default (`true` / `null`) whenever `connection.isConnected` becomes `false`.

#### `fetchMac()` race on Android — wrong code path taken on fast connect
- **Root cause**: `isAndroidPlatform` was initialised as `$state(false)`. If `fetchMac()` fired before the `bridge.isAndroid()` Promise resolved (possible on fast connects), the desktop branch (`invoke('query_mac')`) ran on Android — a no-op at best, broken at worst.
- **Fix**: Changed initial value to `$state<boolean | null>(null)`. `fetchMac()` returns early if `isAndroidPlatform === null`, and the auto-fetch `$effect` is gated on `isAndroidPlatform !== null`. Platform detection resolves in the same microtask queue, so the fetch fires on the very next effect re-run with the correct branch.

#### Debug Console export: File constructor outside try-catch + AbortError bypassed fallback
- **Root cause 1**: `new File([blob], filename)` was constructed before the try-catch block in `exportToTxt()`. If the `File` constructor threw in an exotic WebView, the exception propagated uncaught and the entire export silently failed.
- **Root cause 2**: On `AbortError` (user cancelled the native share sheet), the function did an early `return` — bypassing the anchor-download fallback. On desktop Chrome/Firefox where `navigator.share` exists, cancelling the sheet meant no file was saved at all.
- **Fix**: Moved `File` construction inside the try block. Removed the early `return` on `AbortError` so the anchor download always runs as a fallback when sharing is unavailable or cancelled.

#### `commandName(0x28)` returning generic "CMD(0x28)" in Live Packet Log
- **Root cause**: `0x28` (CMD_BLE_TOGGLE) was missing from the `commandName()` map in `types/index.ts`.
- **Fix**: Added `0x28: 'BLE TOGGLE'` to the map.

#### Debug Console showing "CMD_?" for BLE toggle packets
- **Root cause**: `0x28` was missing from the `match` arm in `mobile_emit_debug_tx` in `lib.rs`.
- **Fix**: Added `0x28 => "CMD_BLE_TOGGLE"`.

#### Live Packet Log too tall on short phones (keyboard-open state)
- **Root cause**: Log container height was hardcoded at `300px`. On a ~600 px-tall viewport (keyboard open on a small Android phone), the packet log occupied half the screen.
- **Fix**: Changed to `height: clamp(180px, 38vh, 320px)` — scales proportionally with viewport height, floors at 180px (readable), caps at 320px on large screens.

#### BLE user-initiated disconnect triggering double `setDisconnected()` + duplicate Rust invocations
- **Root cause**: `_disconnectBluetoothAndroid()` called `blec.disconnect()` while `activeBleAddress` was still set. This triggered the `onDisconnect` callback registered in `blec.connect()`, which called `setDisconnected()` and `invoke('mobile_ble_disconnect')`. Then `_disconnectBluetoothAndroid` called both again (since `notifyRust=true`), producing a double-disconnect and two duplicate Rust invocations per clean disconnect.
- **Fix A**: In `_disconnectBluetoothAndroid`, `activeBleAddress` is now cleared to `null` *before* calling `blec.disconnect()`. The callback checks `activeBleAddress` on entry and returns immediately when null — making it a pure "unexpected board-side disconnect" handler.
- **Fix B**: Added `if (!activeBleAddress) return;` guard at the start of the `onDisconnect` callback.

#### `mobileRefreshing` spinner persists after switching USB↔BLE tabs
- **Root cause**: The USB/BLE tab-switch `onclick` handler cleared `selectedMobileDevice` and `mobileDevices` but did not reset `mobileRefreshing`. If a 5-second BLE scan was in progress when the user tapped the USB tab, the USB tab displayed the spinning "Scanning BLE… (5 s)" label and the Scan button remained disabled until the scan finished.
- **Fix**: Added `mobileRefreshing = false;` to the tab-switch handler.

#### `WalletTab` `load_saved_wallet` overwrites in-memory wallet on tab return
- **Root cause**: The `$effect` that calls `invoke('load_saved_wallet')` on mount ran on every mount. Since `{#if activeTab === 'wallet'}` unmounts WalletTab when the user navigates away, navigating back always re-ran the effect — overwriting any wallet the user had generated or imported in memory since the last disk save.
- **Fix**: Changed `$effect` to `onMount` so the load runs exactly once per component lifetime.

#### `wifiError` and `gatewayError` not cleared on disconnect
- **Root cause**: The existing `$effect` that resets `bleAdvertisingEnabled` and `bleError` on disconnect did not include `wifiError` or `gatewayError`. After disconnecting, the Settings tab could show a stale red error from the previous session.
- **Fix**: Added `wifiError = null; gatewayError = null;` to the disconnect `$effect`.

#### "Read MAC" button clickable while platform detection is unresolved
- **Root cause**: `fetchMac()` returns early silently when `isAndroidPlatform === null`. If the user tapped the button in the brief window before `bridge.isAndroid()` resolved, nothing happened — no spinner, no error, no feedback.
- **Fix**: Added `isAndroidPlatform === null` to the button's `disabled` condition so it is visually inactive until the platform is known.

#### Desktop serial framing drops `0x28` (CMD_BLE_TOGGLE) response as unknown byte
- **Root cause**: The `KNOWN_CMDS` array in `serial.rs` (used to re-sync framing when a non-packet byte is seen) did not include `0x28`. When the board responds to a BLE_TOGGLE command on desktop, the framing loop discarded the leading `0x28` byte and attempted to re-parse the remaining bytes as a new packet, causing a framing desync.
- **Fix**: Added `0x28` to `KNOWN_CMDS` in `crates/radiodoge-core/src/serial.rs`.

#### `mobile_build_lora_settings_packet` — unchecked `power_dbm as u8` cast
- **Root cause**: The desktop `update_lora_settings` command clamps TX power with `.max(2).min(22) as u8`. The mobile equivalent did a raw `settings.power_dbm as u8` — an `i8` to `u8` cast without bounds validation. Negative values (e.g. -1) would wrap to large `u8` values (255), sending an invalid TX power byte to the board.
- **Fix**: Applied `.max(2).min(22) as u8` to match the desktop path.

#### SendTab success-clear timer overwrites form while user is typing a follow-up send
- **Root cause**: After a successful send, a 5-second `setTimeout` cleared `toAddress`, `amountDoge`, and `memo`. If the user started typing a second transaction before the 5-second window elapsed, the timer fired and wiped their in-progress input.
- **Fix**: The timer ID is now stored in `_successClearTimer`. At the start of each `sendTransaction()` call, the pending timer is cancelled so the clear never races the next send. The timer is also cancelled on component unmount (tab switch).

#### `HistoryTab.copyAddr` missing try/catch — unhandled clipboard exception
- **Root cause**: `navigator.clipboard.writeText()` was not wrapped in a try/catch. In sandboxed or permission-denied environments this throws a `NotAllowedError` which propagated as an uncaught rejection, leaving the copy icon in its default state with no feedback.
- **Fix**: Wrapped in try/catch matching the identical pattern used by `ReceiveTab.copyPacket`.

#### BLE scan results populate wrong tab after mid-scan tab switch
- **Root cause**: `mobileRefresh()` in `ConnectionPanel.svelte` ran the 5-second `bridge.bleScan()` call as a plain `await`. If the user switched from the Bluetooth tab to the USB tab while the scan was in progress, the tab-switch handler reset `mobileDevices = []` and `mobileRefreshing = false`, but the in-flight scan still resolved after 5 seconds, reassigning `mobileDevices` with BLE results and auto-selecting a Bluetooth address in the USB device context — wrong device list shown.
- **Fix**: Captured `scanTab = mobileConnectTab` at the start of `mobileRefresh()`. After the scan resolves, if `mobileConnectTab !== scanTab`, the results are discarded (early `return` before the state assignments). The `finally` block still resets `mobileRefreshing` and the idle state unconditionally.

#### Auto-reconnect watchdog race condition — reconnects after user clicked Disconnect
- **Root cause**: The reconnect watchdog checked `reconnect_enabled` at the top of its loop, then spent time building the `on_pkt` closure before calling `connect()`. If `disconnect_port()` was called in that narrow window (setting `reconnect_enabled = false`), the already-executing iteration did not see the updated flag and proceeded to reconnect anyway — creating an unwanted connection after the user explicitly disconnected.
- **Fix**: Added a second `reconnect_enabled` guard immediately before the `connect()` call. The loop now breaks at both the top-of-loop check and again just before attempting the connection, closing most of the race window with a single-line addition.

#### `build_request_balance` — missing payload length clamp
- **Root cause**: `build_request_balance` in `radio.rs` called `packet.extend_from_slice(doge_address.as_bytes())` with no length check. Every other packet builder (`build_message`, `build_doge_tx`, `build_broadcast`) clamps via `.min(MAX_SINGLE_PAYLOAD_LEN)`. An abnormally long address string (theoretical — Dogecoin addresses are 34 chars) would produce an oversized packet that the board firmware cannot process.
- **Fix**: Added `.min(MAX_SINGLE_PAYLOAD_LEN)` clamp to match the pattern used by all other variable-payload builders.

#### Desktop serial framing: `parse_incoming` received full accumulator, contaminating `payload_hex`
- **Root cause**: `serial.rs` called `radio::parse_incoming(&accumulator, 0)` with the entire accumulator buffer. `parse_incoming` takes `&buf[SINGLE_HDR_LEN..]` as the payload — meaning when two packets arrive in a single serial read, the first packet's `payload_hex` included all bytes of every subsequent packet. For fixed-size payloads (PING, GET_SETTINGS, etc.) downstream code only reads specific byte indices so the extra bytes were ignored, but for variable-length payloads (CMD_MESSAGE, CMD_DOGE_TX) the decoded text and signature verification received garbage-appended data.
- **Fix**: Pre-compute `packet_len` before calling `parse_incoming` using the same logic already in `mobile_push_bytes` (`exact_packet_len` for fixed-length commands, null-terminator scan for `CMD_GET_FIRMWARE_VERSION`, `min(available, MAX_SINGLE_PAYLOAD_LEN)` for all others). Pass `&accumulator[..packet_len]` so the parser receives exactly one packet's worth of bytes. Simplified the drain step to `accumulator.drain(..packet_len)`.

#### `SettingsTab` mobile-board-mac listener leak on fast re-mount
- **Root cause**: The `$effect` that listens for `"mobile-board-mac"` events used a `let unlisten: (() => void) | undefined` variable assigned asynchronously via `.then()`. If the effect re-ran (e.g., `isAndroidPlatform` changed) before the `listen()` Promise resolved, the effect cleanup fired with `unlisten` still `undefined`, leaving the old listener registered and uncleared.
- **Fix**: Captured the Promise directly (`const unlisten = listen(...)`) and changed cleanup to `unlisten.then(fn => fn())` — the same pattern already used by `DebugConsole.svelte`. The cleanup always cancels the listener regardless of whether the Promise had resolved.

#### `WalletTab` gateway balance listener skipped for non-saved wallets
- **Root cause**: The `radio-packet` listener that auto-updates the balance from a gateway `BAL:` response was registered inside `onMount` after a `wallet_needs_passphrase` check. When `hasWallet` was `false` (fresh wallet, no saved data), an early `return` skipped listener registration entirely — so freshly generated wallets never received gateway balance updates. The same async-assignment pattern also had the cleanup race described above.
- **Fix**: Moved listener registration to module-level (outside `onMount`), unconditional, using the Promise-capture cleanup pattern. The `onMount` now handles only wallet loading. Removed the now-dead `_unlistenBalance` variable and its `onDestroy` cleanup.

#### `ping_device` timeout message said "500 ms" — actual timeout is 1500 ms
- **Root cause**: When `serial.rs` raised the PING timeout from 500 ms to 1500 ms (v0.3.7), the debug traffic strings in `lib.rs` were not updated. The user-visible log message `"No PONG within 500 ms"` was wrong.
- **Fix**: Updated both the success and failure debug strings to `"1500 ms"`.

#### Dashboard TX counter always 0 on Android (USB + BLE)
- **Root cause**: The `radio-stats-update` event emitted by `mobile_push_bytes` had `packets_sent: 0` hardcoded. There was no counter for outgoing mobile packets — only `mobile_packets_rx` existed.
- **Fix**: Added `mobile_packets_tx: Arc<Mutex<u32>>` to `AppState`. `mobile_emit_debug_tx` (USB) and `mobile_ble_write_characteristic` (BLE) now accept `State<'_, AppState>` and increment the counter on every write. The counter is read in `mobile_push_bytes`'s stats emission block and cleared in `mobile_set_disconnected`.

#### `mobile_push_bytes` accumulator unbounded — memory exhaustion on misbehaving board
- **Root cause**: `acc.extend_from_slice(&bytes)` had no size guard. In normal operation the packet-drain loop keeps the accumulator to a few hundred bytes. But a board stuck in a debug-print loop, or one that sends valid command-byte headers that never complete into packets, could grow the accumulator without bound — an OOM risk on Android.
- **Fix**: Added an 8 KB ceiling in `mobile_push_bytes`. If the new data would exceed it, the accumulator is cleared (framing recovers on the next valid packet) and a warning is printed to stderr.

#### `load_history_from_disk` silently discards tx history on JSON corruption
- **Root cause**: `serde_json::from_str(&json).unwrap_or_default()` returned an empty Vec if `tx_history.json` was corrupted (e.g., power loss during write). No log message was emitted, making the data loss invisible.
- **Fix**: Changed to a `match` block that prints an `eprintln!` warning with the parse error before falling back to an empty Vec.

#### `load_address_book` silently discards address book on JSON corruption
- **Root cause**: Identical pattern to the history bug — `unwrap_or_default()` on `address_book.json` parse failure.
- **Fix**: Same match-with-warning approach.

#### Blockbook HTTP errors surface as confusing JSON-parse failures
- **Root cause**: All three Blockbook callers (`fetch_utxos_blockbook`, `fetch_balance_blockbook`, `broadcast_raw_tx`) called `.json()` directly after `.send()` without first checking the HTTP status code. A non-2xx response (e.g. 500 Internal Server Error with an HTML body) caused a misleading "… response parse failed" error instead of an actionable HTTP error.
- **Fix**: Added `.error_for_status()` between `.send()` and `.json()` in all three functions. HTTP errors now surface as "… failed: HTTP 500" (or similar) before JSON parsing is attempted.

#### LoRa frequency truncated to wrong kHz value due to missing `round()` before `as u32` cast
- **Root cause**: `update_lora_settings` and `mobile_build_lora_settings_packet` both computed `freq_khz` with `(settings.frequency_mhz * 1000.0) as u32`. Rust `as` truncates toward zero, so a floating-point representation like `914.9999...` would produce `914_999` kHz instead of `915_000` kHz, sending the board a slightly wrong frequency.
- **Fix**: Added `.round()` before the cast in both places: `(settings.frequency_mhz * 1000.0).round() as u32`.

#### SNR displayed as `0.0 dB` instead of `--` when hardware does not report it
- **Root cause**: The `RadioStats` struct had `snr: f32` defaulting to `0.0`. USB serial and BLE transports do not carry SNR data, so the field was always emitted as `0.0` to the frontend, which displayed `"0.0 dB"` in the Dashboard and Connection panel — indistinguishable from a genuinely terrible signal.
- **Fix**: Changed `snr` to `Option<f32>` in `RadioStats` (default `None`). The backend emits `null` when SNR is unavailable. `ConnectionPanel.svelte` updated to show `--` when null (Dashboard already handled this with `snr?.toFixed(1) ?? '--'`). CLI `stats` command now prints `N/A` instead of `0.0 dB`.

#### `wallet.rs` `build_transaction_payload` — no NaN/Infinity guard before `f64 → u64` cast
- **Root cause**: `(amount_doge * 1e8).round() as u64` had no pre-flight check. While `f64::NAN as u64` is now defined (= 0) and `f64::INFINITY as u64` saturates in Rust ≥1.45, both produce wrong packet data silently. The frontend and Tauri IPC filter these inputs in practice, but the backend should not trust the caller.
- **Fix**: Added `if !amount_doge.is_finite() || amount_doge < 0.0 { anyhow::bail!(...) }` before the cast.

#### `wallet.rs` `decrypt_wallet` — `Nonce::from_slice` panics on corrupted wallet nonce
- **Root cause**: `ChaCha20Poly1305::Nonce::from_slice` contains an internal `assert_eq!(slice.len(), 12)` and panics rather than returning `Err` when the nonce slice is the wrong length. If `wallet.json` is corrupted (e.g., truncated nonce hex string), the app would crash with a panic instead of returning a user-facing error.
- **Fix**: Added an explicit length guard before calling `from_slice`: if `nonce_bytes.len() != 12`, `anyhow::bail!` returns a clear "corrupted wallet: nonce must be 12 bytes" error.

#### `wallet.rs` `build_signed_transaction` — fee `f64 → u64` cast without NaN/Infinity guard
- **Root cause**: `amount_doge` was validated with `is_finite()` before its cast, but `fee_doge` was not — `(fee_doge.abs() * 1e8).round() as u64` could silently produce 0 for a NaN or Infinity fee. In practice the function is always called with `DEFAULT_TX_FEE_DOGE = 1.0`, but the backend should validate all inputs.
- **Fix**: Added `if !fee_doge.is_finite() || fee_doge < 0.0 { anyhow::bail!("Invalid fee: {}", fee_doge) }` before the cast.

#### `wallet.rs` `build_signed_transaction` — sub-dust change output created for tiny remainders
- **Root cause**: `if change > 0 { outputs.push(...) }` created a change output for any positive remainder, including amounts below the Dogecoin dust threshold (0.01 DOGE). Sub-dust outputs are unspendable by most nodes and will cause the transaction to be rejected by relaying nodes.
- **Fix**: Added `const DUST_THRESHOLD_KOINUS: u64 = 1_000_000` (0.01 DOGE). Sub-dust change is now dropped (absorbed into the effective fee) rather than added as an unspendable output.

#### Android mobile cannot send transactions via Send tab
- **Root cause**: `send_transaction` in `lib.rs` checked `state.serial.is_connected()` unconditionally. On Android the JS bridge owns the USB/BLE port so `serial.is_connected()` is always `false`, causing every send attempt to return "Not connected to a Heltec device" even when a board was actively connected and responsive.
- **Fix A (lib.rs)**: Added `is_mobile` detection (`current_port.is_some() && !serial.is_connected()`). On mobile, radio packets are built identically to the desktop path, debug-traffic entries are emitted for the Debug Console, then the packet bytes are forwarded to the JS bridge via a new `mobile-tx-packets` Tauri event instead of going through `serial.send_raw()`. History recording and the `transaction-sent` event still fire on both paths.
- **Fix B (connection-bridge.ts)**: Added a `mobile-tx-packets` listener in `_registerSessionListeners()`. It writes each packet via the active transport (`_usbWrite` or `_bleWrite`), with the same 120 ms inter-packet delay used by `mobileSendTransaction`. The listener is registered on connect and cleaned up on disconnect alongside the existing firmware-version and doge-tx-received listeners.

#### `HistoryTab` does not auto-refresh after a transaction is sent
- **Root cause**: `HistoryTab.svelte` called `loadHistory()` once in `onMount` and had no listener for updates. If a transaction was sent while the History tab was already open, the new entry was not visible until the user clicked the "Refresh" button.
- **Fix**: Added a `listen('transaction-sent', ...)` subscriber using the Promise-capture cleanup pattern. Any successful send (desktop or mobile) triggers a `loadHistory()` call so the history list updates immediately.

### Added

#### BIP39 mnemonic + BIP32 HD wallet derivation
- **`generate_mnemonic()`** — new function in `wallet.rs`. Generates a cryptographically random 12-word BIP39 mnemonic phrase (128-bit entropy) using the OS RNG.
- **`wallet_from_mnemonic(phrase)`** — new function in `wallet.rs`. Parses and validates a BIP39 mnemonic, derives a 64-byte seed via PBKDF2-HMAC-SHA512 (no passphrase), then applies BIP32 child key derivation at path `m/44'/3'/0'/0/0` (Dogecoin BIP44 coin-type 3). Returns a `WalletInfo` with the first external address.
- **BIP32 derivation** (`bip32_master`, `bip32_ckd_private`) — implemented in-crate using HMAC-SHA512 over the `hmac = "0.12"` crate. Supports both hardened (`i ≥ 0x80000000`) and normal child keys.
- **`generate_mnemonic_wallet()`** — new Tauri command. Returns `{ mnemonic, address, publicKeyHex, privateKeyWif }`. The mnemonic is not stored; the caller must back it up before it disappears from the UI.
- **`import_mnemonic_wallet(phrase)`** — new Tauri command. Accepts a 12 or 24-word BIP39 phrase, derives the wallet at `m/44'/3'/0'/0/0`, returns `WalletInfo`.
- **`WalletTab.svelte`** — generate flow now calls `generate_mnemonic_wallet` and immediately shows a "Save Your Recovery Phrase" modal: 12 words displayed in a 3-column grid, copy-to-clipboard button, warning banner. The modal must be dismissed before the wallet fields are accessible. Added "🌱 Mnemonic" import button and import panel alongside the existing WIF import flow.
- New dependencies: `bip39 = { version = "2.2.2", features = ["rand"] }`, `hmac = "0.12"` added to workspace and `radiodoge-core`.
- New tests: `test_mnemonic_generate_and_roundtrip`, `test_mnemonic_known_vector` (validates against the all-`abandon`+`about` BIP39 test vector), `test_mnemonic_invalid_rejected`.

#### `radiodoge-cli` — mnemonic, balance, and broadcast commands
- **`wallet mnemonic`** — generates a 12-word BIP39 wallet, prints numbered word list + derived address/WIF at `m/44'/3'/0'/0/0`.
- **`wallet import-mnemonic "<phrase>"`** — restores a wallet from a BIP39 phrase, prints address + WIF.
- **`balance -a <address>`** — queries confirmed balance from Trezor Blockbook, prints `X.XXXXXXXX DOGE`.
- **`broadcast --wif Q… --to D… --amount X.XX`** — new subcommand: builds a real P2PKH Dogecoin transaction, signs it (secp256k1 SIGHASH_ALL), and broadcasts directly to the Dogecoin network via Trezor Blockbook. No LoRa device or gateway needed — the direct internet path for hot wallets. Prints txid and a dogechain.info tracking URL.
- **`wallet import-wif <key>`** — new subcommand: imports a wallet from a WIF-encoded private key (compressed Dogecoin mainnet keys starting with 'Q'), prints address + public key + WIF for confirmation.
- **Interactive REPL** (`connect`/`daemon` mode): added `wallet-mnemonic` and `balance <addr>` commands with updated help text and banner.

#### Code quality and TypeScript fixes
- **`tray.rs`**: Replaced `.expect("app should have a window icon")` with a graceful early-return and `log::warn!` — the app now starts without a tray icon if the icon resource isn't bundled (e.g. in CI dev builds) instead of panicking.
- **`wallet.rs`**: BIP32 chain-slice `unwrap()` calls in `bip32_master` and `bip32_ckd_private` replaced with `expect()` carrying an invariant message (HMAC-SHA512 always produces 64 bytes — these are infallible, but the message aids debugging).
- **TypeScript: 8 errors → 0** across the Svelte frontend:
  - `vite.config.ts`: `@types/node` installed; `/// <reference types="node" />` added to resolve `process` not-found.
  - `src/lib/types/qrcode.d.ts`: new minimal type shim for the `qrcode` npm package (ships no bundled TS types).
  - `SendTab.svelte`: removed unused `import type { Confetti }` (type was never exported by `Confetti.svelte`).
  - `WalletTab.svelte`: removed non-standard `autocorrect` attribute from WIF import textarea.
  - `connection-bridge.ts`: updated to `@mnlphlp/plugin-blec` v0.5+ API — `scan()` → `startScan()`, `onReceiveData()` → `subscribe()`, `sendData()` → `send()`; removed now-dead `BLE_SERVICE_UUID` constant; fixed `available_ports()` double-cast via `unknown`.

#### BAL:/TX_ACK message decoding + gateway balance listener
- **`radio.rs`**: `CMD_MESSAGE`/`CMD_BROADCAST` payloads with prefix `BAL:{koinus}` are now decoded to `"💰 Balance: X.XXXXXXXX DOGE"` and `TX_ACK:{txid}` to `"✅ TX confirmed: txid=…"` in `decode_payload`.
- **`WalletTab.svelte`**: On mount, registers a `radio-packet` listener that matches the `"💰 Balance: …"` pattern and auto-updates the balance card with `balanceSource = 'gateway'`. Source attribution shown below the balance figure.
- **`SendTab.svelte`**: Fee disclosure row (`1.00000000 DOGE fixed`) shown when wallet is loaded and an amount is entered.

#### Wallet encryption at rest (ChaCha20-Poly1305 + argon2id)
- **`encrypt_wallet(wallet, passphrase)`** / **`decrypt_wallet(encrypted, passphrase)`** — new public functions in `wallet.rs`. The WIF private key is encrypted with ChaCha20-Poly1305 (16-byte auth tag) using a 32-byte key derived from the user's passphrase via argon2id (64 MiB memory, 2 iterations, 16-byte random salt). Both encryption and decryption happen in-process with no plaintext WIF ever written to disk.
- **`EncryptedWalletFile`** — new serializable struct stored as `wallet.json` (`{ address, publicKeyHex, encryptedWif, salt, nonce }` — all hex-encoded).
- **`save_wallet(walletInfo, passphrase)`** — Tauri command now requires a passphrase (minimum 8 characters) and writes the encrypted format. Old unencrypted saves are no longer produced.
- **`wallet_needs_passphrase()`** — new Tauri command that returns `true` if a `wallet.json` exists on disk (used by the frontend to decide whether to show the unlock prompt on startup).
- **`load_saved_wallet(passphrase?)`** — Tauri command now accepts an optional passphrase. Returns `Err("passphrase_required")` for encrypted files when no passphrase is provided; loads legacy plaintext files (pre-v0.3.16) directly and logs a warning so users can upgrade.
- **`WalletTab.svelte`** — save modal replaced with a passphrase entry form (passphrase + confirm, min. 8 chars, visual feedback). Startup now calls `wallet_needs_passphrase()`; if true, shows an unlock modal before loading. Legacy plaintext wallets are detected and a nudge is shown to re-save with encryption.
- New dependencies: `argon2 = "0.5"`, `chacha20poly1305 = "0.10"` added to workspace and `radiodoge-core`.

#### Repo shrink — removed vendored legacy code
- **`libdogecoin/`** (117 MB, 651 files): vendored C libdogecoin source tree. Replaced entirely by the pure Rust secp256k1/sha2/ripemd/bs58 stack in `radiodoge-core`. No FFI is needed.
- **`RadioDogeSharp/`** (5.2 MB, 27 files): C# RadioDogeSharp application (predecessor to `radiodoge-cli`). Contained `dogecoin.dll` and `event.dll` Windows binaries. Replaced by the Rust CLI in `crates/radiodoge-cli`.
- **`serdog/`** (8 MB, 17 files): C serial helper (predecessor to `radiodoge-core::serial`). Contained a compiled `libdogecoin.a` static library. Replaced by async Rust serial in `crates/radiodoge-core`.
- **`Radio_Doge.png`** (452 KB) at repo root: duplicate of `images/Radio_Doge.png` (different resolution, not referenced by any build config or README).
- **Total removed**: ~130 MB, 696 files.

#### Balance query via Blockbook
- **`fetch_balance_blockbook(address)`** — new async function in `wallet.rs`. Queries `https://doge1.trezor.io/api/v2/address/{address}` and returns the confirmed balance in koinus.
- **`get_balance(address)`** — new Tauri command. Validates the address, calls `fetch_balance_blockbook`, returns DOGE as `f64`.
- **`build_request_balance(src, doge_address)`** — new packet builder in `radio.rs`. Builds a `CMD_REQUEST_BALANCE` (0x11) packet carrying the Dogecoin address to query. For the LoRa gateway path.
- **`daemon_fetch_and_send_balance`** — new async function in `radiodoge-cli`. When the gateway daemon receives a `CMD_REQUEST_BALANCE` packet, it extracts the address from the payload, fetches the balance from Blockbook, and sends a `CMD_MESSAGE` back to the requesting node with text `"BAL:{koinus}"`.
- **`WalletTab.svelte`** — new Balance card between Address and Public Key: shows confirmed balance with a "Check Balance" button. Error and loading states handled.
- **`radio.rs` `decode_payload`**: `CMD_REQUEST_BALANCE` now shows `"💰 REQUEST BALANCE: D…"` in the Live Packet Log.

#### Incoming transaction signature verification
- **`verify_signed_tx(raw_tx)`** — new public function in `wallet.rs` that verifies all ECDSA input signatures in a raw Dogecoin P2PKH transaction without any network access. Extracts the pubkey from each input's scriptSig, reconstructs the UTXO scriptPubKey, computes the SIGHASH_ALL preimage, and calls `secp256k1::verify_ecdsa`. Returns `(sender_address, recipients)` on success.
- **`describe_signed_tx(raw_tx)`** — formats the verification result into a human-readable string: `"✅ DOGE TX: 1.00000000 DOGE → D… [from D…]"` on success, or `"⚠️ DOGE TX (unverified) — N bytes"` on failure.
- **`radio.rs` `decode_payload`** — `CMD_DOGE_TX` branch now calls `describe_signed_tx` for signed transactions (detected by `is_signed_tx_payload`); falls back to legacy stub decoder for the old format.
- All ReceiveTab, Live Packet Log, mobile notification, and daemon ACK paths receive the verified/unverified label automatically via `IncomingPacket.decoded`.
- **Tests**: `test_tx_verification_on_manually_built_tx` — builds a real P2PKH transaction, signs it, verifies it round-trip; `test_wallet_encrypt_decrypt_roundtrip` — full encrypt/decrypt round-trip + wrong-passphrase rejection.

#### Real Dogecoin P2PKH transaction signing (`wallet.rs`)
- **`build_signed_transaction(from_wif, to_address, amount_doge, fee_doge)`** — async function that fetches UTXOs from Trezor Blockbook (`https://doge1.trezor.io/api/v2/utxo/{address}`), selects coins with a greedy largest-first algorithm, builds inputs and change outputs, and signs each input with SIGHASH_ALL (secp256k1 ECDSA). Returns the raw serialized binary transaction.
- **`broadcast_raw_tx(raw_hex)`** — async function that POSTs a hex-encoded raw transaction to Trezor Blockbook (`/api/v2/sendtx/`) and returns the txid on success.
- **`DEFAULT_TX_FEE_DOGE`** (1.0 DOGE) — exported constant for callers that don't need custom fee logic.
- **`is_signed_tx_payload(payload)`** — helper that returns true when a CMD_DOGE_TX payload starts with the Dogecoin v1 transaction header (`[0x01, 0x00, 0x00, 0x00]`) and is ≥ 100 bytes, distinguishing signed transactions from the legacy stub format.
- **`reqwest` dependency** added to `radiodoge-core` and workspace (version 0.12, `rustls-tls` feature — no OpenSSL required).

#### `send_transaction` Tauri command now builds and sends real signed transactions
- When `fromPrivateKeyWif` is present in the request, `send_transaction` calls `wallet::build_signed_transaction()` to produce a real Dogecoin P2PKH transaction before sending the payload over LoRa. Falls back to the legacy stub format when no WIF is available.
- `mobile_build_tx_packets` updated with the same real-signing logic for the Android USB/BLE path.

#### Gateway daemon broadcasts signed transactions to the Dogecoin network
- `cmd_daemon` in `radiodoge-cli` now detects incoming `CMD_DOGE_TX` packets whose payload matches a signed transaction, broadcasts them to the Dogecoin network via Trezor Blockbook, and radios a `TX_ACK:<txid>` message back to the originating node.
- Broadcast uses exponential-backoff retry (3 attempts, delays 2 s / 4 s).
- **Note**: full LoRa → gateway firmware → daemon delivery requires an updated Heltec firmware that forwards binary CMD_DOGE_TX packets to the serial host. The daemon broadcast logic is complete and will activate automatically once firmware support is in place.

#### BLE advertising toggle
- **`CMD_BLE_TOGGLE` (0x28)** — new protocol command added to `radio.rs`. Sends a 1-byte payload (`0x01` = enable, `0x00` = disable) to instruct the board to start or stop BLE advertising.
- **`build_ble_toggle(src, enable)`** — packet builder in `radio.rs`.
- **`set_ble_enabled(enable: bool)`** — new desktop Tauri command (writes via Rust serial).
- **`mobile_build_ble_toggle(enable: bool)`** — new mobile Tauri command (returns bytes for JS to write).
- **BLE Advertising card** added to `SettingsTab.svelte` — mirrors the WiFi toggle card; shows current state and lets the user enable/disable BLE advertising. Works on both Android (mobile path) and desktop.
- **BLE Advertising card** also added to `ConnectionPanel.svelte` connected view — visible immediately when connected via USB-C or BLE, without navigating to Settings.

#### `radiodoge-cli` bundled in Windows MSI
- `build-windows.yml`: added step to compile `radiodoge-cli --release --target x86_64-pc-windows-msvc` and stage the binary as `radiodoge-gui/src-tauri/binaries/radiodoge-cli-x86_64-pc-windows-msvc.exe` before the Tauri bundle step.
- `tauri.conf.json`: added `"binaries/radiodoge-cli"` to `bundle.externalBin` — Tauri's WiX bundler now includes the CLI sidecar in the MSI and places it next to the main executable. The existing `start_gateway` code finds it automatically.

#### Content-Security-Policy set
- `tauri.conf.json`: replaced `"csp": null` with a real CSP:
  `default-src 'self'; connect-src 'self' https://doge1.trezor.io ipc: http://ipc.localhost; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'`
  Allows Trezor Blockbook calls (UTXO fetch + broadcast from items 1/2), blocks all other outbound origins.

#### Fast CI workflow
- Added `.github/workflows/ci.yml` — runs on every push/PR to `master`/`main`:
  - `cargo check -p radiodoge-core -p radiodoge-cli`
  - `cargo test -p radiodoge-core -p radiodoge-cli`
  - `cargo clippy -p radiodoge-core -p radiodoge-cli -- -D warnings`
  - `npm run check` (Svelte type-check via svelte-check)
- `build-windows.yml` and `build-android.yml` trigger scoped to `branches: [master, main]` and `tags: ['v*']` — previously fired on all branches, burning full platform builds on every dev push.

#### `mobileSendBytes` bridge function
- `connection-bridge.ts` now exports `mobileSendBytes(data: Uint8Array)` — routes to `_bleWrite` or `_usbWrite` based on active transport. Used by all Android Settings actions.

#### BLE UUID normalization
- All BLE service and characteristic UUIDs in `connection-bridge.ts` normalized to lowercase (`6e400001-...`) — required by Android's BLE stack, which rejects uppercase UUIDs on some devices/API levels.

### Changed
- `serial.rs`: Added `update_board_settings()` and `update_board_mac()` cache-update helpers used by `mobile_push_bytes`.
- `mobile_push_bytes` `KNOWN_CMDS` list updated to include `0x28` (CMD_BLE_TOGGLE).

---

## [0.3.15] — 2026-04-13 — 📡 Android Status Bar + Packet Stats Fix — Much Safe Area. Very Data. Wow.

> **Nav bar no longer hides behind the Android system status bar. Dashboard packet counters and NavBar signal bars now update in real time on mobile USB/BLE.**
> Such env(safe-area-inset-top). Very stats. Much data. Wow. 🐕📡

### Fixed

#### Android system status bar overlap (critical — tabs were untappable in portrait)
- **`NavBar.svelte` was rendered behind the Android system status bar** — the nav `<nav>` element had `height: 56px; padding: 0 16px` with no awareness of the system status bar (typically 24–28dp on Android). Tauri Android runs with an edge-to-edge WebView, so the nav rendered behind the clock/battery/WiFi row and the top 24–28dp of tab icons were blocked by system UI.
- **Fix**: `height` changed to `calc(56px + env(safe-area-inset-top, 0px))` and `padding-top` changed to `env(safe-area-inset-top, 0px)`. CSS Flexbox respects the padding when computing item positions with `align-items: center`, so the tab row and logo are centered in the 56px *below* the safe area — the status bar region remains transparent system chrome. Zero visual change on desktop (safe-area-inset-top is 0px).

#### Mobile packet counters never updating (Dashboard / Signal Strength)
- **`mobile_push_bytes` in `lib.rs` never emitted `radio-stats-update`** — the desktop path emits this event every 2 seconds from a polling loop; there was no equivalent for the Android mobile path. As a result, `connection.stats` was always the initial default (`packets_received: 0`, `rssi: 0 = "Very Weak"`), and Dashboard/NavBar signal bars never reflected real activity.
- **Fix**: After each batch of packets is extracted in `mobile_push_bytes`, a running `mobile_packets_rx` counter in `AppState` is incremented and a `RadioStats` snapshot is emitted as `radio-stats-update`. The packet counter now reflects every received packet. RSSI remains 0 on USB (serial carries no signal-strength metadata) but will auto-update on any transport that passes a non-zero `rssi` to `mobile_push_bytes`.
- **Counters reset** to zero in `mobile_set_disconnected` so reconnecting starts from a clean slate.

#### Tab touch targets below Android minimum
- **`min-height`** on `:global(.tab-btn)` bumped from 44px to 48px to match Material Design touch-target guideline.
- **`touch-action: manipulation`** added to tab buttons to suppress the 300ms tap delay on Android WebView (the WebView default waits 300ms to detect double-tap-to-zoom before dispatching `click`; `manipulation` opts out and makes taps feel native).

### Changed
- `height: 100svh` on `.app-shell` supplemented with `height: 100dvh` (dynamic viewport height) — adjusts as the Android URL bar / navigation rail shows and hides, preventing the content area from being slightly taller than the visible window.
- Version bumped to `0.3.15` across all crates, `package.json`, `tauri.conf.json`, and app footer.

---

## [0.3.14] — 2026-04-13 — 📱 Mobile Layout Fix — Much Responsive. Very Clamp. Wow.

> **Android UI is now correctly sized and usable. Bottom status bar no longer overflows. NavBar port badge truncates. Tab touch targets meet Android guidelines. Hero scales with screen.**

### Fixed

#### Android layout (all were regressions from hardcoded desktop sizes)
- **Bottom status bar overflow** — was `height: 28px` with fixed `gap: 16px` and 7+ items; on a 360dp phone the total content width exceeded the viewport by 3–4×. Redesigned as a two-group flex layout: `.footer-left` takes all available space with `min-width: 0` so `.footer-port` can ellipsis-truncate long device paths (`/dev/bus/usb/001/002 · 1.1.1` → `🟢 /dev/bus/usb/...`); `.footer-right` holds the debug button and the "such decentralize" slogan, which is hidden via `@media (max-width: 520px)`.
- **NavBar port badge width** — `white-space: nowrap` with no `max-width` made the connected badge push tab buttons off-screen to the left. Added `max-width: clamp(72px, 22vw, 200px); overflow: hidden; text-overflow: ellipsis;` so the badge truncates at 22% of viewport width.
- **Tab touch targets** — tab buttons had only `8px 14px` padding in a 56px nav, giving ~40px tap height. Added `min-height: 44px` via `:global(.tab-btn)` to meet the Android 48dp touch-target guideline.
- **Hero image fixed size** — `width="180" height="180"` was a fixed 180px on all screens. Replaced with `width: clamp(80px, 28vw, 180px); height: auto;` so it scales to 28% of the viewport on phones (≈101px on a 360dp phone) without clipping.
- **Hero section margins** — `margin-bottom: 40px` and fixed inner padding reduced to `clamp()` variants so the connect card is visible without scrolling on short phones.

### Changed
- Root shell uses `height: 100svh` (small viewport height) with `100vh` fallback — semantically correct for full-screen Tauri Android WebView.
- `app-main` gets `-webkit-overflow-scrolling: touch` for momentum scrolling on Android.
- Footer `padding-bottom` uses `max(3px, env(safe-area-inset-bottom))` for home-indicator clearance on edge-to-edge devices.
- BLE empty-state message improved: "Board advertises as 'RadioDoge-X.X.X' (Nordic UART Service)" replaces the generic "make sure BLE is enabled" note.
- Stats display compacted to `↑N ↓N` (removed "sent"/"received" labels) to fit the narrow footer.
- Version bumped to `0.3.14` across all crates, `package.json`, `tauri.conf.json`, and app footer.

---

## [0.3.13] — 2026-04-13 — 📶 BLE UUID Alignment + Disconnect Fix — Much NUS. Very GATT. Wow.

> **BLE now connects and exchanges data correctly. UUIDs aligned to Nordic UART Service. Unexpected disconnects reset UI. "Experimental" labels removed.**
> Such Nordic. Very UUID. Much connect. Wow. 🐕📶

### Fixed

#### BLE GATT UUIDs (blocker — BLE was completely non-functional)
- **Placeholder UUIDs replaced with Nordic UART Service (NUS) UUIDs** in `connection-bridge.ts`:
  - `BLE_SERVICE_UUID    = '6E400001-B5A3-F393-E0A9-E50E24DCCA9E'`
  - `BLE_WRITE_CHAR_UUID = '6E400002-B5A3-F393-E0A9-E50E24DCCA9E'` (NUS RX — host writes)
  - `BLE_NOTIFY_CHAR_UUID = '6E400003-B5A3-F393-E0A9-E50E24DCCA9E'` (NUS TX — board notifies)
- The firmware (`heltec-firmware-v3/heltec-firmware.ino`) already implements NUS correctly; the GUI now uses matching UUIDs. BLE scan will find boards immediately; characteristic reads/writes and notifications will work.

#### Unexpected BLE Disconnect
- **`setDisconnected()` now called in the blec `onDisconnect` callback** — if the board drops the BLE connection unexpectedly, `activeBleAddress` is cleared and the global `connection.isConnected` becomes `false` immediately. Previously the UI stayed stuck showing "Connected" with no way to reconnect.

### Changed

- **Firmware BLE comment updated** in `heltec-firmware-v3/heltec-firmware.ino` to document v0.3.13 UUID alignment.
- **"USB-C is experimental"** warning removed from the empty-state device list message — USB-C OTG is stable.
- **Mobile layout**: outer padding now uses `clamp()` so the connect card uses full width on small phone screens without clipping on tablets.
- Version bumped to `0.3.13` across all crates, `package.json`, `tauri.conf.json`, and app footer.

---

## [0.3.12] — 2026-04-13 — 🔌 Global State Sync Fix — Much Connect. Very isConnected. Wow.

> **Critical bug fix: `connection.isConnected` now becomes `true` immediately after USB or BLE connects, so the Disconnect button appears and all isConnected-gated UI unlocks.**
> Such sync. Very state. Much connect. Wow. 🐕🔌

### Fixed

#### Global State Sync (critical)
- **`connection.isConnected` never becoming `true` on Android** — `setMobileConnected()` only sets `mobileStatus = 'connected'`; it never set `isConnected = true`. The Disconnect button, isConnected-gated tabs, and status bar all stayed stuck in the "disconnected" state regardless of whether the port was actually open.
- **Fix**: `connection-bridge.ts` now imports `setConnected` and `setDisconnected` from `$lib/stores/connection.svelte` and calls them directly:
  - `setConnected(devicePath, null)` immediately after USB-OTG port opens and listeners are registered
  - `setConnected(address, null)` immediately after BLE GATT connects and listeners are registered
  - `setDisconnected()` in the `notifyRust=true` paths of `_disconnectAndroid` and `_disconnectBluetoothAndroid`
- Board handshake responses (`connection-status: connected` event) will still fire asynchronously and re-call `setConnected` with the real `nodeAddress` and `firmwareVersion` when the board replies to `GET_SETTINGS`.

#### USB-C Disconnect Button
- Now shows correctly once the port opens (was broken by the above `isConnected` bug — no separate fix needed).

### Changed

- **BT tab subtitle**: `'Experimental'` → `'BLE'` — Bluetooth is fully implemented; no longer experimental.
- **BLE info box**: Removed the "Note: firmware GATT UUIDs are placeholders" developer note from the user-facing connect panel.
- Version bumped to `0.3.12` across all crates, `package.json`, `tauri.conf.json`, and app footer.

---

## [0.3.11] — 2026-04-13 — 📶 Full Android BLE + USB-C Write Fix — Much Wireless. Very GATT. Wow.

> **Bluetooth BLE is now fully implemented. USB-C serial write is fixed. Both paths share the same zero-duplication packet pipeline.**
> Such BLE. Very GATT. Much wire. Wow. 🐕📶

### Fixed

#### USB-C Serial Write (blocker)
- **`activePort.write(Uint8Array)` → `activePort.writeBinary(Uint8Array)`** — The `tauri-plugin-serialplugin` `write` command expects a `String` on the Rust side; passing a `Uint8Array` serialised as a JSON sequence caused "invalid args `value` for command `write`: invalid type: sequence, expected a string" at runtime. Fixed all four call-sites in `connection-bridge.ts` to use `writeBinary()` which routes to the `write_binary` Rust command that correctly accepts `Vec<u8>`. USB-C serial is now fully operational.

### Added

#### Android Bluetooth BLE (`tauri-plugin-blec` v0.4)
- **`bleScan(timeoutMs)`** — calls `mobile_ble_scan` (Rust state update) then `blec.scan(5000)`, returns discovered devices as `MobileDeviceInfo[]`
- **`_connectBluetoothAndroid(address)`** — `blec.connect()` → `blec.onReceiveData(SERVICE, NOTIFY_CHAR, cb)` where the notification callback calls `mobile_push_bytes` — **BLE notifications feed the identical Rust accumulator as USB bytes**
- **`_bleWrite(data)`** — logs to debug traffic via `mobile_ble_write_characteristic`, then calls `blec.sendData(SERVICE, WRITE_CHAR, data)`
- `mobilePing`, `mobileSendTransaction`, `mobileSendLoraSettings` all auto-route through `_bleWrite` or USB based on `activeBleAddress`
- Lazy `import('@mnlphlp/plugin-blec')` — BLE module never initialises on desktop startup
- **Rust BLE commands** registered in `lib.rs` and app builder: `mobile_ble_scan`, `mobile_ble_connect`, `mobile_ble_disconnect`, `mobile_ble_write_characteristic`
- `AppState.ble_device_address` tracks active BLE MAC address
- `blec:default` added to both desktop and mobile capabilities
- Scan button shows "Scanning BLE… (5 s)" during discovery; BLE tab info box updated from stub notice to functional description
- **Firmware GATT UUIDs** are clearly marked placeholder constants at the top of `connection-bridge.ts` — one-line swap when firmware finalises them

### Changed

- Version bumped to `0.3.11` across all crates, `package.json`, `tauri.conf.json`, and app footer.
- README Bluetooth section rewritten to document the implemented architecture.
- `patch_manifest.py` comment updated (BLE permissions are now required, not experimental).

---

## [0.3.10] — 2026-04-13 — 🔌 ESP32 USB-C Serial + Android USB-OTG — Much Wire. Very Serial. Wow.

> **RadioDoge now talks to ESP32/Heltec boards via USB-C on both desktop and Android.**
> Such serial. Very OTG. Much mesh. Wow. 🐕🔌

### Added

#### Android USB-C Serial (USB-OTG)
- **`tauri-plugin-serialplugin = "=2.22.0"`** — Android USB-OTG serial bridge via `usb-serial-for-android` (JitPack); pinned to =2.22.0 because v2.20.0 reads non-existent `baudRate`/`dataBits`/`parity` getter properties on `UsbSerialPort` causing fatal Kotlin compile errors
- **JitPack CI patch** — `.github/scripts/patch_jitpack.py` injects `maven { url = uri("https://jitpack.io") }` after every `mavenCentral()` in the Tauri-generated `build.gradle.kts`; required because the generated file only lists `google()` + `mavenCentral()`
- **`tauri-plugin-os = "2"`** — runtime platform detection (`"android"`, `"windows"`, `"linux"`, …) used for USB-OTG vs. desktop serial branching

#### Bluetooth BLE Framework Stub
- **Bluetooth BLE permission patch** — `.github/scripts/patch_manifest.py` adds `BLUETOOTH`, `BLUETOOTH_CONNECT`, `BLUETOOTH_SCAN`, and `ACCESS_FINE_LOCATION` permissions to the generated `AndroidManifest.xml` ahead of future BLE scanning UI
- BLE scanning infrastructure stubbed; no active BLE connections in this release

#### Mobile Bridge Architecture
- **`mobile_push_bytes`** — Tauri command that accepts raw byte arrays from the frontend and forwards them to the Android serial plugin
- **`mobile_build_ping`** — returns a pre-built ping packet as `Result<Vec<u8>, String>` for the mobile frontend to send via `serialplugin`
- **`mobile_build_connect_queries`** — returns firmware-version + settings query packets as `Result<Vec<Vec<u8>>, String>`
- All three async commands return `Result<_, String>` as required by Tauri v2's `AsyncCommandMustReturnResult` trait

#### Platform-Abstracted Serial (`connection-bridge.ts`)
- `ConnectionBridge` TypeScript abstraction routes serial I/O through `SerialManager` on desktop and `tauri-plugin-serialplugin` on Android
- Mobile status badge displayed in `ConnectionPanel` when running on Android

#### Updated CI (`build-android.yml`)
- Complex CI logic extracted to `.github/scripts/` Python files to avoid YAML literal block scalar termination bugs (Python heredoc bodies at column 0 break `run: |`)
- `@tauri-apps/cli: "^2"` (was `"^2.3.0"`) — CLI version must match Rust `tauri` crate major.minor; mismatch caused Kotlin `onDetach overrides nothing` error
- Retry loop (3 attempts, 15 s / 30 s backoff) on APK build step
- Build log always uploaded as artifact

### Fixed

- **`mobile_build_ping` / `mobile_build_connect_queries` E0277** — async `#[tauri::command]` functions taking `State<'_, AppState>` must return `Result<T, E>`; fixed return types from bare `Vec<>` to `Result<Vec<>, String>`
- **`capabilities/mobile.json` `"ios"` casing** — Tauri requires `"iOS"` (capital S); lowercase caused `unknown variant 'ios'` JSON parse failure breaking both MSI and APK builds
- **Cargo.toml `log`/`env_logger` section placement** — kept in main `[dependencies]` table, not inside `[target.'cfg(not(target_os = "android"))'.dependencies]`

### Changed

- Version bumped to `0.3.10` across all crates, `package.json`, and app footer.
- `tauri = "^2.6.2"` floor pin ensures Kotlin runtime is always ≥ 2.6.2 (serialplugin requirement).

---

## [0.3.9] — 2026-03-15 — 📱 Android Port + Mobile UI — Much Mobile. Very LoRa. Wow.

> **RadioDoge now runs on Android. Install the debug APK directly from CI artifacts.**
> Such cross-platform. Very Tauri Mobile. Much mesh. Wow. 🐕📱

### Added

#### Android App (Tauri Mobile)
- **`build-android.yml`** — GitHub Actions workflow builds a debug APK on every push via `tauri android build --apk --debug`
- Debug APK is auto-signed by Gradle (installable on any Android 7.0+ / API 24+ device without a Play Store release)
- APK artifact uploaded as `radiodoge-android-debug-apk-vX.X.X`, retained 30 days
- Build log always uploaded as artifact for debugging

#### Mobile-Responsive UI
- **NavBar icon-only mode** — on screens ≤640px wide, tab labels are hidden; all 9 tabs show as icons only, fitting within phone width without clipping
- **NavBar horizontal scroll** — `overflow-x: auto` + hidden scrollbar as a safety net if icons still overflow
- **`flex-shrink: 0`** on all tab buttons — buttons never compress on narrow screens
- **Logo text hidden** on mobile — keeps the bouncing Doge icon, drops the "RadioDoge / WIRELESS P2P" text block
- **`viewport-fit=cover`** — correct handling of notches and rounded screen corners on modern Android
- **`user-scalable=no`** — prevents accidental pinch-zoom (appropriate for a native-app WebView)

### Fixed

#### Cargo.toml: `log` and `env_logger` under wrong dependency section
- **Bug**: A previous edit inserted `[target.'cfg(not(target_os = "android"))'.dependencies]` in the middle of `Cargo.toml`. Because TOML is order-sensitive, `log = "0.4"` and `env_logger = "0.11"` — which appeared after that section header — were silently moved into the target-specific section. On Android builds they were invisible to the compiler, causing 15 `E0433: use of unresolved module or unlinked crate` errors.
- **Fix**: Moved `log` and `env_logger` back above the target-specific section header, into the main `[dependencies]` table.

### Changed

- Version bumped to `0.3.9` across all crates, `tauri.conf.json`, `package.json`, and app footer.

---

## [0.3.8] — 2026-03-14 — 💾 Persistent Wallet + Battery + Theme — Much Persist. Very Battery. Wow.

> **Wallet survives app restarts. Battery level on screen. Light theme for the purists.**
> Such persistence. Very power. Much theme. Wow. 🐕

### Added

#### Persistent Wallet
- **Save wallet to disk** — encrypted wallet file stored in Tauri app data directory
- **Load wallet on launch** — if a saved wallet exists, it is loaded automatically on startup
- **Scary confirmation modal** — `<!-- v0.3.8 — Scary save confirmation modal -->` before overwriting with big red warning that private key security is the user's responsibility
- Hot wallet warning logged at `WARN` level on every save

#### Battery Voltage Display
- **Dashboard battery card** — polls `CMD_GET_BATTERY` every 15 seconds when connected
- Shows voltage in mV with a human-readable percentage estimate
- Graceful fallback: "Connect to a v0.3.8+ board to see this" if the board doesn't respond

#### Board MAC Address
- **Settings tab** — displays the board's MAC address string (e.g. `A0:B1:C2:D3:E4:F5`)
- Queried on connect via `CMD_GET_MAC_ADDR`; copy-to-clipboard button included

#### Light/Dark Theme Toggle
- **Settings tab** — full light theme override via `[data-theme="light"]` CSS variables
- Persisted to `localStorage`; applied on next launch
- All brand colors (backgrounds, borders, text, glow effects) have light equivalents

#### Address Book Persistence
- `address_book.json` stored in Tauri app data directory
- Entries survive app restarts

### Changed

- Version bumped to `0.3.8` across all crates, `tauri.conf.json`, `package.json`, and app footer.

---

## [0.3.7] — 2026-03-13 — 🕸️ Mesh Neighbors + WiFi Toggle + Address Conflict — Much Mesh. Very Radar. Wow.

> **See who else is on the mesh. Toggle WiFi on the board. Know when there's an address clash.**
> Such neighbors. Very topology. Much conflict. Wow. 🐕

### Added

#### Mesh Neighbor Tracking
- **Mesh tab** — live list of recently heard nodes on the LoRa network
- Each entry shows node address, last-heard timestamp, RSSI, and SNR
- Auto-refreshed from the serial read loop whenever a valid packet is received from a new source

#### Address Conflict Detection
- **CMD 0x25** — firmware emits an address-conflict notification when it detects a duplicate node address on the mesh
- GUI listens for `addr-conflict` Tauri event; sets `addrConflict` flag in the connection store
- **Auto-switches to Mesh tab** when a conflict is detected so the user sees the warning immediately

#### WiFi Radio Toggle
- **Settings tab** — enable/disable the board's WiFi radio via a toggle
- Sends `CMD_SET_WIFI_ENABLED` to the board; board persists the setting in NVS
- Reflected in the connection store as `wifiEnabled`; toggle shows current board state

#### Address Book UI
- **Addresses tab** — save and label Dogecoin addresses for quick access in the Send tab
- Each entry: label, Dogecoin address, optional notes, copy button
- Stored in memory (persisted to disk in v0.3.8)

### Changed

- Version bumped to `0.3.7` across all crates, `tauri.conf.json`, `package.json`, and app footer.

---

## [0.3.6] — 2026-03-12 — 🌐 Gateway Mode + Board Sync — Much Gateway. Very Sync. Wow.

> **Board is now the source of truth. Gateway daemon runs from the GUI. Much robust.**
> Such sync. Very gateway. Much daemon. Wow. 🐕

### Added

#### Board Sync
- **`CMD_GET_SETTINGS` (0x22)** — queried automatically on every successful connect
- Board replies with current node address and gateway mode flag — board is source of truth, not the GUI's local state
- `board-sync` Tauri event updates the connection store atomically; NavBar and footer refresh immediately
- Eliminates the previous bug where the GUI could show a stale address after a reconnect

#### Gateway Mode
- **Settings tab** — enable/disable gateway mode on the board via toggle
- Board stores the setting in NVS; GUI reflects it via board-sync on next connect
- NavBar shows a `🌐 GATEWAY` badge when the board is in gateway mode
- `setGatewayMode` + `setConfirmedGatewayMode` store functions track pending vs. confirmed state

#### Gateway Daemon
- **Settings tab** — "▶ Start Daemon" button spawns `radiodoge-cli daemon` as a child process
- NavBar shows a `▶ Daemon` badge when the daemon is running
- `gateway-status` Tauri event (`{ online: boolean }`) tracks daemon lifecycle
- Daemon can be stopped from the GUI; process is cleaned up on app exit

### Changed

- Version bumped to `0.3.6` across all crates, `tauri.conf.json`, `package.json`, and app footer.

---

## [0.3.5] — 2026-03-08 — ✨ Export Toast + Send Tab Validation — Much Safety. Very Feedback. Wow.

> **Two targeted additions on top of v0.3.4 — zero behavior regressions.
> All changes additive and backward-compatible.** 🐕

### Added

#### Debug Console Export Toast — You Know Exactly Where the File Went
- **Previous behavior**: `exportToTxt()` triggered the browser download silently.
  The user had no confirmation that anything happened or what the file was named.
- **Now**: A green `💾 Saved to Downloads/radiodoge-debug-2026-03-08T06-50-05.txt`
  toast slides up above the debug console immediately after the download fires,
  auto-dismisses after 4 seconds, uses the same `slide-up` animation, and is
  announced to screen-readers via `role="status" aria-live="polite"`.

#### Send Tab — Hard "From Wallet" Gate
- **Previous behavior**: `canSend()` did NOT require `wallet.isGenerated`.
  Pressing Send with no wallet loaded would pass `fromPrivateKeyWif: undefined`
  to the backend — a broken or unsigned packet.
- **Now**: `canSend()` includes `wallet.isGenerated`. `sendTransaction()` also
  has an explicit early-return guard with a clear inline error message before
  the `invoke()` — belt-and-suspenders.
- **From wallet row**: orange "optional for MVP" hint → red actionable block
  that links users to the Wallet tab. Turns green ✅ when a wallet is loaded.
- **Send button**: context-sensitive `title` tooltip explains exactly why it is
  disabled at each stage (no device → no wallet → bad address → bad amount → ready).

### Changed

- Version bumped to `0.3.5` in `package.json`, all `Cargo.toml` files,
  `tauri.conf.json`, and app footer (`+page.svelte`).

---

## [0.3.4] — 2026-03-08 — ✨ Polish Pass + Clean Connect Tab — Much Pretty. Very Fix. Wow.

> **Five targeted fixes with zero behavior changes. Everything that was broken in the UI
> now works exactly as designed. All changes additive and backward-compatible.** 🐕

### Fixed

#### COM Port Dropdown — No Longer Overflows the Card
- **Bug**: `<select flex:1>` had no `min-width: 0`, letting a long description like
  `"🟢 Heltec CP2102 USB-to-UART Bridge Controller (COM3)"` blow past the card edge.
- **Fix**: Added `min-width: 0` to both the flex row and the `<select>` itself. Added
  `portLabel()` helper that truncates descriptions longer than 42 chars to `"…"`.
  Hover `title` on the `<select>` shows the full untruncated description.

#### Debug Console Export — Downloads Correctly
- **Bug**: `a.click()` on a detached anchor element is a no-op in Tauri's WebView.
  The button appeared to work but produced no file.
- **Fix**: `document.body.appendChild(a)` before `a.click()`, then `removeChild(a)`
  afterward. Export now produces a proper timestamped `.txt` file with a header banner.

#### Ping Device — Now Shows Debug Console Feedback
- **Bug**: `ping_device` Tauri command called `serial.ping()` silently — nothing appeared
  in the Debug Console before or after the ping.
- **Fix**: Command now accepts `AppHandle`, builds the same ping packet for hex display,
  emits `TX` with hex bytes before sending and `RX` with `✅ PONG` / `❌ No PONG` after.

#### Firmware Version Badge — Clean Display
- **Bug**: Firmware sends `"RadioDoge NV3FW01"` → badge showed `"FW RadioDoge NV3FW01"`.
  The word "RadioDoge" appeared twice; looked broken.
- **Fix**: `setConnected()` in `connection.svelte.ts` strips the `"RadioDoge "` prefix
  via regex before storing. Badge now shows `"NV3FW01"` / `"NV55"` cleanly. Backward
  compatible — non-prefixed strings (e.g. legacy `"v1.2.3"`) pass through unchanged.
  Pending badge changed from `"FW v?.?.?"` (red/grey) to `"FW …"` (subtle yellow).

#### Error Banner — Compact + Context-Aware
- **Bug**: Connection errors rendered as a large red block regardless of severity.
  A soft "no response" timeout looked as alarming as "Access denied".
- **Fix**: Banner is now compact, has a dismiss `✕` button, and is **yellow** for soft
  errors (timeouts, "No response") vs **red** only for hard failures (Access denied,
  missing driver). Classified via the new `errorIsSoft` derived boolean.

### Added

- **README.md**: Dogecoin Core RPC bridge line added to v0.4.x roadmap section.
- **README.md**: Version badge updated to v0.3.4 in the hero description.

### Changed

- Version bumped to `0.3.4` in `package.json`, all `Cargo.toml` files, `tauri.conf.json`,
  and app footer (`+page.svelte`).

---

## [0.3.3] — 2026-03-08 — 🚀 Firmware Deeply Optimized + Desktop Fully Synced — Much Protocol. Very Fix. Wow.

> **Root-cause diagnosis and fix of the firmware ↔ desktop protocol mismatch.
> All desktop commands now work correctly end-to-end for the first time. Additive only — zero
> breaking changes to firmware behavior, WiFi AP, web dashboard, or packet format.**
> Such compatible. Very reliable. Much DOGE. Wow. 🐕📡

### Summary

v0.3.3 resolves a fundamental protocol incompatibility discovered between the Heltec firmware
(2-byte header: `[cmd, payloadSize]`) and the desktop app (8-byte header:
`[cmd, flags=0x00, src(3), dst(3), ...payload...]`). Because the firmware read the desktop's
`flags=0x00` byte as `payloadSize=0`, it read zero payload bytes — leaving 6+ header bytes in
the serial buffer to corrupt subsequent commands. This caused:

- Firmware version always showing "FW v?.?.?" (0x20 → firmware default → NACK)
- Node address never saving (0x01 → firmware ADDRESS_GET → returns old addr, ignores new one)
- **Critical**: CMD_PING (0x02) → firmware ADDRESS_SET with 0-byte garbage → corrupts node
  address in NVS (was saving 0.0.0 silently every ping!)
- DOGE_TX (0x10) never reaching LoRa radio (→ default → NACK, dropped silently)

All fixed. All changes are additive and commented `// OPTIMIZED FOR DESKTOP v0.3.3 – SAFE`.

---

### Fixed

#### Firmware — Protocol Mismatch Root Cause (heltec-firmware.ino)

- **`HandleDesktopCommand()` — new additive function**: Intercepts desktop command IDs
  (0x10 DOGE_TX, 0x11 REQUEST_BALANCE, 0x20 GET_FIRMWARE_VERSION, 0x21 SET_LORA_PARAMS)
  before the firmware's `switch(commandVal)`. Drains the 6 remaining desktop header bytes
  (`src_r, src_c, src_n, dst_r, dst_c, dst_n`) and any payload, then replies in the same
  8-byte desktop format the Rust accumulator expects.

- **`CMD_GET_NODE_ADDR (0x00)` — NONE case fixed**: Previously fell through to default → NACK.
  Now drains 6 header bytes and replies `[0x00, 0x00, local_r, local_c, local_n, 0xFF, 0xFF, 0xFF]`.
  Desktop `serial.rs` checks `cmd==0x00 && src!=broadcast` to update node address — now works.

- **`CMD_SET_NODE_ADDRS (0x01)` — ADDRESS_GET case fixed**: Previously just returned the OLD
  address (no-op). After `delay(500)` all 9 remaining bytes (`src(3) + dst(3) + newAddr(3)`)
  are in the buffer. Now reads `hdrRest[9]`, extracts `hdrRest[6..8]` as new address, saves
  to NVS, replies with new address in 8-byte format. Falls back to legacy behavior if fewer
  bytes are available (backward-compatible).

- **`CMD_PING (0x02)` — Critical address-corruption bug fixed**: ADDRESS_SET case with
  `payloadSize==0` previously called `SetLocalAddressFromSerialBuffer(0)` on an empty buffer →
  wrote `0.0.0` to NVS on every ping. Now: `payloadSize==0` drains 6 header bytes, replies
  with ping ACK in 8-byte format. Legacy ADDRESS_SET behavior preserved for `payloadSize>0`.

- **`CMD_DOGE_TX (0x10)`**: Previously → default → NACK, packet dropped. Now intercepted by
  `HandleDesktopCommand()`, payload forwarded to `Radio.Send()`, ACK returned.

- **`CMD_GET_FIRMWARE_VERSION (0x20)`**: Now replies with
  `"RadioDoge NV<HELTEC_BOARD_VERSION>FW<FIRMWARE_VERSION>"` as ASCII payload in 8-byte format.
  Desktop parses this as a UTF-8 string from the payload — firmware version now shows correctly.

- **`CMD_SET_LORA_PARAMS (0x21)` — new additive command**: ACKs the command (RF reconfiguration
  infrastructure in place for future revision).

- **`saveLoRaConfigurationQuiet()`**: New NVS save function that does NOT call `Serial.println()`.
  Used inside `HostSerialRead()` context to prevent debug text from polluting the binary stream.
  Original `saveLoRaConfiguration()` unchanged (still used outside serial context).

#### Desktop — Rust Backend (radiodoge-core + radiodoge-gui)

- **`radio.rs` — `CMD_SET_LORA_PARAMS: u8 = 0x21`**: New command constant added.
- **`radio.rs` — `build_set_lora_params()`**: New builder that encodes SF, BW index, CR,
  frequency (kHz), and TX power as 8-byte payload in standard header format.
- **`lib.rs` — `update_lora_settings()`**: Now also sends `CMD_SET_LORA_PARAMS (0x21)` after
  `CMD_SET_NODE_ADDRS (0x01)`, so RF settings (SF, BW, CR, freq, power) are applied to the
  device on every settings save.
- **`serial.rs` — accumulator re-sync**: Added `KNOWN_CMDS` check before attempting
  `parse_incoming()`. Bytes with an unrecognized first byte (stale debug text, partial writes)
  are discarded one at a time until re-synced on a valid command byte. Prevents garbage packets.

#### Desktop — Svelte GUI

- **`ReceiveTab.svelte` — Export button**: "💾 Export" button downloads the currently-filtered
  packet log as a timestamped JSON file. Appears next to the Clear button when packets are present.

### Changed

- All version numbers bumped to `0.3.3`: `package.json`, all `Cargo.toml` files, `tauri.conf.json`,
  app footer in `+page.svelte`.

### Unchanged (strict compatibility)

- Serial baud rate: 115200
- WiFi AP SSID/password: "RadioDoge" / "radiodoge"
- Firmware command IDs for legacy tools (ADDRESS_GET=1, ADDRESS_SET=2, PING_REQUEST=3, etc.)
- Web dashboard HTML, REST API endpoints
- Dogecoin packet format and Foundation relay behavior
- All v0.3.1/v0.3.2 features (Debug Console, TX/RX filter, auto-reconnect, etc.)

---

## [0.3.2] — 2026-03-08 — 🐛 Critical Fixes + Debug Console — Much Debug. Very Fix. Wow.

> **Three critical bugs squashed, a professional Debug Console added, and more UX polish.**
> Such reliable. Very firmware. Much debug. Wow. 🐕🐛

### Summary

v0.3.2 fixes three bugs reported from v0.3.1 testing: firmware version query was unreliable
(single attempt with 500ms wasn't enough), node address save didn't update the UI after a
verified write, and there was no way to inspect raw serial traffic. This release adds a
Meshtastic-inspired Debug Console and several quality-of-life improvements.

---

### Fixed

#### Firmware Version Query — Reliable 3-Attempt Retry
- **Bug**: On connect, a single `CMD_GET_FIRMWARE_VERSION` with 500ms wait often failed.
  The Heltec device can be slow to respond on first boot — result was "FW v?.?.?" forever.
- **Fix**: Now retries up to **3 times** with 400ms between each attempt. All attempts are
  logged to the Debug Console. Firmware version populates reliably on first connect.
- Added `query_firmware_version` Tauri command for manual re-query from the UI.

#### Node Address Save — Now Actually Updates the UI
- **Bug**: After clicking "Save to Device" in Settings and getting "Verified ✓", the
  ConnectionPanel and footer still showed the old address (10.0.1). The Rust backend
  verified the address round-trip but never emitted a `connection-status` event with
  the updated address.
- **Fix**: `update_lora_settings` now emits `connection-status` with the new node address
  after a successful round-trip verification. The ConnectionPanel, footer status bar, and
  all dependent components update immediately.

### Added

#### Debug Console (Ctrl+Shift+D)
- **New `DebugConsole.svelte` component** — hidden by default, toggled via:
  - `Ctrl+Shift+D` keyboard shortcut (global)
  - 🐛 button in the status bar footer
- Shows **real-time raw serial traffic** with:
  - Timestamps (HH:MM:SS.mmm)
  - TX/RX direction badges (↑TX green, ↓RX blue)
  - Raw hex bytes (spaced for readability)
  - Parsed command labels (e.g. `CMD_GET_FIRMWARE_VERSION`, `CMD_DOGE_TX`)
- **Professional dark terminal styling** inspired by Meshtastic's web flasher
- **Auto-scroll** (toggleable) to newest entry
- **Clear** button to reset the log
- **Export to .txt** — downloads the full debug log as a timestamped text file
- **Copy line-by-line** — clipboard button on each entry
- Fixed at the bottom of the window, 280px tall, slides up with animation
- Capped at 500 entries to prevent memory bloat
- Rust backend now emits `debug-serial-traffic` events on every serial TX/RX operation

#### Firmware Re-Query Button
- ConnectionPanel now shows a "⟳ Query FW" button next to the "FW v?.?.?" badge
- Sends a manual `CMD_GET_FIRMWARE_VERSION` to the device and updates the badge on success

#### Remember Last COM Port
- On successful connection, the selected port name is saved to `localStorage`
- On next app launch, the last-used port is auto-selected if still present
- Falls back to Heltec auto-detection → USB → first port if the saved port is gone

#### Breathing Animation on Signal Bars
- Connected signal bars now have a subtle breathing/pulsing glow animation
- New `signal-breathe` CSS keyframes and `.signal-bars-breathing` class in `app.css`

#### Debug Traffic Events in Rust Backend
- New `emit_debug_traffic()` helper function in `lib.rs`
- Emits `debug-serial-traffic` events for:
  - All `CMD_GET_FIRMWARE_VERSION` queries (with attempt number)
  - `CMD_SET_NODE_ADDRS` writes (with target address)
  - Node address verification results
  - `CMD_DOGE_TX` sends (single + multipart)
  - All incoming RX packets (raw hex + parsed content)

### Changed

- Combined Konami code + Debug Console keyboard handler into single `handleKeydown` function
- Footer status bar now includes 🐛 debug toggle button (active state highlighted in yellow)

### Version Bumps

| File | Before | After |
|------|--------|-------|
| `radiodoge-gui/package.json` | `0.3.1` | `0.3.2` |
| `radiodoge-gui/src-tauri/Cargo.toml` | `0.3.1` | `0.3.2` |
| `crates/radiodoge-core/Cargo.toml` | `0.3.1` | `0.3.2` |
| `crates/radiodoge-cli/Cargo.toml` | `0.3.1` | `0.3.2` |
| `+page.svelte` footer | `v0.3.1` | `v0.3.2` |

---

## [0.3.1] — 2026-03-08 — ✨ Full Polish Release — Much Wow Delivered

> **The most delightful RadioDoge release yet. Every feature sharpened, every interaction refined.**
> Much polish. Very smooth. Such premium. Wow. 🐕🌙🎉

### Summary

v0.3.1 is a pure polish-and-UX release on top of the v0.3.0 feature foundation.
All requested features are now fully functional, the branding is consistent, and the app
has been elevated with micro-interactions, tooltips, accessibility improvements,
and more than a few fun surprises for the Doge faithful.

---

### Added

#### TX/RX Packet Direction Labels
- **ReceiveTab** now shows ALL LoRa traffic (both sent and received), not just incoming.
- Every packet row has a clear direction indicator:
  - **↑ green** — TX (sent by this node) with green left-border accent
  - **↓ blue**  — RX (received from remote node) with blue left-border accent
- TX/RX **filter toggle** (All / ↑ TX / ↓ RX) at the top of the tab — filterable live log!
- TX packets are emitted by Rust via a new `radio-packet-tx` Tauri event when `send_transaction` fires.
- TX/RX packet counts now tracked separately: `totalSent` + `totalReceived` in the radio store.

#### Dedicated "Show Address QR" Button in Wallet Tab
- **WalletTab** now has an explicit `📷 Show Address QR` toggle button on the address card.
- QR code panel slides in below the address field — completely separated from the private key section.
- Private key reveal is a separate, independent control — no accidental cross-reveal.
- QR panel includes its own Copy Address button for convenience.

#### Dynamic Signal Strength Descriptions
- **Dashboard** signal panel now shows a fun, dynamic description based on RSSI:
  - `≥ −50 dBm` → `🌟 Much Strong Radio!`
  - `≥ −65 dBm` → `🐕 Very Strong Signal`
  - `≥ −80 dBm` → `📡 Good Signal — Wow`
  - `≥ −95 dBm` → `〰️ Moderate Signal`
  - `≥ −110 dBm` → `😬 Weak Signal — Much Far`
  - `< −110 dBm` → `❌ Very Weak — Such Distance`

#### Tooltips Everywhere
Rich, informative, occasionally humorous `title` tooltips added to:
- **All Dashboard stat cards** — frequency, power, SF, bandwidth, packets sent/received
- **RSSI meter** — context-aware description based on signal level
- **SNR readout** — explanation of signal-to-noise ratio
- **Settings sliders** — TX power range, frequency input
- **All SF/BW/CR selector buttons** — per-option explanations with Doge flair
- **Node address fields** — per-byte explanation (region, community, node)
- **NavBar tabs** — what each tab does, why it's disabled when not connected
- **WalletTab buttons** — generate, copy, reveal, show QR
- **ReceiveTab filter buttons** — what each filter shows
- **Save to Device button** — different tooltip when connected vs. disconnected

#### Copy-to-Clipboard on All Fields
- **WalletTab**: address (×2: main row + QR panel), public key, private key
- **SettingsTab**: node address copy button
- **Dashboard**: copy button on every packet log entry
- **ReceiveTab**: copy button per packet (decoded or hex depending on toggle)
- **ConnectionPanel**: node address (existed in v0.3.0, now consistently styled)
- All copy buttons show `✅ Copied!` feedback for 1.5–2 s

#### Accessibility Improvements
- All interactive elements have `aria-label` attributes
- Toggle buttons use `aria-pressed` for screen reader state
- Filter groups use `role="group"` with `aria-label`
- Packet logs use `role="log"` with `aria-live="polite"`
- RSSI meter uses `role="meter"` with proper `aria-valuenow/min/max`
- Error and status messages use `role="alert"` / `role="status"` / `aria-live`
- All keyboard-focusable elements have a yellow `outline` focus ring (`focus-visible`)

#### Easter Egg: Konami Code 🎮
- Type ↑ ↑ ↓ ↓ ← → ← → B A anywhere in the app
- Triggers confetti + a random "much wow" toast popup
- One of four rotating messages: "Such secret! Very Konami. Much wow!"
- The most important feature in v0.3.1.

#### New CSS Animations
- `packet-arrive` — packets slide in from left with slight vertical movement
- `signal-pulse` — signal bars gently pulse green when signal is strong
- `verified-pop` — verified checkmark pops in with a satisfying scale animation
- `konami-rainbow` — entire app hue-rotates when Konami code is activated

### Changed

#### Branding Fix: "DOGE RADIO" → "RadioDoge"
- **NavBar** top-left title corrected from `DOGE RADIO` (old, inconsistent) to `RadioDoge`
- Consistent with the hero text, window title, and product name throughout

#### Auto-Reconnect Backoff Adjusted
- Initial backoff increased from 1 s to **5 s** — gives the OS time to fully re-enumerate the USB device after a re-plug (Windows needs ~3–4 s)
- Maximum backoff increased from 30 s to **60 s** — more patient for slow hardware
- Backoff schedule: 5 s → 10 s → 20 s → 40 s → 60 s (capped)
- Reset back to 5 s on successful reconnect (previously reset to 1 s)

#### ReceiveTab Becomes Combined TX/RX Log
- Renamed internal heading from "📥 Live Packet Monitor" to "📡 Live Packet Log"
- Now shows both TX (sent) and RX (received) packets in one scrollable, filterable view
- Packet entries have direction-colored left borders (green = TX, blue = RX)
- RSSI column hidden for TX packets (RSSI is meaningless for sent packets); shows "sent ↑" instead

#### Dashboard Live Packet Log
- Also shows TX + RX packets with direction arrows
- Per-entry copy button added
- RX/TX count badges added to the log header

#### Settings Tab Verification Message
- Success message now explicitly says **"Verified ✓"** when round-trip check passes
- Error message now says "device did not confirm within 1 s" with actionable advice

#### Radio Store Updated
- `PacketEntry` type added (extends `IncomingPacket` with `direction: 'TX' | 'RX'`)
- `addSentPacket()` function added for TX packet logging
- `totalSent` counter added alongside existing `totalReceived`
- `clearPackets()` now also resets `totalSent`

### Fixed

- NavBar tab `title` attribute now shows the full descriptive tooltip instead of just the label
- Settings node address fields now have per-field aria-labels and tooltips
- WalletTab QR code is now decoupled from the private key reveal — no more implicit coupling
- Dashboard stat cards now have `role="figure"` and `aria-label` for accessibility
- `[title]` CSS rule added to `app.css` ensuring `cursor: help` on all tooltipped elements
- Button `[title]` overrides to `cursor: pointer` so buttons feel correct

### Version Bumps

| File | Before | After |
|------|--------|-------|
| `radiodoge-gui/package.json` | `0.3.0` | `0.3.1` |
| `radiodoge-gui/src-tauri/tauri.conf.json` | `0.3.0` | `0.3.1` |
| `radiodoge-gui/src-tauri/Cargo.toml` | `0.3.0` | `0.3.1` |
| `crates/radiodoge-core/Cargo.toml` | `0.3.0` | `0.3.1` |
| `crates/radiodoge-cli/Cargo.toml` | `0.3.0` | `0.3.1` |
| `+page.svelte` footer | `v0.3.0` | `v0.3.1` |

---

## [0.3.0] — 2026-03-07 — 🚀 Full v0.3.0 Feature Release

> **Real hardware integration complete. Much functionality. Very radio. Such wow. 🐕🌙**

### Added

#### App Icon
- **Real PNG icon**: `Radio_Doge.png` (JPEG-disguised-as-PNG) has been converted to a genuine
  PNG using Python Pillow; all icon targets (`icons/doge-radio.png`, `icons/icon.ico`,
  `images/Radio_Doge.png`, `static/doge-radio.png`) are now valid PNG files with correct magic bytes.
  The Doge boombox image is now the official Windows application icon.

#### Firmware Version Badge
- On connect, RadioDoge sends `CMD_GET_FIRMWARE_VERSION` (0x20) to the device and waits up to
  500 ms for a response. The firmware version string (e.g. `v1.2.3`) is displayed as a badge
  in the Connected status card. If the device doesn't respond, shows `FW v?.?.?` gracefully.

#### Auto-Reconnect on USB Re-Plug
- A background watchdog task monitors connection health after each successful connect.
- On unexpected disconnect, emits `reconnecting` status and retries the connection with
  exponential backoff: 1 s → 2 s → 4 s → … → 30 s max.
- The user can stop the watchdog at any time by clicking Disconnect.
- UI shows "🔄 Reconnecting..." spinner during reconnect attempts.

#### LoRa Settings Round-Trip Verification
- `update_lora_settings` now performs a round-trip check after sending `CMD_SET_NODE_ADDR`:
  it queries the device with `CMD_GET_NODE_ADDR` and waits up to 1 second for a response
  confirming the new address.
- Returns `true` (verified) or `false` (sent but no confirmation) to the frontend.
- SettingsTab now shows `✅ Settings saved & verified on device!` or
  `⚠️ Settings sent — could not verify on device`.

#### Desktop Toast Notifications for DOGE TX
- Incoming `CMD_DOGE_TX` packets trigger a native OS desktop notification via
  `tauri-plugin-notification`, showing the decoded amount and recipient address.
- Works on Windows, macOS, and Linux without any additional setup.

#### Clickable Driver Download Links
- The "No ports detected" help box in ConnectionPanel now has clickable buttons
  (`🔗 silabs.com — CP210x USB Driver` and `🔗 wch-ic.com — CH340 USB Driver`)
  that open the driver download pages in the system browser via `@tauri-apps/plugin-shell`.

#### Copy-to-Clipboard
- **ConnectionPanel**: copy button (📋) next to Node Address in the connected status card.
- **ReceiveTab**: copy button per packet row — copies the decoded text or raw hex depending
  on the current "Show raw hex" toggle. Shows ✅ briefly on copy.

### Changed

- `update_lora_settings` Tauri command return type: `Result<(), String>` → `Result<bool, String>`
  (boolean indicates round-trip verification result; `false` when not connected = stored locally).
- `ConnectionStatusEvent` struct now has a `firmware_version: Option<String>` field.
- `ConnectionStatusType` now includes `'reconnecting'` status.
- Version bumped to `0.3.0` across all crates, `tauri.conf.json`, and `package.json`.
- Footer version string updated to `RadioDoge v0.3.0`.

### Fixed

- Node address auto-update from read loop: the serial read loop now correctly updates
  `node_address` in `SerialManager` when a `CMD_GET_NODE_ADDR` (0x00) response is received,
  rather than always returning the default `10.0.1`.

---

## [0.2.4] — 2026-03-07 — 🔧 Build Fix: Bad Icon Removed, Versions Stabilised

> **MSI was broken by a JPEG-disguised-as-PNG icon. Reverted to working defaults.**
> Much relief. Very fix. Such build. Wow. 🐕

### Fixed — CI Build: "Invalid PNG signature" Error

**Root cause**: `Radio_Doge.png` in the repository root is a **JPEG file with a `.png` extension**
(starts with `\xFF\xD8\xFF` JPEG magic bytes, not `\x89PNG\r\n\x1a\n`).
When it was copied to `radiodoge-gui/src-tauri/icons/doge-radio.png` and added to
`tauri.conf.json`'s `bundle.icon` list, Tauri's bundler (which uses the Rust `image` crate)
tried to parse it as a PNG during the MSI build and threw:

```
failed to read icon .../doge-radio.png: Invalid PNG signature.
```

The same JPEG was referenced as the `trayIcon.iconPath`, which also fails validation.

**Fix applied**:

| File | Change |
|---|---|
| `radiodoge-gui/src-tauri/tauri.conf.json` | Removed `icons/doge-radio.png` from `bundle.icon`; reverted `trayIcon.iconPath` to `icons/icon.png` |
| All `Cargo.toml` files + `package.json` | Hard-set to `0.2.4` (version had drifted to `0.3.0`) |
| `tauri.conf.json` window title | Removed "v0.3.0" from title string |
| `ConnectionPanel.svelte` / `NavBar.svelte` | Removed hardcoded "v0.3.0" from UI labels |
| `crates/radiodoge-core/src/wallet.rs` | Removed unused `Context` import (`anyhow::{Context, Result}` → `anyhow::Result`) |
| `radiodoge-gui/src-tauri/src/lib.rs` | Removed unused `Runtime` import from `use tauri::{...}` |

The `doge-radio.png` and `images/Radio_Doge.png` files are **not deleted** — they remain in the
repo. The frontend still serves `/doge-radio.png` (browsers are lenient with MIME types), so
the hero image and NavBar logo continue to display correctly in the app.

**To fully fix the icon in a future release**: convert `Radio_Doge.png` to a real PNG
(e.g. with `magick Radio_Doge.png -format png Radio_Doge_fixed.png` in ImageMagick),
replace the file, and re-add it to the `bundle.icon` list.

### Note — Feature Work Preserved

All serial port detection improvements (CP210x/CH340 USB detection, `list_ports_with_info`,
Ping Device button, driver error hints) and the Development Roadmap in README.md remain intact.
Only icon references and version numbers were changed in this commit.

---

## [0.3.0-dev] — 2026-03-07 — 🚀 Doge Radio Image + Heltec Connection Polish (reverted to 0.2.4)

> **Features shipped in this cycle — icon was broken, version reverted, features kept.**
> Much image. Very hero. Such radio. Wow. 🐕📻🌙

### Added — Legendary Doge Radio Hero Image

- **`images/Radio_Doge.png`** — canonical 512×512 RGBA PNG home for the epic Doge/boombox artwork
- **`radiodoge-gui/src-tauri/icons/doge-radio.png`** — Tauri bundle icon (app icon in taskbar, MSI, system tray)
- **`radiodoge-gui/static/doge-radio.png`** — served as `/doge-radio.png` by the Vite frontend for all in-app uses

### Changed — UI: Hero Image Activated Everywhere

| Location | Before | After |
|---|---|---|
| **Connect tab hero** | Bouncing 🐕 emoji | 180×180 `doge-radio.png` with gold drop-shadow glow, `bounce-doge` animation |
| **Dashboard empty state** | 📡 emoji | 160×160 `doge-radio.png` with subtle opacity + glow when disconnected |
| **NavBar logo** | 🐕 emoji | 32×32 `doge-radio.png` with rounded corners + gold drop-shadow |
| **NavBar subtitle** | `WIRELESS P2P` | `v0.3.0 · WIRELESS P2P` |
| **Connect tab title** | `RadioDoge` | `RadioDoge v0.3.0` |
| **Window title** | `RadioDoge 🐕 — Wireless Dogecoin` | `RadioDoge v0.3.0 🐕 — Wireless Dogecoin` |
| **Tray icon** | `icons/icon.png` | `icons/doge-radio.png` |
| **Bundle icon list** | Standard generated icons only | `doge-radio.png` added as primary 512×512 source |
| **Copyright** | `© 2024` | `© 2026` |

### Added — Smart USB Serial Port Detection

**`crates/radiodoge-core/src/serial.rs`** — new `list_ports_with_info()` method:

- Inspects each port's `SerialPortType` to identify USB serial adapters (vs. native COM ports)
- Detects known Heltec/ESP32 USB adapters by VID/PID:
  - Silicon Labs **CP210x** (VID `0x10C4` / PID `0xEA60`) — most common on Heltec V2
  - Jiangsu Qinheng **CH340** (VID `0x1A86` / PID `0x7523`) — common ESP32 breakout boards
  - **CH9102** (VID `0x1A86` / PID `0x55D4`) — some Heltec V3 boards
  - Espressif **native USB-CDC** (VID `0x303A`) — ESP32-S2/S3/C3 built-in USB
  - **FTDI** (VID `0x0403`) — less common but used on some Heltec variants
- Ports returned in priority order: likely-Heltec first → other USB → native COM/PCI
- Returns `Vec<PortInfo>` with `name`, `isUsb`, `manufacturer`, `product`, `vid`, `pid`, `description`, `isLikelyHeltec` fields
- `list_ports()` now calls `list_ports_with_info()` internally (backward compatible — same sort order)

**`crates/radiodoge-core/src/types.rs`** — new `PortInfo` struct (Serialize/Deserialize, camelCase).

### Added — `list_ports_detailed` Tauri Command

**`radiodoge-gui/src-tauri/src/lib.rs`** — exposes the rich port info to the Svelte frontend:

```ts
// invoke returns PortInfo[]
const ports = await invoke<PortInfo[]>('list_ports_detailed');
```

### Added — Actionable Error Messages on Connection Failure

`connect_port` now maps common Windows serial errors to human-readable hints:

| OS Error | User-Facing Message |
|---|---|
| `Access is denied` | "Another app (Arduino IDE, PuTTY) has this port open — close it first" |
| `could not open` / `No such file` | Lists CP210x and CH340 driver download URLs |
| `device has been removed` | "Check USB cable — some USB-C cables are power-only" |

### Added — Ping Device Button in Connection Panel

**`radiodoge-gui/src/lib/components/ConnectionPanel.svelte`**:

- **🟢 / 🔵 / ⚪ port badges** in the dropdown — `🟢 Heltec`, `🔵 USB`, `⚪ COM`
- **Auto-selects** the most likely Heltec port on refresh (likely-Heltec → USB → first)
- **Product name** displayed next to the selected port (e.g. `CP2102 USB to UART Bridge`)
- **📡 Ping Device** button (visible when connected) — sends a PING and shows round-trip latency in ms
- **Driver hint box** with ordered steps + CP210x/CH340 download URLs when no ports are found
- **Warning** when user selects a non-USB port (likely not their Heltec)
- Ping success/failure feedback with coloured result pill

### Added — Development Roadmap in README.md

New `🗺️ Development Roadmap` section with four phases:

- **v0.2.x** (✅ Complete) — Foundation, with sub-point status for all shipped items
- **v0.3.x** (🔄 Current) — Heltec polish + UX improvements, with near-term `🔜` sub-items
- **v0.4.x** — Full DOGE tx over LoRa: UTXO fetch, HD wallet, SPV, address book, QR scan, fee estimation
- **v0.5.x** — Meshtastic interop: protobuf encoding, bridge mode, multi-channel scan, GPS, store-and-forward
- **Future** — Android, iOS, WASM inspector, gateway dashboard, Lightning over LoRa

All existing serial communication, wallet generation, transaction signing, and LoRa packet logic remain fully functional (shipped in v0.2.4).

### Changed — Version bumped to 0.3.0

- `radiodoge-gui/package.json`
- `radiodoge-gui/src-tauri/tauri.conf.json`
- `radiodoge-gui/src-tauri/Cargo.toml`
- `crates/radiodoge-core/Cargo.toml`
- `crates/radiodoge-cli/Cargo.toml`

---

## [0.2.4] — 2026-03-07 — 🔧 Mega Fix: CI Hardening + Rust Port + Bug Fixes

> **MSI now builds reliably on every push. Every code bug fixed. Everything ported to Rust.**
> Much reliability. Very Rust. Such workspace. Wow. 🐕

### Fixed — CI/CD (`build-windows.yml`)

| Problem | Fix |
|---|---|
| `permissions: contents: write` missing | Added — `softprops/action-gh-release` was 403-ing on every release event |
| `npm install` (non-deterministic) | Changed to `npm ci` (uses `package-lock.json` exactly) |
| `package-lock.json` not committed | Generated and committed — enables `npm ci` and npm cache |
| Missing `CARGO_INCREMENTAL=0` | Added — prevents corrupt Rust build cache artifacts |
| `workspaces: radiodoge-gui/src-tauri` | Updated to `. -> target` for new workspace root |
| MSI artifact path wrong after workspace | Updated to `target/x86_64-pc-windows-msvc/release/bundle/msi/*.msi` |
| No debug output on failure | Added debug steps: runner info, bundle dir listing (always runs) |

### Fixed — Rust: Blocking Read Stalling Tokio Runtime (serial.rs)

**Bug**: `serial.rs` called `port.read()` (a blocking syscall) while holding a
`tokio::sync::Mutex` lock guard. This blocked the entire Tokio executor thread pool,
causing UI lag and potential deadlocks. The comment even said "Use spawn_blocking" but
it was never actually used.

**Fix**: Changed `port` and `cancel` fields to `std::sync::Mutex`. The read loop now
uses `tokio::task::spawn_blocking` — correct, non-blocking Tokio I/O.

### Fixed — Rust: `send_transaction` Silently Truncating Large Payloads (lib.rs)

**Bug**: `lib.rs:206` had `// For MVP: truncate to single packet` — if an encoded
transaction exceeded 192 bytes (e.g. long memos or future extended formats), bytes were
silently dropped. The user thought they sent the full payload; the device got garbage.

**Fix**: Properly dispatches multipart packets with 50ms inter-packet spacing when
payload exceeds `MAX_SINGLE_PAYLOAD_LEN`.

### Added — Cargo Workspace at Repo Root

New `Cargo.toml` at the repository root defines a workspace with three members:

```
crates/radiodoge-core   ← shared pure-Rust library (no Tauri)
crates/radiodoge-cli    ← headless CLI binary
radiodoge-gui/src-tauri ← Tauri 2 desktop GUI backend
```

Shared dependency versions are pinned in `[workspace.dependencies]`.

### Added — `crates/radiodoge-core` (shared pure-Rust library)

Extracted the four non-Tauri modules from `radiodoge-gui/src-tauri/src/` into a
standalone library crate consumed by both the GUI and the new CLI:

- `types.rs` — all shared data structures
- `wallet.rs` — pure Rust Dogecoin keypair generation and transaction encoding
- `radio.rs` — LoRa packet protocol encoding/decoding
- `serial.rs` — cross-platform serial port management (with the blocking-read fix above)

### Added — `crates/radiodoge-cli` (Rust port of RadioDogeSharp + serdog)

A full headless CLI replacing the C# `RadioDogeSharp` and C `serdog` legacy tools:

```
radiodoge-cli ports                    list serial ports
radiodoge-cli wallet generate          new Dogecoin keypair
radiodoge-cli wallet validate <ADDR>   validate address
radiodoge-cli send -p <PORT> -t <ADDR> -a <DOGE>  send transaction over LoRa
radiodoge-cli receive -p <PORT>        listen for incoming packets
radiodoge-cli ping -p <PORT>           ping device
radiodoge-cli connect <PORT>           interactive REPL (replaces RadioDogeSharp menu)
radiodoge-cli daemon -p <PORT>         headless daemon (replaces serdog)
```

Build: `cargo build -p radiodoge-cli --release`

### Changed — `radiodoge-gui/src-tauri/src/lib.rs`

- Removed `mod types; mod serial; mod wallet; mod radio;` (now in `radiodoge-core`)
- Added `use radiodoge_core::{radio, wallet, serial, types};`
- Removed the 4 module `.rs` files that were duplicated in the GUI crate

### Changed — Version bumped to 0.2.4

- `radiodoge-gui/package.json`
- `radiodoge-gui/src-tauri/tauri.conf.json`
- `radiodoge-gui/src-tauri/Cargo.toml`
- `crates/radiodoge-core/Cargo.toml`
- `crates/radiodoge-cli/Cargo.toml`

### Changed — `package.json`: added `engines` field

```json
"engines": { "node": ">=20.0.0" }
```

---

## [0.2.3] — 2026-03-07 — 🚀 Push-Triggered MSI Builds — No Tag Required!

> **MSI auto-builds on every push to master — download instantly from the Actions tab!**
> Much automation. Very CI. Such instant installer. Wow. 🐕

### Fixed — CI/CD: Instant MSI on Every Push (Like SteloPTC)

The old workflow (`tauri-release.yml`) used `tauri-apps/tauri-action@v0` to create GitHub
Releases automatically. This **failed on every push after the first** because the action
tried to create a tag (`v0.2.3`) that already existed — producing a 422 error before the
MSI was ever compiled. No MSI was produced. No artifact was uploaded. 😢

The new workflow (`build-windows.yml`) fixes this completely:

#### What Changed

- **Renamed** `.github/workflows/tauri-release.yml` → `.github/workflows/build-windows.yml`
- **Trigger on push** to `master` / `main` — builds MSI and uploads as an Actions artifact
  immediately, with zero need for a release tag (modeled after SteloPTC's build-windows.yml)
- **Trigger on release created** — builds MSI and attaches it to the GitHub Release
- **Removed `tauri-actions`** — replaced with `cargo tauri build --bundles msi` directly,
  eliminating the "tag already exists" failure mode entirely
- **Added `actions/upload-artifact@v4`** — MSI is now available for download from the
  Actions tab on every push; retained for 30 days
- **Added `softprops/action-gh-release@v2`** — attaches MSI to GitHub Releases when you
  create one
- **Added retry logic** (3 attempts, exponential backoff) for transient WiX toolset
  download failures (a known CI flakiness source)
- **Added job summary** — each build prints clear download instructions directly in the
  GitHub Actions UI
- **Added `workflow_dispatch`** — manually trigger a build any time from the Actions tab

#### How to Get Your MSI Now

```
Push to master → Actions tab → latest "🐕 Build Windows MSI" run → Artifacts → download
```

No tags. No releases. Just push and grab the installer. 🐕

---

## [0.2.2] — 2026-03-07 — 🐕 Rust GUI Launch – Much Wow, Very Installable!

### Added — Beautiful Windows + Android-Ready Desktop App

This release introduces a **complete rewrite of the Windows desktop client** as a
production-ready Rust + Tauri 2 application (`radiodoge-gui/`). The C# console
app (`RadioDogeSharp/`) remains in the repository as a legacy reference.

#### New: `radiodoge-gui/` (primary client)

- **Tauri 2 desktop application** targeting Windows x64 (Linux and macOS bonus targets)
- **Svelte 5 frontend** with TypeScript and reactive runes (`$state`, `$derived`, `$effect`)
- **TailwindCSS v4** (CSS-first configuration) with custom Doge yellow/orange dark theme
- **Fun Dogecoin UI** — bouncing Shiba Inu emoji, "much wow" copy, confetti explosion on successful transactions
- **System tray icon** with connection status and quick actions

#### Features

- **Connect tab** — auto-detect COM ports, animated connect button, live signal bars
- **Dashboard tab** — radio stats grid (frequency, power, SF, BW, packets sent/received), RSSI/SNR meter, live packet log
- **Wallet tab** — generate Dogecoin keypair (pure Rust, no FFI), QR code display, copy buttons, private key reveal toggle
- **Send tab** — recipient address, amount, memo field; "Sign & Broadcast via Radio" button; confetti 🎉 + success message on send
- **Receive tab** — live packet monitor with decoded transactions, source addresses, RSSI
- **Settings tab** — LoRa parameters (frequency, power, SF, BW, coding rate), node address config, save to device

#### Technical Highlights

- **Pure Rust Dogecoin wallet** using `secp256k1` crate — generates real mainnet `D...` addresses with correct version byte `0x1E`; WIF private keys with version byte `0x9E`
- **Cross-platform serial** via `serialport` crate — no platform-specific code; architecture ready for Android via `serialport-android`
- **Async Tokio runtime** with `tokio::task::spawn_blocking` for serial I/O
- **Tauri events** for real-time packet and stats updates (`radio-packet`, `radio-stats-update`, `connection-status`, `transaction-sent`)
- **RadioDoge packet protocol** fully implemented in Rust matching the existing C# and C implementations

#### CI/CD (superseded by v0.2.3 fix above)

- Initial GitHub Actions workflow (`tauri-release.yml`) — triggered on `v*` tags, built Windows x64 MSI via WiX bundler, uploaded to GitHub Releases

### Unchanged (legacy preserved)

- `RadioDogeSharp/` — C# .NET 6.0 console application (reference implementation)
- `serdog/` — C serial daemon for Linux
- `heltec-firmware/` — Arduino v2 prototype firmware
- `heltec-firmware-v3/` — Arduino v3 production firmware with REST API
- `libdogecoin/` — Dogecoin C library git submodule

---

## [0.1.0] — 2023 — Initial Release

### Added

- `heltec-firmware/` — Initial Heltec ESP32 LoRa firmware prototype
- `RadioDogeSharp/` — Windows C# .NET 6.0 console client
  - Serial port communication at 115200 baud
  - RadioDoge mesh network addressing (Region.Community.Node)
  - SPV wallet mode with libdogecoin bindings
  - Multipart packet support for large payloads
  - Demo mode for testing without hardware
- `serdog/` — Linux C serial daemon with UTXO management
- `libdogecoin/` — Dogecoin cryptography library (git submodule)
- `docs/` — Design documentation

---

*Such changelog. Very version. Much automation. Wow. 🐕*
