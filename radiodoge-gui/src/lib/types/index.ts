/**
 * TypeScript types mirroring the Rust types in src-tauri/src/types.rs.
 * These are the shapes of data passed over Tauri IPC.
 */

export interface RadioStats {
  frequencyMhz: number;
  powerDbm: number;
  spreadingFactor: number;
  bandwidthKhz: number;
  codingRate: string;
  rssi: number;
  snr: number | null;
  packetsSent: number;
  packetsReceived: number;
}

export interface NodeAddress {
  region: number;
  community: number;
  node: number;
}

export function nodeAddressToString(addr: NodeAddress): string {
  return `${addr.region}.${addr.community}.${addr.node}`;
}

export interface WalletInfo {
  address: string;
  publicKeyHex: string;
  privateKeyWif: string;
}

export interface LoraSettings {
  frequencyMhz: number;
  powerDbm: number;
  spreadingFactor: number;
  bandwidthKhz: number;
  codingRate: string;
  nodeAddress: NodeAddress;
}

export interface TransactionRequest {
  toAddress: string;
  amountDoge: number;
  memo?: string;
  fromPrivateKeyWif?: string;
  /** Network fee in DOGE; omit for the network-estimated rate (min 0.01 DOGE per started kB). */
  feeDoge?: number;
  /** Bypass the duplicate-broadcast guard for this one send. */
  allowResend?: boolean;
}

/** What `send_transaction` returns. */
export interface SendOutcome {
  message: string;
  txid?: string | null;
  explorerUrl?: string | null;
  frames: number;
}

/** Rich information about a serial port, including USB device details. */
export interface PortInfo {
  /** OS port name, e.g. "COM3" or "/dev/ttyUSB0" */
  name: string;
  /** True if this is a USB serial adapter */
  isUsb: boolean;
  /** USB manufacturer string (if reported) */
  manufacturer?: string;
  /** USB product string (if reported), e.g. "CP2102 USB to UART Bridge" */
  product?: string;
  /** USB Vendor ID */
  vid?: number;
  /** USB Product ID */
  pid?: number;
  /** Short human-readable label for display, e.g. "COM3 — CP2102 USB to UART Bridge" */
  description: string;
  /** True if the VID/PID matches a known Heltec / ESP32 USB adapter */
  isLikelyHeltec: boolean;
}

export interface IncomingPacket {
  timestamp: number;
  source: NodeAddress;
  destination: NodeAddress;
  command: number;
  payloadHex: string;
  decoded?: string;
  rssi: number;
  /** v0.4.0 — mesh hops relayed before reaching us (0 = heard directly). */
  hops?: number;
}

export type ConnectionStatusType = 'disconnected' | 'connecting' | 'connected' | 'error' | 'reconnecting';

// ── v0.3.10 — Android mobile connection types ─────────────────────────────────

/**
 * Android connection lifecycle status.
 * Used by the mobile UI state machine in ConnectionPanel.
 */
export type MobileConnectionStatus =
  | 'idle'        // Nothing happening yet
  | 'searching'   // Device scan running
  | 'connecting'  // Port open, handshake in progress
  | 'connected'   // Board acknowledged — fully ready
  | 'failed';     // Something went wrong

/**
 * A physical device discovered by the Android USB/Bluetooth scanner.
 * Mirrors MobileDeviceInfo in connection-bridge.ts.
 */
export interface MobileDeviceInfo {
  /** OS path or BT address, e.g. "/dev/bus/usb/001/002" */
  path: string;
  /** Human-readable label for the device picker */
  description: string;
  /** Connection medium */
  type: 'usb' | 'bluetooth' | 'unknown';
  /** True if VID/PID matches a known Heltec / ESP32 USB adapter */
  isLikelyHeltec: boolean;
  /** USB Vendor ID (undefined for Bluetooth devices) */
  vid?: number;
  /** USB Product ID (undefined for Bluetooth devices) */
  pid?: number;
}

export interface ConnectionStatusEvent {
  status: ConnectionStatusType;
  port?: string;
  nodeAddress?: NodeAddress;
  message?: string;
  firmwareVersion?: string;
}

/** v0.3.6 — Board live state, reported by CMD_GET_SETTINGS (0x22). Board is source of truth. */
export interface BoardSettings {
  nodeAddress: NodeAddress;
  gatewayMode: boolean;
  /** v0.3.7 — Whether the WiFi radio is enabled on the board */
  wifiEnabled?: boolean;
}

