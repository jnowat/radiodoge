# Android Bluetooth LE hardware validation checklist

**Goal:** prove the Android BLE transport end to end on real Heltec V3 boards, so it can move from 🧪 preview to
✅ supported. iOS stays deferred until this passes (see [ROADMAP.md](../ROADMAP.md#-future-horizons)).

**No crypto in this session.** Nothing here signs, sends or broadcasts a transaction. Do not load a funded wallet.
Flashing is a separate step, done only when Jacob says go on the boards.

## What is being validated

| Layer | Piece | Where |
|---|---|---|
| App | BLE scan / connect / notify via `tauri-plugin-blec` (`@mnlphlp/plugin-blec`) | `radiodoge-gui/src/lib/device/connection-bridge.ts` |
| App | Every packet built and parsed by the shared Rust core (`mobile_build_*` / `mobile_push_bytes`) | `radiodoge-gui/src-tauri` |
| Firmware | Inbound BLE writes drained each loop by `ProcessBleCommands()` and dispatched through `HandleDesktopCommand` (same path as USB) | `heltec-firmware-v3/heltec-firmware-v3.ino` |
| Firmware | Fixed-length packets run once complete. Variable-length `DOGE_TX` / `REQUEST_BALANCE` run after a 60 ms quiet gap | same |

Nordic UART Service UUIDs (must match on both sides):

```
Service : 6E400001-B5A3-F393-E0A9-E50E24DCCA9E
Write   : 6E400002-B5A3-F393-E0A9-E50E24DCCA9E   (phone → board)
Notify  : 6E400003-B5A3-F393-E0A9-E50E24DCCA9E   (board → phone)
```

## Before you start

- [ ] Two Heltec V3 boards, already on firmware **v0.4.1 or newer** (BLE command execution). The current build
      reports `RadioDoge NV3FW15` from `GET_FIRMWARE_VERSION`. Gateway at `10.0.1`, sender at `10.0.2`.
- [ ] The current release APK is installed on the Android phone (`RadioDoge_<version>_arm64-release.apk`).
- [ ] Bluetooth and Location (needed for BLE scanning on Android) are on, and the app's Nearby devices permission is granted.
- [ ] BLE advertising is enabled on the test board (`ble_enabled`, persisted in NVS; toggled with `BLE_TOGGLE`
      `0x28` or the board web UI). Power-cycle the board if you just changed it.
- [ ] USB-C OTG cable on hand as the fallback and reference transport.

## 1. Discovery and connection (NUS)

- [ ] Connect tab → **📶 Bluetooth** → **⟳ Scan**. The board shows up as `RadioDoge-<region>.<community>.<node>`
      within the 5-second pass.
- [ ] **📶 Connect via Bluetooth**. The status badge goes *Searching… → Connecting… → ✅ Connected*.
- [ ] The connected card shows the board's node address and firmware badge, which proves notifications on
      `6E400003…` reach the Rust framer.
- [ ] Disconnect, then reconnect three times in a row. Each attempt connects within ~10 s with no app restart.

## 2. Command path (phone → board over BLE write)

Each item proves that a write on `6E400002…` reached `ProcessBleCommands()` and that the reply came back over
notify. Open the Debug Console (Ctrl+Shift+D on desktop; the in-app console on Android) to see raw hex.

- [ ] `GET_NODE_ADDR` (`0x00`): the address shown matches the board's OLED.
- [ ] `GET_FIRMWARE_VERSION` (`0x20`): the version string arrives intact (`RadioDoge NV3FWnn`).
- [ ] `GET_SETTINGS` (`0x22`): the gateway-mode state matches the board.
- [ ] `GET_BATTERY` (`0x26`) and `GET_MAC` (`0x27`): plausible values (MAC matches the board label or web UI).
- [ ] **📶 BLE Advertising** quick-toggle off then on (`BLE_TOGGLE` `0x28`). The board acknowledges it and the state
      survives a power cycle. (Turning it off ends the BLE session. Reconnect over USB-C or wait for re-advertise.)

## 3. Ping over the air (BLE → LoRa → BLE)

- [ ] With the second board powered at `10.0.1`, send **📡 Ping** to `10.0.1` from the BLE-connected sender.
- [ ] The far board's OLED shows the ping, and the phone receives `RECEIVED_ACK` / `RECEIVED_ACK_SIGNAL` with
      RSSI/SNR over notify.
- [ ] Repeat 5 times and note how many round trips succeed (target 5/5 at close range).

## 4. Dry variable-length path (no transaction)

- [ ] Run **Ask for fee rate** (`FEE?`) against the gateway over BLE. This exercises a variable-length frame and a
      reply. A `FEE:` reply, or a clean timeout if no daemon is running, both pass. No funds move.
- [ ] Optional: a `REQUEST_BALANCE` for a **watch-only** address. This exercises the 60 ms quiet-gap path in
      `ProcessBleCommands()`. No signing, no send.

## 5. Robustness (non-crypto)

- [ ] Walk out of range until the link drops. The app shows the disconnect and does not hang.
- [ ] Reconnect and repeat one step-2 command.
- [ ] Turn phone Bluetooth off and on mid-session. The app recovers on the next **⟳ Scan**.
- [ ] Compare against USB-C OTG on the same phone. Every step-2 command gives the same answer on both transports.

## Recording results

Note the phone model, Android version, app version, firmware build (`FWnn`), and pass/fail per item, plus any
hex from the Debug Console for failures. File the results as a GitHub issue on `jnowat/radiodoge`. When all of
steps 1–4 pass, update the transport table in `README.md` and the BLE lines in `ROADMAP.md` and
`docs/USER_MANUAL.md` from preview to supported. Only then reopen the iOS question.