/** v0.3.7 — A recently heard mesh neighbor. */
export interface NeighborEntry {
  address: NodeAddress;
  rssi: number;
  snr?: number | null;
  lastSeen: number; // Unix seconds
  /** v0.3.19 — Last position the node shared over the mesh. */
  position?: GeoPosition;
  positionAt?: number; // Unix seconds
}

/** v0.3.19 — A shared GPS position (WGS-84). */
export interface GeoPosition {
  lat: number;
  lon: number;
  accuracyM?: number;
}

export function mapUrl(p: GeoPosition): string {
  const lat = p.lat.toFixed(5), lon = p.lon.toFixed(5);
  return `https://www.openstreetmap.org/?mlat=${lat}&mlon=${lon}#map=16/${lat}/${lon}`;
}

/** v0.3.6 — Transaction history entry (last 50, persisted to local JSON). */
export interface TxHistoryEntry {
  timestamp: number;
  toAddress: string;
  amountDoge: number;
  memo?: string;
  status: 'sent' | 'failed' | string;
}

/**
 * Result of decoding a Dogecoin address / BIP21 URI from a scanned QR code.
 * Mirrors `radiodoge_core::qr::ParsedPayment` (returned by `scan_qr_from_image`).
 */
export interface ParsedPayment {
  address: string;
  amount: number | null;
  label: string | null;
}

/**
 * Lightweight SPV inclusion result returned by the `verify_tx_inclusion` command.
 * Mirrors `radiodoge_core::spv::TxInclusion`.
 */
export interface TxInclusion {
  txid: string;
  confirmed: boolean;
  confirmations: number;
  blockHeight: number | null;
  blockHash: string | null;
}

/**
 * Map RSSI (dBm) to a signal bar count (1-5).
 */
export function rssiToBars(rssi: number): number {
  if (rssi >= -50) return 5;
  if (rssi >= -65) return 4;
  if (rssi >= -80) return 3;
  if (rssi >= -95) return 2;
  return 1;
}

/**
 * Format a Unix timestamp to a human-readable time string.
 */
export function formatTimestamp(ts: number): string {
  return new Date(ts * 1000).toLocaleTimeString();
}

/**
 * Date and time for records that span days (transaction history). Unix seconds,
 * shown in the user's locale, e.g. "Dec 28, 2026, 3:05 PM".
 */
export function formatDateTime(ts: number): string {
  return new Date(ts * 1000).toLocaleString(undefined, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
  });
}

/**
 * Map a command byte to a human-readable label.
 */
export function commandName(cmd: number): string {
  const map: Record<number, string> = {
    0x00: 'GET ADDR',
    0x01: 'SET ADDR',
    0x02: 'PING',
    0x03: 'MESSAGE',
    0x04: 'BROADCAST',
    0x05: 'MULTIPART',
    0x10: 'DOGE TX',
    0x11: 'BALANCE',
    0x20: 'FW VERSION',
    0x21: 'SET LORA',
    0x22: 'GET SETTINGS',
    0x23: 'SET GATEWAY',
    0x24: 'WIFI TOGGLE',
    0x25: 'ADDR CONFLICT',
    0x26: 'GET BATTERY',
    0x27: 'GET MAC',
    0x28: 'BLE TOGGLE',
    0x29: 'RX ACK',
    0x2A: 'RX PING',
    0x2B: 'RAW TX',
    0x2C: 'RAW RX MODE',
    0x2D: 'RAW RX',
    0x2E: 'DISCOVER',
    0x2F: 'RX ACK SIGNAL',
    0x30: 'RX SIGNAL',
  };
  return map[cmd] ?? `CMD(0x${cmd.toString(16).toUpperCase()})`;
}

/** v0.3.8 — Address book entry: a labelled Dogecoin address saved locally. */
export interface AddressBookEntry {
  id: string;           // UUID (timestamp-based)
  label: string;        // Human-readable nickname, e.g. "Main wallet"
  address: string;      // Dogecoin address (starts with "D")
  createdAt: number;    // Unix timestamp (seconds)
  notes?: string;       // Optional free-text notes
}

/** Result of the `lora_fee_rate` command (gateway fee-rate query over LoRa). */
export interface LoraFeeQuote {
  /** Gateway that answered, or null when nobody did. */
  gateway: string | null;
  /** Rate to sign with, koinus per started kB (already floored/capped locally). */
  rateKoinusPerKb: number;
  /** What the gateway actually reported, if anything (unverified). */
  reportedKoinusPerKb: number | null;
  source: 'gateway' | 'gatewayFloored' | 'fallback';
  note: string;
}

/** Result of the `estimate_fee` command. */
export interface FeeEstimate {
  feeDoge: number;
  rateKoinusPerKb: number;
  inputs: number;
  sizeBytes: number;
}
