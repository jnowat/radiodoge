//! RadioDoge LoRa packet protocol implementation.
//!
//! This module encodes and decodes the binary packet format used between
//! the desktop app and the Heltec ESP32 LoRa module over serial.
//!
//! Packet format (derived from RadioDogeSharp & serdog source):
//!
//! Single packet:
//!   [0]  Command byte (see CMD_* constants)
//!   [1]  Flags byte (0x00 for standard, 0x01 for multipart)
//!   [2]  Source region
//!   [3]  Source community
//!   [4]  Source node
//!   [5]  Destination region
//!   [6]  Destination community
//!   [7]  Destination node
//!   [8+] Payload (up to MAX_SINGLE_PAYLOAD_LEN bytes)
//!
//! Multipart packet (for payloads > MAX_SINGLE_PAYLOAD_LEN):
//!   [0..8]   Same header as single packet (flags byte = 0x01)
//!   [8]  Total parts (1 byte)
//!   [9]  Part index (0-based, 1 byte)
//!   [10] Part ID high byte
//!   [11] Part ID low byte
//!   [12] Chunk length — how many payload bytes follow (v0.4.2)
//!   [13+] Payload chunk

use std::time::{SystemTime, UNIX_EPOCH};

use crate::types::{IncomingPacket, NodeAddress};

/// Maximum payload bytes in a single (non-multipart) packet
pub const MAX_SINGLE_PAYLOAD_LEN: usize = 192;

/// Maximum parts in a multipart message
pub const MAX_MULTIPART_PARTS: u8 = 20;

// Command bytes (matching RadioDogeSharp's SerialCommandType enum)
pub const CMD_GET_NODE_ADDR: u8 = 0x00;
pub const CMD_SET_NODE_ADDRS: u8 = 0x01;
pub const CMD_PING: u8 = 0x02;
pub const CMD_MESSAGE: u8 = 0x03;
pub const CMD_BROADCAST: u8 = 0x04;
pub const CMD_MULTIPART: u8 = 0x05;
pub const CMD_DOGE_TX: u8 = 0x10; // Dogecoin transaction
pub const CMD_REQUEST_BALANCE: u8 = 0x11; // Balance request
pub const CMD_GET_FIRMWARE_VERSION: u8 = 0x20; // Query firmware version string
pub const CMD_SET_LORA_PARAMS: u8 = 0x21; // Set SF/BW/CR/frequency/TX-power (v0.3.3)
pub const CMD_GET_SETTINGS: u8 = 0x22; // v0.3.6: Query board live state (addr + gateway_mode)
pub const CMD_SET_GATEWAY: u8 = 0x23; // v0.3.6: Set/persist gateway_mode on board
pub const CMD_WIFI_TOGGLE: u8 = 0x24; // v0.3.7: Enable/disable WiFi radio (persists to NVS)
pub const CMD_ADDR_CONFLICT: u8 = 0x25; // v0.3.7: Board-initiated: duplicate node address detected
pub const CMD_GET_BATTERY: u8 = 0x26; // v0.3.8: Query battery voltage (2-byte u16 mV in payload)
pub const CMD_GET_MAC: u8 = 0x27; // v0.3.8: Query board MAC address (6 bytes in payload)
pub const CMD_BLE_TOGGLE: u8 = 0x28; // v0.3.16: Enable/disable BLE advertising (persists to NVS)
pub const CMD_RECEIVED_ACK: u8 = 0x29; // v0.4.0: Board-initiated: over-the-air ACK received from remote node
pub const CMD_RECEIVED_PING: u8 = 0x2A; // v0.4.0: Board-initiated: over-the-air Ping received from remote node
pub const CMD_RAW_TX: u8 = 0x2B; // v0.4.4 (FW12): transmit one raw LoRa frame on an explicit profile
pub const CMD_RAW_RX_MODE: u8 = 0x2C; // v0.4.4 (FW12): enter/leave volatile raw receive mode
pub const CMD_RAW_RX: u8 = 0x2D; // v0.4.4 (FW12): board-initiated raw frame received in raw mode
pub const CMD_RECEIVED_ACK_SIGNAL: u8 = 0x2F; // FW13: board-initiated ACK with signal: header + rssi i16 BE + snr i8. The host folds it into CMD_RECEIVED_ACK.
pub const CMD_RX_SIGNAL: u8 = 0x30; // FW14: board-initiated: signal of the LoRa frame forwarded next: header (src = sender) + rssi i16 BE + snr i8
pub const CMD_DISCOVER: u8 = 0x2E; // Node discovery: board transmits a broadcast PING; every node in range ACKs

// ─── Firmware legacy serial enum ─────────────────────────────────────────────
//
// The board serves its own older serial protocol on the same port, and two of
// its replies reach a host that never asked for them. They are not desktop
// packets and carry no addresses; they exist here only so the framing loops
// consume exactly the right number of bytes and stay aligned.
/// `[0x3F, 3, 'h', board_version, firmware_version]` — legacy hardware info.
pub const LEGACY_HARDWARE_INFO: u8 = 0x3F;
/// `[0xFE, 1, 0x06 | 0x15]` — legacy ACK / NACK result code.
pub const LEGACY_RESULT_CODE: u8 = 0xFE;

/// Single packet header length in bytes
pub const SINGLE_HDR_LEN: usize = 8;
/// Multipart packet header length (single header + 5 multipart bytes)
///
/// **v0.4.2 — grew from 12 to 13.** The fifth byte is the chunk length. Without
/// it a multipart frame has no in-band size, so a framer reading a byte stream
/// had to guess: it assumed every chunk was full and swallowed whatever followed
/// a short final part. Serial is a byte stream in *both* directions — host→board
/// and gateway board→daemon — so that guess corrupted the one frame that carries
/// a signed transaction. With an explicit length every multipart frame is
/// self-delimiting and framing is exact everywhere.
pub const MULTIPART_HDR_LEN: usize = 13;

/// Offset of the chunk-length byte inside a multipart header.
pub const MULTIPART_LEN_OFFSET: usize = 12;

/// Multipart header bytes beyond the standard 8-byte header:
/// `[total, index, session_hi, session_lo, chunk_len]`.
///
/// The firmware calls the same quantity `DESKTOP_MULTIPART_EXTRA`; the two must
/// agree, because it is how many bytes the board reads before it knows how long
/// the chunk is.
pub const MULTIPART_EXTRA_LEN: usize = MULTIPART_HDR_LEN - SINGLE_HDR_LEN;

/// Flags byte: standard single packet
pub const FLAG_STANDARD: u8 = 0x00;
/// Flags byte: this packet is part of a multipart sequence
pub const FLAG_MULTIPART: u8 = 0x01;

/// v0.4.0 — Maximum number of mesh hops a packet may be relayed before it is
/// dropped. Bounds rebroadcast storms independently of the dedup table.
pub const MAX_MESH_HOPS: u8 = 8;

/// The flags byte packs the mesh hop count into its upper nibble and the
/// single/multipart flag into its lower nibble, so hop tracking is backward
/// compatible: freshly built packets have hops = 0 (upper nibble clear).
///
/// Extract the hop count (0–15) from a flags byte.
pub fn hops_from_flags(flags: u8) -> u8 {
    (flags >> 4) & 0x0F
}

/// Combine a base flags value (lower nibble, e.g. [`FLAG_MULTIPART`]) with a hop
/// count (upper nibble).
pub fn flags_with_hops(base: u8, hops: u8) -> u8 {
    (base & 0x0F) | ((hops.min(0x0F)) << 4)
}

/// `true` if a flags byte marks the packet as part of a multipart sequence.
///
/// Only the low nibble carries the multipart bit; the high nibble is the mesh
/// hop count, so a relayed multipart frame still reports `true`.
pub fn is_multipart_flags(flags: u8) -> bool {
    (flags & 0x0F) == FLAG_MULTIPART
}

/// Produce the relayed form of a packet: the same bytes with the header's hop
/// count incremented by one.
///
/// Returns `None` if the packet is too short to have a header, or if it has
/// already reached [`MAX_MESH_HOPS`] (in which case a relay must drop it rather
/// than forward it, preventing mesh storms).
pub fn relay_packet(pkt: &[u8]) -> Option<Vec<u8>> {
    relay_packet_with_limit(pkt, MAX_MESH_HOPS)
}

/// [`relay_packet`] with an explicit hop cap. The app-format relay
/// ([`crate::relay`]) uses the firmware's cap of 3 rather than [`MAX_MESH_HOPS`].
pub fn relay_packet_with_limit(pkt: &[u8], max_hops: u8) -> Option<Vec<u8>> {
    if pkt.len() < SINGLE_HDR_LEN {
        return None;
    }
    let hops = hops_from_flags(pkt[1]);
    if hops >= max_hops.min(0x0F) {
        return None;
    }
    let mut relayed = pkt.to_vec();
    relayed[1] = flags_with_hops(pkt[1], hops + 1);
    Some(relayed)
}

/// Build a GET_NODE_ADDR command to query the Heltec device's address.
pub fn build_get_node_addr(src: &NodeAddress) -> Vec<u8> {
    let broadcast = NodeAddress::broadcast();
    build_header(CMD_GET_NODE_ADDR, FLAG_STANDARD, src, &broadcast)
}

/// Build a GET_FIRMWARE_VERSION command (CMD 0x20).
/// The device should respond with a packet whose payload is the version string.
pub fn build_get_firmware_version(src: &NodeAddress) -> Vec<u8> {
    build_header(
        CMD_GET_FIRMWARE_VERSION,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    )
}

/// Build a PING packet to check if the device is alive.
pub fn build_ping(src: &NodeAddress, dst: &NodeAddress) -> Vec<u8> {
    build_header(CMD_PING, FLAG_STANDARD, src, dst)
}

/// Build a DISCOVER command (CMD 0x2E).
///
/// The board answers with an 8-byte echo and transmits a PING to the
/// broadcast address. Firmware with discovery support ACKs a broadcast PING
/// after a random 0–3 s jitter, and each ACK reaches the host as
/// [`CMD_RECEIVED_ACK`] with the responder as source, which updates the
/// neighbor table. Older firmware ignores the command.
pub fn build_discover(src: &NodeAddress) -> Vec<u8> {
    build_header(CMD_DISCOVER, FLAG_STANDARD, src, &NodeAddress::broadcast())
}

/// Build a text MESSAGE packet.
///
/// `text` longer than [`MAX_SINGLE_PAYLOAD_LEN`] is truncated on a UTF-8
/// character boundary, so the payload is always valid UTF-8 for the receiver to
/// decode (a plain byte-slice cut can land mid-sequence and produce mojibake).
pub fn build_message(src: &NodeAddress, dst: &NodeAddress, text: &str) -> Vec<u8> {
    let mut packet = build_header(CMD_MESSAGE, FLAG_STANDARD, src, dst);
    packet.extend_from_slice(truncate_on_char_boundary(text, MAX_SINGLE_PAYLOAD_LEN).as_bytes());
    packet
}

/// Longest prefix of `text` that fits in `max_bytes` without splitting a
/// multi-byte UTF-8 character.
fn truncate_on_char_boundary(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Build a BROADCAST packet (sent to all nodes).
pub fn build_broadcast(src: &NodeAddress, text: &str) -> Vec<u8> {
    build_message(src, &NodeAddress::broadcast(), text)
}

/// Build a Dogecoin transaction packet.
/// If payload exceeds MAX_SINGLE_PAYLOAD_LEN, use build_multipart_packets instead.
pub fn build_doge_tx(src: &NodeAddress, dst: &NodeAddress, tx_payload: &[u8]) -> Vec<u8> {
    let mut packet = build_header(CMD_DOGE_TX, FLAG_STANDARD, src, dst);
    let clamped = &tx_payload[..tx_payload.len().min(MAX_SINGLE_PAYLOAD_LEN)];
    packet.extend_from_slice(clamped);
    packet
}

/// Build a GET_SETTINGS command (CMD 0x22) — v0.3.6.
/// Board replies with a 5-byte payload:
/// `[region, community, node, gateway_mode, wifi_enabled]` (13 bytes total).
/// The `wifi_enabled` byte was added in v0.3.7; parsers accept a 4-byte payload
/// from older firmware and default `wifi_enabled` to true.
pub fn build_get_settings(src: &NodeAddress) -> Vec<u8> {
    build_header(
        CMD_GET_SETTINGS,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    )
}

/// Build a SET_GATEWAY command (CMD 0x23) — v0.3.6.
/// Payload byte: 1 = enable gateway mode, 0 = disable.
pub fn build_set_gateway(src: &NodeAddress, enable: bool) -> Vec<u8> {
    let mut packet = build_header(
        CMD_SET_GATEWAY,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    packet.push(if enable { 1u8 } else { 0u8 });
    packet
}

/// Build a WIFI_TOGGLE command (CMD 0x24) — v0.3.7.
/// Payload byte: 1 = enable WiFi radio, 0 = disable (power saving).
pub fn build_wifi_toggle(src: &NodeAddress, enable: bool) -> Vec<u8> {
    let mut packet = build_header(
        CMD_WIFI_TOGGLE,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    packet.push(if enable { 1u8 } else { 0u8 });
    packet
}

/// Build a GET_BATTERY command (CMD 0x26) — v0.3.8.
/// Board replies with 2-byte big-endian u16 (battery voltage in mV).
pub fn build_get_battery(src: &NodeAddress) -> Vec<u8> {
    build_header(
        CMD_GET_BATTERY,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    )
}

/// Build a GET_MAC command (CMD 0x27) — v0.3.8.
/// Board replies with 6 raw MAC address bytes.
pub fn build_get_mac(src: &NodeAddress) -> Vec<u8> {
    build_header(CMD_GET_MAC, FLAG_STANDARD, src, &NodeAddress::broadcast())
}

/// Build a BLE_TOGGLE command (CMD 0x28) — v0.3.16.
/// Payload byte: 1 = enable BLE advertising, 0 = disable (power saving).
/// Board persists setting to NVS.
pub fn build_ble_toggle(src: &NodeAddress, enable: bool) -> Vec<u8> {
    let mut packet = build_header(
        CMD_BLE_TOGGLE,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    packet.push(if enable { 1u8 } else { 0u8 });
    packet
}

/// Build a CMD_REQUEST_BALANCE packet.
/// The gateway that receives this will query Blockbook for `doge_address` and reply with
/// a CMD_MESSAGE containing `"BAL:{koinus}"` addressed back to `src`.
pub fn build_request_balance(src: &NodeAddress, doge_address: &str) -> Vec<u8> {
    build_request_balance_to(src, &NodeAddress::broadcast(), doge_address)
}

/// [`build_request_balance`] addressed to one gateway. Firmware up to FW11 only
/// hands a received 0x10/0x11 to its daemon when the packet is addressed to that
/// board, so a broadcast request is heard but never answered.
pub fn build_request_balance_to(
    src: &NodeAddress,
    dst: &NodeAddress,
    doge_address: &str,
) -> Vec<u8> {
    let mut packet = build_header(CMD_REQUEST_BALANCE, FLAG_STANDARD, src, dst);
    let addr_bytes = doge_address.as_bytes();
    packet.extend_from_slice(&addr_bytes[..addr_bytes.len().min(MAX_SINGLE_PAYLOAD_LEN)]);
    packet
}

/// Return the exact total byte count for commands with fixed-size replies.
/// Returns None for variable-length commands (e.g., CMD_MESSAGE, CMD_GET_FIRMWARE_VERSION).
/// Used by the serial read loop to advance the accumulator precisely, avoiding
/// packet-boundary drift when multiple responses arrive in the same read.
pub fn exact_packet_len(cmd: u8) -> Option<usize> {
    match cmd {
        CMD_GET_NODE_ADDR => Some(8), // header only
        CMD_PING => Some(8),          // header only (ACK)
        // CMD_REQUEST_BALANCE has a variable-length payload (Dogecoin address) — handled as variable
        CMD_SET_LORA_PARAMS => Some(8),      // header only (ACK)
        CMD_ADDR_CONFLICT => Some(8),        // header only
        CMD_SET_NODE_ADDRS => Some(8),       // header only (ACK)
        CMD_SET_GATEWAY => Some(9),          // header + 1 byte (gateway_mode)
        CMD_WIFI_TOGGLE => Some(9),          // header + 1 byte (wifi_enabled)
        CMD_GET_SETTINGS => Some(13),        // header + 5 bytes [region, community, node, gw, wifi]
        CMD_GET_BATTERY => Some(10),         // header + 2 bytes (voltage_mv big-endian)
        CMD_GET_MAC => Some(14),             // header + 6 bytes (MAC address)
        CMD_BLE_TOGGLE => Some(9),           // header + 1 byte (ble_enabled)
        CMD_RECEIVED_ACK_SIGNAL => Some(11), // header + rssi i16 BE + snr i8
        CMD_RX_SIGNAL => Some(11),           // header + rssi i16 BE + snr i8
        CMD_RECEIVED_ACK => Some(8),         // header only; src = remote node that sent the ACK
        CMD_RECEIVED_PING => Some(8),        // header only; src = remote node that sent the Ping
        CMD_RAW_TX => Some(9),               // header + 1 byte (status: 1 = sent)
        CMD_RAW_RX_MODE => Some(9),          // header + 1 byte (raw RX active)
        CMD_DISCOVER => Some(8),             // header only (echo)

        // The firmware's legacy result code: `[0xFE, 1, ACK|NAK]`, three bytes,
        // not a desktop packet at all. A gateway board emits one every time it
        // relays a host MESSAGE — which is exactly what a `TX_ACK` is — so this
        // lands in the daemon's stream routinely.
        //
        // Without a length here the framer treated `0xFE` as the start of an
        // 8-byte packet, waited, and then took five bytes from whatever came
        // next: an acknowledgement from the board corrupted the packet behind
        // it. Framed at its real length the three bytes are consumed and
        // discarded (`parse_incoming` rejects anything shorter than a header),
        // and the stream stays aligned.
        LEGACY_RESULT_CODE => Some(3),
        // Legacy hardware-info reply: `[0x3F, 3, 'h', board, firmware]`.
        LEGACY_HARDWARE_INFO => Some(5),

        _ => None, // variable length (0x03 MSG, 0x20 FW version, etc.)
    }
}

/// `true` if a flags byte is one the protocol can actually produce.
///
/// The low nibble is the single/multipart flag, so it is only ever `0x0` or
/// `0x1`; the high nibble is a hop count and may be anything. Checking this
/// rejects 14 of every 16 byte values, which matters for resynchronisation —
/// see [`looks_like_packet_start`].
fn is_plausible_flags(flags: u8) -> bool {
    (flags & 0x0F) <= FLAG_MULTIPART
}

/// `true` if `buf` plausibly begins a packet.
///
/// Stronger than [`is_known_command`] alone, because the command set overlaps
/// heavily with printable ASCII and text can share the link with packets.
/// `0x20` is both `CMD_GET_FIRMWARE_VERSION` and the space character,
/// `0x21`–`0x2A` are `!"#$%&'()*`, and `0x62`/`0x64`/`0x68`/`0x6D` are
/// `b`/`d`/`h`/`m` — so a log line resynchronises on its first space and the
/// next eight characters get read as a header.
///
/// Firmware v0.4.2 stopped writing its runtime log to the serial port for
/// exactly this reason, but the check stays load-bearing: older boards write a
/// line per received packet, every board still prints a boot banner, and
/// `HOST_SERIAL_DEBUG` puts the log back on the wire deliberately.
///
/// Requiring the following byte to be a valid flags value discards most of
/// those: in text, the byte after a space is usually a letter, and only two of
/// every sixteen byte values are a legal flags byte. A packet is never rejected
/// by this, because every packet this protocol builds has a flags low nibble of
/// `0x0` or `0x1`.
///
/// With only one byte buffered the flags byte has not arrived yet, so the
/// command byte alone decides and the caller waits for more data.
pub fn looks_like_packet_start(buf: &[u8]) -> bool {
    match buf {
        [] => false,
        [cmd] => is_known_command(*cmd),
        [cmd, flags, ..] => is_known_command(*cmd) && is_plausible_flags(*flags),
    }
}

/// Index of the first byte in `buf` that could begin a packet.
///
/// Everything before it is noise and the caller should discard that prefix in
/// one operation. Returns `buf.len()` when nothing in the buffer can start a
/// packet, i.e. discard all of it.
///
/// Callers used to drop noise with `remove(0)` in a loop. `Vec::remove(0)`
/// shifts the entire remaining buffer, so discarding a `k`-byte run of debug
/// text from an `n`-byte accumulator moved `O(k·n)` bytes — and a single log
/// line is easily 200 bytes. Scanning first and draining once is `O(n)`.
pub fn resync_offset(buf: &[u8]) -> usize {
    (0..buf.len())
        .find(|&i| looks_like_packet_start(&buf[i..]))
        .unwrap_or(buf.len())
}

// ─── Host → board capability gating ──────────────────────────────────────────

/// First firmware build that frames a host→board multipart sequence correctly.
///
/// Builds before this read header byte 1 as a payload length while the host
/// writes its *flags* there, and then drained every buffered byte into a single
/// frame — so a multipart sequence arrived glued together and misaligned. Build
/// 11 (v0.4.2) reads the exact number of bytes each frame declares, so parts
/// stay separate no matter how they are buffered.
pub const MIN_MULTIPART_FIRMWARE: u32 = 11;

/// Extract the numeric build from a firmware version string.
///
/// The board reports `"RadioDoge NV3FW11"`; the app also stores the string with
/// the `RadioDoge ` prefix already stripped, so both forms are accepted. Returns
/// `None` when no `FW<digits>` field is present.
pub fn firmware_build_number(version: &str) -> Option<u32> {
    let idx = version.find("FW")?;
    let digits: String = version[idx + 2..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse().ok()
}

/// `true` when the connected board can receive a multipart sequence over serial.
///
/// An unknown version is treated as "cannot" — a board that never answered
/// `GET_FIRMWARE_VERSION` is more likely to be old than new, and guessing wrong
/// in the optimistic direction means transmitting a transaction no receiver can
/// reconstruct.
pub fn firmware_supports_multipart(version: Option<&str>) -> bool {
    version
        .and_then(firmware_build_number)
        .is_some_and(|b| b >= MIN_MULTIPART_FIRMWARE)
}

/// The largest payload the connected board will accept from its serial host.
pub fn max_host_payload_len(version: Option<&str>) -> usize {
    if firmware_supports_multipart(version) {
        MAX_MULTIPART_PAYLOAD_LEN
    } else {
        MAX_SINGLE_PAYLOAD_LEN
    }
}

/// Check that a payload can actually reach the board over the host serial link.
///
/// On firmware ≥ [`MIN_MULTIPART_FIRMWARE`] the limit is the multipart ceiling,
/// which comfortably covers any realistic signed transaction. On older firmware
/// the limit is a single 192-byte packet: those builds mis-frame multipart, and
/// sending anyway produced no error and a corrupted transmission — for a signed
/// transaction, a silent loss of money. So the check is mandatory on every send
/// path rather than advisory.
///
/// `firmware_version` is the string the board reported for
/// [`CMD_GET_FIRMWARE_VERSION`], or `None` if it never answered.
pub fn check_host_payload_fits(
    payload_len: usize,
    firmware_version: Option<&str>,
) -> Result<(), String> {
    let limit = max_host_payload_len(firmware_version);
    if payload_len <= limit {
        return Ok(());
    }
    if firmware_supports_multipart(firmware_version) {
        return Err(format!(
            "Payload is {} bytes; a multipart sequence carries at most {} ({} parts of {}). \
             Broadcast it over the internet instead (`radiodoge-cli broadcast`, or the \
             Wallet tab's direct broadcast).",
            payload_len, MAX_MULTIPART_PAYLOAD_LEN, MAX_MULTIPART_PARTS, MULTIPART_CHUNK_LEN
        ));
    }
    Err(format!(
        "Payload is {} bytes; this board accepts at most {} per packet. Sending a larger \
         payload over LoRa needs firmware v0.4.2 (FW{}) or newer — the board reports {}. \
         Flash the firmware in `heltec-firmware-v3/`, or broadcast this transaction over \
         the internet instead (`radiodoge-cli broadcast`, or the Wallet tab's direct \
         broadcast).",
        payload_len,
        MAX_SINGLE_PAYLOAD_LEN,
        MIN_MULTIPART_FIRMWARE,
        firmware_version.unwrap_or("no version"),
    ))
}

/// Build the frames for one host→board send, choosing single or multipart.
///
/// This is the one place that decides how a payload is put on the wire, so the
/// GUI, the CLI and the Android bridge cannot drift apart on it. The caller must
/// write the frames **in order, one at a time**, waiting for the board to
/// acknowledge each — see `SerialManager::send_frames`. The board's serial
/// receive buffer is small, and a burst that overruns it loses bytes silently.
pub fn build_tx_frames(
    src: &NodeAddress,
    dst: &NodeAddress,
    cmd: u8,
    payload: &[u8],
    firmware_version: Option<&str>,
) -> Result<Vec<Vec<u8>>, String> {
    if payload.is_empty() {
        // The board skips the radio entirely for a zero-length payload but still
        // acknowledges the frame, so an empty send would be reported as
        // successful having transmitted nothing at all.
        return Err("nothing to send: the payload is empty".to_string());
    }
    check_host_payload_fits(payload.len(), firmware_version)?;
    if payload.len() <= MAX_SINGLE_PAYLOAD_LEN {
        let mut pkt = build_header(cmd, FLAG_STANDARD, src, dst);
        pkt.extend_from_slice(payload);
        return Ok(vec![pkt]);
    }
    try_build_multipart_packets(src, dst, cmd, payload)
}

/// `true` if `byte` can legitimately start a packet.
///
/// The framing loops use this to resynchronise: the board can also emit plain
/// text (a boot banner always, its whole runtime log on firmware before v0.4.2),
/// and any byte that cannot begin a packet is dropped until the stream lines up
/// again. Every transport must agree on this set — a command missing here is
/// silently discarded as noise, which then shifts every packet behind it by one
/// byte.
///
/// The trailing values (`0x3F`, `0x62`, `0x64`, `0x68`, `0x6D`, `0xFE`) are
/// firmware-side message IDs that predate the desktop command range.
pub fn is_known_command(byte: u8) -> bool {
    matches!(
        byte,
        CMD_GET_NODE_ADDR
            | CMD_SET_NODE_ADDRS
            | CMD_PING
            | CMD_MESSAGE
            | CMD_BROADCAST
            | CMD_MULTIPART
            | CMD_DOGE_TX
            | CMD_REQUEST_BALANCE
            | CMD_GET_FIRMWARE_VERSION
            | CMD_SET_LORA_PARAMS
            | CMD_GET_SETTINGS
            | CMD_SET_GATEWAY
            | CMD_WIFI_TOGGLE
            | CMD_ADDR_CONFLICT
            | CMD_GET_BATTERY
            | CMD_GET_MAC
            | CMD_BLE_TOGGLE
            | CMD_RECEIVED_ACK
            | CMD_RECEIVED_ACK_SIGNAL
            | CMD_RX_SIGNAL
            | CMD_RECEIVED_PING
            | CMD_RAW_TX
            | CMD_RAW_RX_MODE
            | CMD_RAW_RX
            | CMD_DISCOVER
            | LEGACY_HARDWARE_INFO
            | 0x62
            | 0x64
            | 0x68
            | 0x6D
            | LEGACY_RESULT_CODE
    )
}

/// Decide how many bytes of `buf` belong to the packet that starts at `buf[0]`.
///
/// This is the single framing rule shared by every transport that has to cut a
/// byte stream into packets: the desktop serial read loop and the Android
/// USB/BLE bridge. Keeping it in one place is what stops the two paths from
/// drifting apart.
///
/// Returns `None` when `buf` does not yet hold a complete packet — the caller
/// must keep the bytes buffered and retry after the next read. It never returns
/// a length longer than `buf`, so `&buf[..n]` is always a valid slice.
///
/// Rules:
/// - Fixed-length commands ([`exact_packet_len`]) need exactly that many bytes.
/// - `CMD_GET_FIRMWARE_VERSION` carries a NUL-terminated string; the packet ends
///   at the NUL. Without one we wait, unless the payload has already reached
///   [`MAX_SINGLE_PAYLOAD_LEN`] (a board that never sends the terminator must not
///   wedge the stream forever).
/// - Other variable-length commands have no in-band length, so all buffered
///   payload bytes are taken, capped at [`MAX_SINGLE_PAYLOAD_LEN`].
pub fn frame_packet_len(cmd: u8, buf: &[u8]) -> Option<usize> {
    // The firmware's legacy replies are shorter than a desktop header, so their
    // length has to be resolved before the header-length guard below —
    // otherwise a three-byte result code would wait forever for five bytes that
    // belong to the next packet.
    if let Some(n) = exact_packet_len(cmd) {
        if n < SINGLE_HDR_LEN {
            return if buf.len() >= n { Some(n) } else { None };
        }
    }

    if buf.len() < SINGLE_HDR_LEN {
        return None;
    }

    // A multipart frame is identified by its flags byte, not its command byte —
    // it reuses the carried command (e.g. CMD_DOGE_TX). Its 13-byte header ends
    // with an explicit chunk length, so the frame boundary is exact: a short
    // final part no longer consumes the packet queued behind it.
    if is_multipart_flags(buf[1]) {
        if buf.len() < MULTIPART_HDR_LEN {
            return None;
        }
        let chunk_len = (buf[MULTIPART_LEN_OFFSET] as usize).min(MULTIPART_CHUNK_LEN);
        let total = MULTIPART_HDR_LEN + chunk_len;
        return if buf.len() >= total {
            Some(total)
        } else {
            None
        };
    }

    if let Some(n) = exact_packet_len(cmd) {
        // A fixed-size reply split across two reads must wait for its tail,
        // not be emitted short.
        return if buf.len() >= n { Some(n) } else { None };
    }

    let after_hdr = &buf[SINGLE_HDR_LEN..];

    // A raw-mode frame carries its own length: [rssi u16, snr, len, data].
    if cmd == CMD_RAW_RX {
        if after_hdr.len() < RAW_RX_META_LEN {
            return None;
        }
        let total = SINGLE_HDR_LEN + RAW_RX_META_LEN + after_hdr[3] as usize;
        return if buf.len() >= total {
            Some(total)
        } else {
            None
        };
    }

    if cmd == CMD_GET_FIRMWARE_VERSION {
        return match after_hdr.iter().position(|&b| b == 0) {
            Some(i) => Some(SINGLE_HDR_LEN + i + 1), // include the NUL
            None if after_hdr.len() >= MAX_SINGLE_PAYLOAD_LEN => {
                Some(SINGLE_HDR_LEN + MAX_SINGLE_PAYLOAD_LEN)
            }
            None => None, // terminator still in flight
        };
    }

    Some(SINGLE_HDR_LEN + after_hdr.len().min(MAX_SINGLE_PAYLOAD_LEN))
}

/// `true` if the frame at the head of `buf` has no length anywhere in the
/// protocol, so [`frame_packet_len`] can only take "whatever has arrived so
/// far". A receiver must wait for a quiet gap on the line before framing such a
/// packet: a LoRa MESSAGE relayed by the board arrives over several USB reads,
/// and cutting it at the first read boundary emitted the first few characters
/// as one packet and misparsed the rest (a text byte such as `h` = 0x68 looks
/// like a packet start).
pub fn is_unbounded_frame(cmd: u8, buf: &[u8]) -> bool {
    if buf.len() >= 2 && is_multipart_flags(buf[1]) {
        return false;
    }
    exact_packet_len(cmd).is_none() && cmd != CMD_GET_FIRMWARE_VERSION && cmd != CMD_RAW_RX
}

// ─── Raw LoRa mode (firmware v0.4.4 / FW12) ─────────────────────────────────

/// First firmware build with `CMD_RAW_TX` / `CMD_RAW_RX_MODE`.
pub const MIN_RAW_LORA_FIRMWARE: u32 = 12;
/// Encoded [`RawProfile`] length on the wire.
pub const RAW_PROFILE_LEN: usize = 12;
/// `[rssi i16 BE, snr i8, len u8]` ahead of a raw frame's data.
pub const RAW_RX_META_LEN: usize = 4;
/// Largest raw frame the board accepts from the host (248-byte extra payload
/// limit minus the profile).
pub const MAX_RAW_TX_LEN: usize = 248 - RAW_PROFILE_LEN;
/// Board-side default raw RX timeout when the host passes 0, and the ceiling.
pub const RAW_RX_DEFAULT_TIMEOUT_S: u16 = 600;
pub const RAW_RX_MAX_TIMEOUT_S: u16 = 3600;

/// Radio settings for one raw transmit or a raw receive session.
///
/// Raw mode never touches the board's saved RadioDoge settings: a raw TX
/// restores them immediately, and raw RX is volatile, times out, and is left
/// automatically before any RadioDoge transmission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawProfile {
    /// LoRa sync word (Meshtastic uses 0x2B; RadioDoge uses the private 0x12).
    pub sync_word: u8,
    pub sf: u8,
    /// 0 = 125 kHz, 1 = 250 kHz, 2 = 500 kHz.
    pub bw_idx: u8,
    /// Coding rate 4/5..4/8, given as 1..4.
    pub cr: u8,
    pub freq_khz: u32,
    pub power_dbm: i8,
    pub preamble: u16,
}

impl RawProfile {
    /// Meshtastic LongFast on the US default slot (906.875 MHz).
    pub fn meshtastic_longfast_us() -> Self {
        RawProfile {
            sync_word: 0x2B,
            sf: 11,
            bw_idx: 1,
            cr: 1,
            freq_khz: 906_875,
            power_dbm: 17,
            preamble: 16,
        }
    }

    /// Same checks the firmware applies; a profile that fails here would be NACKed.
    pub fn validate(&self) -> Result<(), String> {
        if !(7..=12).contains(&self.sf) {
            return Err(format!("SF {} out of range 7–12", self.sf));
        }
        if self.bw_idx > 2 {
            return Err("bandwidth index must be 0–2".into());
        }
        if !(1..=4).contains(&self.cr) {
            return Err("coding rate must be 1–4 (4/5–4/8)".into());
        }
        if !(2..=22).contains(&self.power_dbm) {
            return Err(format!("TX power {} dBm out of range 2–22", self.power_dbm));
        }
        if !(6..=64).contains(&self.preamble) {
            return Err(format!("preamble {} out of range 6–64", self.preamble));
        }
        if !(150_000..=960_000).contains(&self.freq_khz) {
            return Err(format!("frequency {} kHz out of range", self.freq_khz));
        }
        Ok(())
    }

    pub fn encode(&self) -> [u8; RAW_PROFILE_LEN] {
        let f = self.freq_khz.to_be_bytes();
        let p = self.preamble.to_be_bytes();
        [
            self.sync_word,
            self.sf,
            self.bw_idx,
            self.cr,
            f[0],
            f[1],
            f[2],
            f[3],
            self.power_dbm as u8,
            p[0],
            p[1],
            0,
        ]
    }
}

/// `true` when the connected board understands raw LoRa commands.
pub fn firmware_supports_raw(version: Option<&str>) -> bool {
    version
        .and_then(firmware_build_number)
        .is_some_and(|b| b >= MIN_RAW_LORA_FIRMWARE)
}

/// Build a CMD_RAW_TX packet: header + profile + frame.
pub fn build_raw_tx(
    src: &NodeAddress,
    profile: &RawProfile,
    frame: &[u8],
) -> Result<Vec<u8>, String> {
    profile.validate()?;
    if frame.is_empty() {
        return Err("nothing to send: the raw frame is empty".into());
    }
    if frame.len() > MAX_RAW_TX_LEN {
        return Err(format!(
            "raw frame is {} bytes; the board accepts at most {}",
            frame.len(),
            MAX_RAW_TX_LEN
        ));
    }
    let mut pkt = build_header(CMD_RAW_TX, FLAG_STANDARD, src, &NodeAddress::broadcast());
    pkt.extend_from_slice(&profile.encode());
    pkt.extend_from_slice(frame);
    Ok(pkt)
}

/// Build a CMD_RAW_RX_MODE packet. `profile: None` leaves raw mode.
pub fn build_raw_rx_mode(
    src: &NodeAddress,
    profile: Option<&RawProfile>,
    timeout_s: u16,
) -> Result<Vec<u8>, String> {
    let mut pkt = build_header(
        CMD_RAW_RX_MODE,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    match profile {
        Some(p) => {
            p.validate()?;
            pkt.push(1);
            pkt.extend_from_slice(&p.encode());
        }
        None => {
            pkt.push(0);
            pkt.extend_from_slice(&[0u8; RAW_PROFILE_LEN]);
        }
    }
    pkt.extend_from_slice(&timeout_s.min(RAW_RX_MAX_TIMEOUT_S).to_be_bytes());
    Ok(pkt)
}

/// One frame the board heard in raw RX mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRxFrame {
    pub rssi: i16,
    pub snr: i8,
    pub data: Vec<u8>,
}

/// Parse the payload (bytes after the 8-byte header) of a CMD_RAW_RX packet.
pub fn parse_raw_rx(payload: &[u8]) -> Option<RawRxFrame> {
    if payload.len() < RAW_RX_META_LEN {
        return None;
    }
    let n = payload[3] as usize;
    let data = payload.get(RAW_RX_META_LEN..RAW_RX_META_LEN + n)?.to_vec();
    Some(RawRxFrame {
        rssi: i16::from_be_bytes([payload[0], payload[1]]),
        snr: payload[2] as i8,
        data,
    })
}

/// Build a SET_LORA_PARAMS packet (CMD 0x21).
///
/// Payload format (8 bytes):
///   [0]    Spreading factor (7–12)
///   [1]    Bandwidth index (0=125kHz, 1=250kHz, 2=500kHz)
///   [2]    Coding rate denominator (5–8, meaning 4/5 .. 4/8)
///   [3..7] Frequency in kHz, big-endian `u32` (e.g. 915000)
///   [7]    TX power in dBm (2–22)
///
/// **v0.4.1 — the frequency field was widened from 2 bytes to 4.** It previously
/// sent only `freq_khz >> 8` and `freq_khz & 0xFF`, which is 16 bits for a value
/// that needs 20: 915000 kHz went out as 63032 kHz, with the top 4 bits dropped.
/// The two formerly-reserved trailing bytes now carry the missing range, and TX
/// power moved from `[5]` to `[7]` so the frequency is a contiguous `u32`.
///
/// This is a safe wire change because no shipped firmware ever read these bytes
/// — `0x21` was a no-op ACK until the same release that widened the field, so
/// there is no deployed board parsing the old layout.
pub fn build_set_lora_params(
    src: &NodeAddress,
    sf: u8,
    bw_idx: u8,
    cr: u8,
    freq_khz: u32,
    tx_power: u8,
) -> Vec<u8> {
    let mut packet = build_header(
        CMD_SET_LORA_PARAMS,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    packet.extend_from_slice(&[sf, bw_idx, cr]);
    packet.extend_from_slice(&freq_khz.to_be_bytes());
    packet.push(tx_power);
    packet
}

/// Read back a [`build_set_lora_params`] payload (the 8 bytes after the header).
/// Returns `(sf, bw_idx, cr, freq_khz, tx_power)`, or `None` if it is too short.
pub fn parse_set_lora_params(payload: &[u8]) -> Option<(u8, u8, u8, u32, u8)> {
    if payload.len() < 8 {
        return None;
    }
    let freq_khz = u32::from_be_bytes([payload[3], payload[4], payload[5], payload[6]]);
    Some((payload[0], payload[1], payload[2], freq_khz, payload[7]))
}

/// Build a SET_NODE_ADDRS packet to configure the device's LoRa address.
pub fn build_set_node_addr(src: &NodeAddress, new_addr: &NodeAddress) -> Vec<u8> {
    let mut packet = build_header(
        CMD_SET_NODE_ADDRS,
        FLAG_STANDARD,
        src,
        &NodeAddress::broadcast(),
    );
    // Payload: the new address bytes
    packet.push(new_addr.region);
    packet.push(new_addr.community);
    packet.push(new_addr.node);
    packet
}

/// Payload bytes carried by one multipart part (the 4 extra multipart header
/// bytes come out of the single-packet payload budget).
pub const MULTIPART_CHUNK_LEN: usize =
    MAX_SINGLE_PAYLOAD_LEN - (MULTIPART_HDR_LEN - SINGLE_HDR_LEN);

/// The largest payload that can be expressed as a multipart sequence.
pub const MAX_MULTIPART_PAYLOAD_LEN: usize = MULTIPART_CHUNK_LEN * MAX_MULTIPART_PARTS as usize;

/// Split a large payload into multipart packets (for payloads > MAX_SINGLE_PAYLOAD_LEN).
///
/// Each part has a 13-byte header:
///   [0..8]  Standard header (with FLAG_MULTIPART)
///   [8]     Total parts count
///   [9]     This part's index (0-based)
///   [10-11] Unique session ID (random u16, same for all parts)
///   [12]    Chunk length — payload bytes in this part
///
/// Returns an empty vec if `payload` exceeds [`MAX_MULTIPART_PAYLOAD_LEN`].
/// Prefer [`try_build_multipart_packets`], which reports that as an error
/// instead of leaving the caller to notice nothing was sent.
pub fn build_multipart_packets(
    src: &NodeAddress,
    dst: &NodeAddress,
    cmd: u8,
    payload: &[u8],
) -> Vec<Vec<u8>> {
    try_build_multipart_packets(src, dst, cmd, payload).unwrap_or_default()
}

/// Split a large payload into multipart packets, erroring when it does not fit.
///
/// A payload needing more than [`MAX_MULTIPART_PARTS`] parts cannot be encoded:
/// the part index and count are one byte each in a fixed-size sequence the
/// receiver reassembles. Earlier revisions silently kept the first 20 parts and
/// stamped them with a truncated total, so the receiver reassembled a corrupt
/// payload while the sender reported success — for a signed transaction that is
/// a silent loss, so it is now a hard error.
pub fn try_build_multipart_packets(
    src: &NodeAddress,
    dst: &NodeAddress,
    cmd: u8,
    payload: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    if payload.is_empty() {
        // `chunks` yields nothing for an empty slice, which would stamp every
        // frame with total_parts = 0 — a shape the parser rejects. There is
        // nothing to split, so say so instead of emitting an empty sequence.
        return Err("cannot build a multipart sequence for an empty payload".to_string());
    }
    if payload.len() > MAX_MULTIPART_PAYLOAD_LEN {
        return Err(format!(
            "payload of {} bytes needs {} multipart parts, but the protocol allows at most {} ({} bytes)",
            payload.len(),
            payload.len().div_ceil(MULTIPART_CHUNK_LEN),
            MAX_MULTIPART_PARTS,
            MAX_MULTIPART_PAYLOAD_LEN,
        ));
    }

    let chunks: Vec<&[u8]> = payload.chunks(MULTIPART_CHUNK_LEN).collect();
    let total_parts = chunks.len();
    #[cfg(feature = "native")]
    let session_id = rand::random::<u16>();
    // Protocol-only builds (wasm) have no RNG; derive a session id from the payload.
    #[cfg(not(feature = "native"))]
    let session_id = payload
        .iter()
        .fold(0x9E37u16, |h, &b| h.rotate_left(5) ^ u16::from(b));

    Ok(chunks
        .into_iter()
        .enumerate()
        .map(|(idx, chunk)| {
            let mut packet = build_header(cmd, FLAG_MULTIPART, src, dst);
            packet.push(total_parts as u8);
            packet.push(idx as u8);
            packet.extend_from_slice(&session_id.to_be_bytes());
            // Explicit chunk length (v0.4.2). `chunks` never yields more than
            // MULTIPART_CHUNK_LEN (187) bytes, so this always fits in a u8.
            packet.push(chunk.len() as u8);
            packet.extend_from_slice(chunk);
            packet
        })
        .collect())
}

// ─── Multipart reassembly ────────────────────────────────────────────────────

/// One parsed multipart frame, as produced by [`parse_multipart`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultipartPart<'a> {
    /// The command the reassembled payload carries (e.g. [`CMD_DOGE_TX`]).
    pub command: u8,
    pub source: NodeAddress,
    pub destination: NodeAddress,
    /// Mesh hop count from the flags byte's upper nibble.
    pub hops: u8,
    /// How many parts make up the complete payload.
    pub total_parts: u8,
    /// This part's 0-based position.
    pub index: u8,
    /// Random id shared by every part of one payload.
    pub session_id: u16,
    pub chunk: &'a [u8],
}

/// Parse a multipart frame. Returns `None` if `buf` is not a well-formed
/// multipart packet — including structurally impossible part counts/indices,
/// which are rejected here so the reassembler never has to defend against them.
///
/// The declared chunk length (v0.4.2) is authoritative: the chunk is exactly
/// that many bytes, and a frame whose declared length exceeds either
/// [`MULTIPART_CHUNK_LEN`] or the bytes actually present is rejected rather than
/// silently shortened. Reassembling a transaction from a chunk the sender did
/// not write is worse than dropping the frame and letting the session time out.
pub fn parse_multipart(buf: &[u8]) -> Option<MultipartPart<'_>> {
    if buf.len() < MULTIPART_HDR_LEN || !is_multipart_flags(buf[1]) {
        return None;
    }
    let total_parts = buf[8];
    let index = buf[9];
    if total_parts == 0 || total_parts > MAX_MULTIPART_PARTS || index >= total_parts {
        return None;
    }
    let chunk_len = buf[MULTIPART_LEN_OFFSET] as usize;
    if chunk_len > MULTIPART_CHUNK_LEN || buf.len() < MULTIPART_HDR_LEN + chunk_len {
        return None;
    }
    Some(MultipartPart {
        command: buf[0],
        source: NodeAddress::new(buf[2], buf[3], buf[4]),
        destination: NodeAddress::new(buf[5], buf[6], buf[7]),
        hops: hops_from_flags(buf[1]),
        total_parts,
        index,
        session_id: u16::from_be_bytes([buf[10], buf[11]]),
        chunk: &buf[MULTIPART_HDR_LEN..MULTIPART_HDR_LEN + chunk_len],
    })
}

/// How long an incomplete multipart session is kept before being discarded.
/// Matches the firmware's `MULTIPART_TIMEOUT_MS` (30 s) so both ends give up together.
pub const MULTIPART_SESSION_TIMEOUT_SECS: u64 = 30;

/// Maximum multipart payloads being assembled at once. Beyond this the oldest
/// session is evicted, bounding memory against a node that starts many
/// sequences and finishes none.
pub const MAX_CONCURRENT_MULTIPART_SESSIONS: usize = 8;

#[derive(Debug)]
struct MultipartSession {
    command: u8,
    destination: NodeAddress,
    hops: u8,
    total_parts: u8,
    /// One slot per part; `None` until that part arrives.
    parts: Vec<Option<Vec<u8>>>,
    received: usize,
    started_at: u64,
}

/// Reassembles multipart payloads split by [`try_build_multipart_packets`].
///
/// Parts may arrive out of order, duplicated, or interleaved with other
/// sequences — sessions are keyed by `(source, session_id)`. Incomplete
/// sessions are dropped after [`MULTIPART_SESSION_TIMEOUT_SECS`], and at most
/// [`MAX_CONCURRENT_MULTIPART_SESSIONS`] are tracked at once, so a peer that
/// never finishes a sequence cannot grow memory without bound.
///
/// Time is passed in rather than read from the clock, which keeps the type
/// deterministic and lets the tests drive expiry directly.
///
/// ```
/// # use radiodoge_core::radio::*;
/// # use radiodoge_core::types::NodeAddress;
/// let (src, dst) = (NodeAddress::new(10, 0, 1), NodeAddress::new(10, 0, 2));
/// let payload = vec![7u8; 400];
/// let packets = try_build_multipart_packets(&src, &dst, CMD_DOGE_TX, &payload).unwrap();
///
/// let mut rx = MultipartReassembler::new();
/// let mut done = None;
/// for pkt in &packets {
///     done = rx.push(&parse_multipart(pkt).unwrap(), 0);
/// }
/// assert_eq!(done.unwrap().payload, payload);
/// ```
#[derive(Debug, Default)]
pub struct MultipartReassembler {
    sessions: Vec<((NodeAddress, u16), MultipartSession)>,
}

/// A fully reassembled multipart payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledPayload {
    pub command: u8,
    pub source: NodeAddress,
    pub destination: NodeAddress,
    pub hops: u8,
    pub payload: Vec<u8>,
}

impl MultipartReassembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of sequences currently being assembled (for diagnostics/tests).
    pub fn pending_sessions(&self) -> usize {
        self.sessions.len()
    }

    /// Absorb one part. Returns the complete payload once the final missing
    /// part arrives, otherwise `None`.
    ///
    /// `now_secs` is a monotonic-ish wall clock in seconds, used only for
    /// session expiry.
    pub fn push(&mut self, part: &MultipartPart<'_>, now_secs: u64) -> Option<AssembledPayload> {
        self.expire(now_secs);

        let key = (part.source.clone(), part.session_id);

        let slot = self.sessions.iter().position(|(k, _)| *k == key);
        let slot = match slot {
            Some(i) => {
                // A sender reusing a session id with a different shape means the
                // previous sequence was abandoned; start over rather than mixing
                // parts of two payloads into one buffer.
                let stale = {
                    let s = &self.sessions[i].1;
                    s.total_parts != part.total_parts || s.command != part.command
                };
                if stale {
                    self.sessions[i].1 = MultipartSession::new(part, now_secs);
                }
                i
            }
            None => {
                if self.sessions.len() >= MAX_CONCURRENT_MULTIPART_SESSIONS {
                    // Evict the least recently started session.
                    if let Some(oldest) = self
                        .sessions
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, (_, s))| s.started_at)
                        .map(|(i, _)| i)
                    {
                        self.sessions.remove(oldest);
                    }
                }
                self.sessions
                    .push((key, MultipartSession::new(part, now_secs)));
                self.sessions.len() - 1
            }
        };

        let session = &mut self.sessions[slot].1;

        // A duplicate part is ignored rather than counted twice; a retransmit
        // must not make the session look complete when parts are still missing.
        let cell = &mut session.parts[part.index as usize];
        if cell.is_none() {
            *cell = Some(part.chunk.to_vec());
            session.received += 1;
        }
        // Track the highest hop count seen — the payload travelled at least that far.
        session.hops = session.hops.max(part.hops);

        if session.received < session.total_parts as usize {
            return None;
        }

        let (_, session) = self.sessions.remove(slot);
        let mut payload = Vec::new();
        for chunk in session.parts.into_iter() {
            payload.extend_from_slice(&chunk.expect("all parts present when received == total"));
        }
        Some(AssembledPayload {
            command: session.command,
            source: part.source.clone(),
            destination: session.destination,
            hops: session.hops,
            payload,
        })
    }

    /// Drop sessions that have been incomplete for too long.
    fn expire(&mut self, now_secs: u64) {
        self.sessions.retain(|(_, s)| {
            now_secs.saturating_sub(s.started_at) < MULTIPART_SESSION_TIMEOUT_SECS
        });
    }
}

impl MultipartSession {
    fn new(part: &MultipartPart<'_>, now_secs: u64) -> Self {
        MultipartSession {
            command: part.command,
            destination: part.destination.clone(),
            hops: part.hops,
            total_parts: part.total_parts,
            parts: vec![None; part.total_parts as usize],
            received: 0,
            started_at: now_secs,
        }
    }
}

/// Parse an incoming byte buffer into an IncomingPacket.
///
/// Returns None if the buffer is too short or malformed.
pub fn parse_incoming(buf: &[u8], rssi: i16) -> Option<IncomingPacket> {
    if buf.len() < SINGLE_HDR_LEN {
        return None;
    }

    let mut command = buf[0];
    let hops = hops_from_flags(buf[1]);
    let mut rssi = rssi;
    let mut snr = None;
    let mut buf = buf;
    // FW13 reports an over-the-air ACK with the signal it was heard at. Fold it
    // into a plain RECEIVED_ACK so every consumer keeps matching on 0x29.
    if command == CMD_RECEIVED_ACK_SIGNAL {
        if buf.len() < SINGLE_HDR_LEN + 3 {
            return None;
        }
        rssi = i16::from_be_bytes([buf[SINGLE_HDR_LEN], buf[SINGLE_HDR_LEN + 1]]);
        snr = Some(buf[SINGLE_HDR_LEN + 2] as i8);
        command = CMD_RECEIVED_ACK;
        buf = &buf[..SINGLE_HDR_LEN];
    }

    let source = NodeAddress::new(buf[2], buf[3], buf[4]);
    let destination = NodeAddress::new(buf[5], buf[6], buf[7]);

    let payload = &buf[SINGLE_HDR_LEN..];
    let payload_hex = hex::encode(payload);

    // Try to decode known payload formats
    let decoded = decode_payload(command, payload);

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    Some(IncomingPacket {
        timestamp,
        source,
        destination,
        command,
        payload_hex,
        decoded,
        rssi,
        hops,
        snr,
    })
}

/// Turn one framed packet into an [`IncomingPacket`], transparently reassembling
/// multipart sequences.
///
/// This is what both framing loops call, so the desktop serial path and the
/// Android USB/BLE bridge treat multipart identically and every downstream
/// consumer — GUI, packet log, gateway daemon — sees a single complete packet
/// rather than fragments it would have to stitch together itself.
///
/// Returns `None` for a fragment that does not yet complete a payload.
pub fn ingest_packet(
    buf: &[u8],
    rssi: i16,
    reassembler: &mut MultipartReassembler,
    now_secs: u64,
) -> Option<IncomingPacket> {
    if buf.len() >= SINGLE_HDR_LEN && is_multipart_flags(buf[1]) {
        // A malformed multipart frame is dropped rather than surfaced as a
        // bogus single packet with multipart header bytes in its payload.
        let part = parse_multipart(buf)?;
        let done = reassembler.push(&part, now_secs)?;
        return Some(assembled_to_packet(done, rssi));
    }
    parse_incoming(buf, rssi)
}

/// FW14 — Remembers the most recent `CMD_RX_SIGNAL` so it can be attached to
/// the forwarded frame that follows it.
///
/// The board writes `RX_SIGNAL` (src, RSSI, SNR) just before each LoRa frame it
/// hands to the host. Both framing loops (desktop serial and the Android
/// bridge) feed every frame through [`RxSignalLatch::observe`]; a signal frame
/// is consumed there, and the next frame from the same source within
/// [`RX_SIGNAL_MAX_AGE_MS`] picks its values up via [`RxSignalLatch::take_for`].
#[derive(Debug, Default, Clone)]
pub struct RxSignalLatch {
    last: Option<(NodeAddress, i16, i8, u64)>,
}

/// A signal older than this no longer describes the frame behind it.
pub const RX_SIGNAL_MAX_AGE_MS: u64 = 2_000;

impl RxSignalLatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget any stored signal, e.g. when the radio connection resets, so a
    /// reading from the previous session is never attached to the next one.
    pub fn clear(&mut self) {
        self.last = None;
    }

    /// `true` if any signal is currently stored (not yet used or cleared).
    pub fn is_pending(&self) -> bool {
        self.last.is_some()
    }

    /// `true` if `frame` was an `RX_SIGNAL` frame (now stored, not a packet).
    pub fn observe(&mut self, frame: &[u8], now_ms: u64) -> bool {
        if frame.first() != Some(&CMD_RX_SIGNAL) {
            return false;
        }
        if frame.len() >= SINGLE_HDR_LEN + 3 {
            let src = NodeAddress::new(frame[2], frame[3], frame[4]);
            let rssi = i16::from_be_bytes([frame[SINGLE_HDR_LEN], frame[SINGLE_HDR_LEN + 1]]);
            self.last = Some((src, rssi, frame[SINGLE_HDR_LEN + 2] as i8, now_ms));
        }
        true
    }

    /// RSSI/SNR for the frame that follows a signal, if it came from the same
    /// sender recently enough. The stored signal is used at most once.
    pub fn take_for(&mut self, frame: &[u8], now_ms: u64) -> Option<(i16, i8)> {
        if frame.len() < 5 {
            return None;
        }
        let (src, rssi, snr, at) = self.last.take()?;
        let fresh = now_ms.saturating_sub(at) <= RX_SIGNAL_MAX_AGE_MS;
        (fresh && src == NodeAddress::new(frame[2], frame[3], frame[4])).then_some((rssi, snr))
    }
}

/// Feed one framed buffer through the signal latch and the reassembler.
/// Returns `None` for a signal frame, a multipart fragment, or a malformed
/// frame; otherwise the packet, carrying the signal the board reported for it.
pub fn ingest_with_signal(
    buf: &[u8],
    rssi: i16,
    latch: &mut RxSignalLatch,
    reassembler: &mut MultipartReassembler,
    now_ms: u64,
) -> Option<IncomingPacket> {
    if latch.observe(buf, now_ms) {
        return None;
    }
    let signal = latch.take_for(buf, now_ms);
    let mut p = ingest_packet(
        buf,
        signal.map(|s| s.0).unwrap_or(rssi),
        reassembler,
        now_ms / 1000,
    )?;
    if let Some((_, snr)) = signal {
        p.snr = Some(snr);
    }
    Some(p)
}

/// Build the `IncomingPacket` a completed multipart payload represents, as if it
/// had arrived as one packet.
fn assembled_to_packet(a: AssembledPayload, rssi: i16) -> IncomingPacket {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    IncomingPacket {
        timestamp,
        source: a.source,
        destination: a.destination,
        command: a.command,
        payload_hex: hex::encode(&a.payload),
        decoded: decode_payload(a.command, &a.payload),
        rssi,
        hops: a.hops,
        snr: None,
    }
}

/// Attempt to decode a packet payload based on command type.
pub fn decode_payload(command: u8, payload: &[u8]) -> Option<String> {
    match command {
        CMD_PING => Some("🏓 PING".to_string()),
        CMD_MESSAGE | CMD_BROADCAST => {
            std::str::from_utf8(payload).ok().map(|s| {
                let text = s.trim_end_matches('\0').trim();
                // Gateway balance response: "BAL:{koinus}"
                if let Some(koinus_str) = text.strip_prefix("BAL:") {
                    if let Ok(koinus) = koinus_str.parse::<u64>() {
                        return format!("💰 Balance: {:.8} DOGE", koinus as f64 / 1e8);
                    }
                }
                // Gateway fee-rate reply / query (see fee_query).
                if let Some(rate) = crate::fee_query::parse_fee_reply(text) {
                    return format!(
                        "⛽ Gateway fee rate: {:.8} DOGE/kB (unverified)",
                        rate as f64 / 1e8
                    );
                }
                if crate::fee_query::is_fee_query(text) {
                    return "⛽ Fee rate request".to_string();
                }
                // Shared GPS position: "POS:lat,lon[,acc]"
                if let Some(pos) = crate::geo::Position::from_message(text) {
                    return pos.describe();
                }
                // Gateway held the tx for retry / network rejected it.
                if let Some(txid) = text.strip_prefix("TX_QUEUED:") {
                    return format!("⏳ TX queued at gateway (will retry): txid={}", txid);
                }
                if let Some(rest) = text.strip_prefix("TX_NACK:") {
                    let (txid, why) = rest.split_once(':').unwrap_or((rest, ""));
                    return format!("❌ TX rejected by network: txid={} {}", txid, why);
                }
                // Gateway TX acknowledgement: "TX_ACK:{txid}"
                if let Some(txid) = text.strip_prefix("TX_ACK:") {
                    return format!("✅ TX confirmed: txid={}", txid);
                }
                format!("💬 {}", text)
            })
        }
        CMD_GET_NODE_ADDR => Some("📍 GET NODE ADDRESS".to_string()),
        CMD_SET_NODE_ADDRS => {
            if payload.len() >= 3 {
                Some(format!(
                    "📍 SET ADDR: {}.{}.{}",
                    payload[0], payload[1], payload[2]
                ))
            } else {
                None
            }
        }
        #[cfg(not(feature = "native"))]
        CMD_DOGE_TX => Some(format!(
            "🐕 Dogecoin transaction payload ({} bytes)",
            payload.len()
        )),
        #[cfg(feature = "native")]
        CMD_DOGE_TX => {
            if crate::wallet::is_signed_tx_payload(payload) {
                Some(format!("🐕 {}", crate::wallet::describe_signed_tx(payload)))
            } else {
                crate::wallet::decode_transaction_payload(payload).map(|s| format!("🐕 {}", s))
            }
        }
        CMD_REQUEST_BALANCE => {
            if payload.is_empty() {
                Some("💰 REQUEST BALANCE".to_string())
            } else {
                let addr = std::str::from_utf8(payload)
                    .unwrap_or("?")
                    .trim_matches('\0')
                    .trim();
                Some(format!("💰 REQUEST BALANCE: {}", addr))
            }
        }
        CMD_GET_FIRMWARE_VERSION => std::str::from_utf8(payload)
            .ok()
            .map(|s| format!("🔧 FW: {}", s.trim_matches('\0').trim())),
        CMD_GET_SETTINGS => {
            if payload.len() >= 4 {
                let gw = if payload[3] != 0 { "GW ON" } else { "GW OFF" };
                let wifi = if payload.len() >= 5 {
                    if payload[4] != 0 {
                        " WiFi ON"
                    } else {
                        " WiFi OFF"
                    }
                } else {
                    ""
                };
                Some(format!(
                    "⚙️ SETTINGS: addr={}.{}.{} {}{}",
                    payload[0], payload[1], payload[2], gw, wifi
                ))
            } else {
                Some("⚙️ GET_SETTINGS".to_string())
            }
        }
        CMD_SET_GATEWAY => {
            if !payload.is_empty() {
                Some(format!(
                    "🌐 SET_GATEWAY: {}",
                    if payload[0] != 0 { "ON" } else { "OFF" }
                ))
            } else {
                Some("🌐 SET_GATEWAY".to_string())
            }
        }
        CMD_WIFI_TOGGLE => {
            if !payload.is_empty() {
                Some(format!(
                    "📡 WIFI: {}",
                    if payload[0] != 0 { "ON" } else { "OFF" }
                ))
            } else {
                Some("📡 WIFI_TOGGLE".to_string())
            }
        }
        CMD_ADDR_CONFLICT => {
            if payload.len() >= 3 {
                Some(format!(
                    "⚠️ ADDR CONFLICT: {}.{}.{}",
                    payload[0], payload[1], payload[2]
                ))
            } else {
                Some("⚠️ ADDR CONFLICT".to_string())
            }
        }
        CMD_GET_BATTERY => {
            if payload.len() >= 2 {
                let mv = u16::from_be_bytes([payload[0], payload[1]]);
                Some(format!("🔋 BATTERY: {:.2}V ({}mV)", mv as f32 / 1000.0, mv))
            } else {
                Some("🔋 GET_BATTERY".to_string())
            }
        }
        CMD_GET_MAC => {
            if payload.len() >= 6 {
                Some(format!(
                    "🔑 MAC: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                    payload[0], payload[1], payload[2], payload[3], payload[4], payload[5]
                ))
            } else {
                Some("🔑 GET_MAC".to_string())
            }
        }
        CMD_BLE_TOGGLE => {
            if !payload.is_empty() {
                Some(format!(
                    "📶 BLE: {}",
                    if payload[0] != 0 { "ON" } else { "OFF" }
                ))
            } else {
                Some("📶 BLE_TOGGLE".to_string())
            }
        }
        CMD_RECEIVED_ACK => Some("📨 ACK received".to_string()),
        CMD_RECEIVED_PING => Some("🏓 Ping received".to_string()),
        CMD_RAW_TX => Some(format!(
            "📡 Raw TX {}",
            if payload.first() == Some(&1) {
                "sent"
            } else {
                "failed"
            }
        )),
        CMD_RAW_RX_MODE => Some(format!(
            "📡 Raw RX mode {}",
            if payload.first() == Some(&1) {
                "ON"
            } else {
                "OFF"
            }
        )),
        CMD_RAW_RX => Some(match parse_raw_rx(payload) {
            Some(r) => format!("📡 Raw frame {} B, RSSI {} dBm", r.data.len(), r.rssi),
            None => "📡 Raw frame".to_string(),
        }),
        CMD_DISCOVER => Some("📡 Discovery ping sent".to_string()),
        CMD_RX_SIGNAL => Some("📶 Signal report".to_string()),
        _ => None,
    }
}

/// Build a standard 8-byte packet header.
fn build_header(cmd: u8, flags: u8, src: &NodeAddress, dst: &NodeAddress) -> Vec<u8> {
    vec![
        cmd,
        flags,
        src.region,
        src.community,
        src.node,
        dst.region,
        dst.community,
        dst.node,
    ]
}

#[cfg(test)]
mod tests {

    /// FW14: an RX_SIGNAL frame is consumed and its RSSI/SNR land on the next
    /// frame from the same sender; a stale or mismatched signal is dropped.
    #[test]
    fn test_rx_signal_latch_clear_drops_pending_signal() {
        let sig = [CMD_RX_SIGNAL, 0, 10, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF, 0xAA, 9];
        let mut latch = RxSignalLatch::new();
        assert!(!latch.is_pending());
        assert!(latch.observe(&sig, 1_000));
        assert!(latch.is_pending());
        latch.clear();
        assert!(!latch.is_pending());
        let next = [CMD_PING, 0, 10, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF];
        assert_eq!(latch.take_for(&next, 1_001), None);
    }

    #[test]
    fn test_rx_signal_latch_attaches_to_next_frame() {
        let gw = NodeAddress::new(10, 0, 1);
        let me = NodeAddress::new(10, 0, 2);
        let sig = [CMD_RX_SIGNAL, 0, 10, 0, 1, 0xFF, 0xFF, 0xFF, 0xFF, 0xAA, 9];
        assert_eq!(exact_packet_len(CMD_RX_SIGNAL), Some(11));
        assert!(is_known_command(CMD_RX_SIGNAL));
        let mut msg = vec![
            CMD_MESSAGE,
            0,
            gw.region,
            gw.community,
            gw.node,
            me.region,
            me.community,
            me.node,
        ];
        msg.extend_from_slice(b"TX_ACK:abc");
        let mut latch = RxSignalLatch::new();
        let mut rx = MultipartReassembler::new();
        assert!(ingest_with_signal(&sig, 0, &mut latch, &mut rx, 1_000).is_none());
        let p = ingest_with_signal(&msg, 0, &mut latch, &mut rx, 1_100).expect("message parses");
        assert_eq!((p.rssi, p.snr), (-86, Some(9)));
        // used once
        let p = ingest_with_signal(&msg, 0, &mut latch, &mut rx, 1_200).unwrap();
        assert_eq!((p.rssi, p.snr), (0, None));
        // stale
        ingest_with_signal(&sig, 0, &mut latch, &mut rx, 1_000);
        let p = ingest_with_signal(
            &msg,
            0,
            &mut latch,
            &mut rx,
            1_000 + RX_SIGNAL_MAX_AGE_MS + 1,
        )
        .unwrap();
        assert_eq!(p.snr, None);
        // different sender
        let mut other = sig;
        other[4] = 7;
        ingest_with_signal(&other, 0, &mut latch, &mut rx, 5_000);
        assert_eq!(
            ingest_with_signal(&msg, 0, &mut latch, &mut rx, 5_010)
                .unwrap()
                .snr,
            None
        );
    }

    #[test]
    fn test_received_ack_signal_carries_snr() {
        let ack = [
            CMD_RECEIVED_ACK_SIGNAL,
            0,
            10,
            0,
            1,
            0xFF,
            0xFF,
            0xFF,
            0xFF,
            0xAA,
            0xFB,
        ];
        let p = parse_incoming(&ack, 0).unwrap();
        assert_eq!(
            (p.command, p.rssi, p.snr),
            (CMD_RECEIVED_ACK, -86, Some(-5))
        );
    }

    use super::*;

    fn test_src() -> NodeAddress {
        NodeAddress::new(10, 0, 1)
    }
    fn test_dst() -> NodeAddress {
        NodeAddress::new(10, 0, 2)
    }

    #[test]
    fn test_build_discover() {
        let p = build_discover(&test_src());
        assert_eq!(p.len(), 8);
        assert_eq!(p[0], CMD_DISCOVER);
        assert_eq!(&p[5..8], &[0xFF, 0xFF, 0xFF]);
        assert!(looks_like_packet_start(&p));
        assert_eq!(frame_packet_len(CMD_DISCOVER, &p), Some(8));
    }

    #[test]
    fn test_build_ping() {
        let packet = build_ping(&test_src(), &test_dst());
        assert_eq!(packet.len(), SINGLE_HDR_LEN);
        assert_eq!(packet[0], CMD_PING);
        assert_eq!(packet[2], 10); // src region
        assert_eq!(packet[5], 10); // dst region
    }

    #[test]
    fn test_build_message() {
        let packet = build_message(&test_src(), &test_dst(), "much wow");
        assert_eq!(packet[0], CMD_MESSAGE);
        let payload = &packet[SINGLE_HDR_LEN..];
        assert_eq!(payload, b"much wow");
    }

    #[test]
    fn test_multipart_splitting() {
        let big_payload = vec![0xAA; 400];
        let parts = build_multipart_packets(&test_src(), &test_dst(), CMD_MESSAGE, &big_payload);
        assert!(
            parts.len() > 1,
            "Large payload should be split into multiple parts"
        );
        for part in &parts {
            assert!(part.len() <= MAX_SINGLE_PAYLOAD_LEN + SINGLE_HDR_LEN + 4);
        }
    }

    #[test]
    fn test_parse_incoming() {
        let packet = build_ping(&test_src(), &test_dst());
        let parsed = parse_incoming(&packet, -70).expect("Should parse valid packet");
        assert_eq!(parsed.command, CMD_PING);
        assert_eq!(parsed.source.region, 10);
        assert_eq!(parsed.rssi, -70);
        assert_eq!(parsed.hops, 0, "a freshly built packet has 0 hops");
    }

    #[test]
    fn test_hop_flags_pack_unpack() {
        assert_eq!(hops_from_flags(0x00), 0);
        assert_eq!(hops_from_flags(0x01), 0); // multipart flag, 0 hops
        assert_eq!(hops_from_flags(0x30), 3);
        assert_eq!(hops_from_flags(0x31), 3); // 3 hops + multipart flag
                                              // Round-trip: base flag preserved in the low nibble, hops in the high nibble.
        let f = flags_with_hops(FLAG_MULTIPART, 5);
        assert_eq!(f & 0x0F, FLAG_MULTIPART);
        assert_eq!(hops_from_flags(f), 5);
        // Hop count saturates at 15 (4-bit field).
        assert_eq!(hops_from_flags(flags_with_hops(FLAG_STANDARD, 99)), 15);
    }

    #[test]
    fn test_relay_packet_increments_hops() {
        let pkt = build_broadcast(&test_src(), "mesh msg");
        let relayed = relay_packet(&pkt).expect("first relay should succeed");
        let parsed = parse_incoming(&relayed, 0).expect("relayed packet parses");
        assert_eq!(parsed.hops, 1);
        // Source/dest/command survive the relay unchanged.
        assert_eq!(parsed.command, CMD_MESSAGE);
        assert_eq!(parsed.source, test_src());

        // Relaying again bumps to 2.
        let relayed2 = relay_packet(&relayed).expect("second relay");
        assert_eq!(parse_incoming(&relayed2, 0).unwrap().hops, 2);
    }

    #[test]
    fn test_relay_packet_drops_at_hop_limit() {
        let mut pkt = build_broadcast(&test_src(), "loopy");
        // Force the hop count to the limit.
        pkt[1] = flags_with_hops(pkt[1], MAX_MESH_HOPS);
        assert!(
            relay_packet(&pkt).is_none(),
            "a packet at the hop limit must be dropped, not relayed"
        );
    }

    #[test]
    fn test_relay_packet_rejects_short_buffer() {
        assert!(relay_packet(&[0x03, 0x00, 0x01]).is_none());
    }

    /// Regression test for the back-to-back framing bug fixed in v0.3.16.
    ///
    /// When two packets arrive in a single serial read, the framing loop must
    /// pre-slice the accumulator to the exact packet length before calling
    /// parse_incoming.  Without this, the first packet's payload_hex includes
    /// the raw bytes of every subsequent packet.
    #[test]
    fn test_ack_signal_folds_into_received_ack() {
        let pkt = [
            CMD_RECEIVED_ACK_SIGNAL,
            0,
            10,
            0,
            2,
            0xFF,
            0xFF,
            0xFF,
            0xFF,
            0xB5,
            0x07,
        ];
        assert_eq!(exact_packet_len(CMD_RECEIVED_ACK_SIGNAL), Some(pkt.len()));
        let p = parse_incoming(&pkt, 0).expect("parses");
        assert_eq!(
            (p.command, p.rssi, p.payload_hex.as_str()),
            (CMD_RECEIVED_ACK, -75, "")
        );
        assert_eq!(p.source, NodeAddress::new(10, 0, 2));
        assert!(parse_incoming(&pkt[..9], 0).is_none());
    }

    #[test]
    fn test_parse_incoming_does_not_bleed_into_next_packet() {
        let src = test_src();
        let dst = test_dst();

        // Two back-to-back packets in one buffer, as they might arrive from the
        // serial port: a CMD_MESSAGE followed immediately by a CMD_PING.
        let mut combined = build_message(&src, &dst, "hello");
        combined.extend_from_slice(&build_ping(&src, &dst));

        let msg_len = SINGLE_HDR_LEN + b"hello".len();

        // Parse only the first packet's bytes.
        let parsed =
            parse_incoming(&combined[..msg_len], 0).expect("Should parse valid CMD_MESSAGE");

        assert_eq!(parsed.command, CMD_MESSAGE);
        // payload_hex must be exactly "hello" — not "hello" + the PING header bytes.
        assert_eq!(
            parsed.payload_hex,
            hex::encode(b"hello"),
            "payload_hex must not include bytes from the subsequent PING packet"
        );
    }

    /// A fixed-length reply split across two serial reads must not be emitted short.
    ///
    /// Regression test: the framing loops used to clamp the packet length with
    /// `.min(buffer.len())`, so a 13-byte GET_SETTINGS whose first 9 bytes had
    /// arrived was parsed as a 9-byte packet with a 1-byte payload. The
    /// remaining 4 bytes were then misread as the start of a new packet.
    #[test]
    fn test_frame_packet_len_waits_for_partial_fixed_length_packet() {
        let full = {
            let mut p = build_get_settings(&test_src());
            p.extend_from_slice(&[10, 0, 1, 1, 1]); // 5-byte settings payload
            p
        };
        assert_eq!(full.len(), 13);

        // Every prefix short of the full packet must report "not yet".
        for n in SINGLE_HDR_LEN..full.len() {
            assert_eq!(
                frame_packet_len(CMD_GET_SETTINGS, &full[..n]),
                None,
                "a {}-byte prefix of a 13-byte packet must wait for more data",
                n
            );
        }
        assert_eq!(frame_packet_len(CMD_GET_SETTINGS, &full), Some(13));

        // With a second packet appended, the length is still exactly the first packet.
        let mut two = full.clone();
        two.extend_from_slice(&build_ping(&test_src(), &test_dst()));
        assert_eq!(frame_packet_len(CMD_GET_SETTINGS, &two), Some(13));
    }

    /// A firmware-version string is NUL-terminated, so framing must wait for the
    /// terminator instead of emitting whatever bytes happen to have arrived.
    #[test]
    fn test_frame_packet_len_waits_for_version_terminator() {
        let mut pkt = vec![CMD_GET_FIRMWARE_VERSION, 0x00, 10, 0, 1, 0xFF, 0xFF, 0xFF];
        pkt.extend_from_slice(b"RadioDoge NV3FW08");
        // No NUL yet and the payload is well under the cap — keep waiting.
        assert_eq!(frame_packet_len(CMD_GET_FIRMWARE_VERSION, &pkt), None);

        pkt.push(0);
        assert_eq!(
            frame_packet_len(CMD_GET_FIRMWARE_VERSION, &pkt),
            Some(pkt.len())
        );

        // A board that never sends a terminator must not wedge the stream forever.
        let mut runaway = vec![CMD_GET_FIRMWARE_VERSION, 0x00, 10, 0, 1, 0xFF, 0xFF, 0xFF];
        runaway.extend(vec![b'x'; MAX_SINGLE_PAYLOAD_LEN + 40]);
        assert_eq!(
            frame_packet_len(CMD_GET_FIRMWARE_VERSION, &runaway),
            Some(SINGLE_HDR_LEN + MAX_SINGLE_PAYLOAD_LEN)
        );
    }

    /// frame_packet_len must never return a length past the end of the buffer,
    /// so `&buf[..n]` is always sliceable.
    #[test]
    fn test_frame_packet_len_never_exceeds_buffer() {
        for cmd in 0u8..=255 {
            if !is_known_command(cmd) {
                continue;
            }
            for len in 0..40usize {
                let buf = vec![cmd; len];
                if let Some(n) = frame_packet_len(cmd, &buf) {
                    assert!(
                        n <= buf.len(),
                        "cmd 0x{:02X} with {} bytes returned length {}",
                        cmd,
                        len,
                        n
                    );
                }
            }
        }
    }

    #[test]
    fn test_raw_profile_encoding_and_framing() {
        let p = RawProfile::meshtastic_longfast_us();
        assert_eq!(
            p.encode(),
            [0x2B, 11, 1, 1, 0x00, 0x0D, 0xD6, 0x7B, 17, 0, 16, 0]
        );
        let src = NodeAddress::new(1, 2, 3);
        let tx = build_raw_tx(&src, &p, &[9, 8, 7]).unwrap();
        assert_eq!(tx[0], CMD_RAW_TX);
        assert_eq!(tx.len(), 8 + RAW_PROFILE_LEN + 3);
        assert!(build_raw_tx(&src, &p, &[]).is_err());
        assert!(build_raw_tx(&src, &p, &vec![0; MAX_RAW_TX_LEN + 1]).is_err());
        let bad = RawProfile { sf: 13, ..p };
        assert!(build_raw_tx(&src, &bad, &[1]).is_err());
        let on = build_raw_rx_mode(&src, Some(&p), 0).unwrap();
        assert_eq!(on.len(), 23);
        assert_eq!(on[8], 1);
        let off = build_raw_rx_mode(&src, None, 0).unwrap();
        assert_eq!((off.len(), off[8]), (23, 0));
        assert!(firmware_supports_raw(Some("RadioDoge NV3FW12")));
        assert!(!firmware_supports_raw(Some("NV3FW11")));
        assert!(!firmware_supports_raw(None));
    }

    #[test]
    fn test_raw_rx_frame_is_length_framed() {
        let mut f = vec![
            CMD_RAW_RX, 0, 1, 2, 3, 0xFF, 0xFF, 0xFF, 0xFF, 0xA6, 0xFB, 3, 0xAA, 0xBB,
        ];
        assert_eq!(frame_packet_len(CMD_RAW_RX, &f), None, "waits for the tail");
        assert!(!is_unbounded_frame(CMD_RAW_RX, &f));
        f.push(0xCC);
        f.extend_from_slice(&[CMD_PING, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(frame_packet_len(CMD_RAW_RX, &f), Some(15));
        let r = parse_raw_rx(&f[8..15]).unwrap();
        assert_eq!((r.rssi, r.snr, r.data), (-90, -5, vec![0xAA, 0xBB, 0xCC]));
        assert!(parse_raw_rx(&[0, 0, 0, 5, 1]).is_none());
    }

    /// Every command the framing loops accept as a packet start must be known,
    /// and the two transports must agree on the set.
    #[test]
    fn test_is_known_command_covers_all_protocol_commands() {
        for cmd in [
            CMD_GET_NODE_ADDR,
            CMD_SET_NODE_ADDRS,
            CMD_PING,
            CMD_MESSAGE,
            CMD_BROADCAST,
            CMD_MULTIPART,
            CMD_DOGE_TX,
            CMD_REQUEST_BALANCE,
            CMD_GET_FIRMWARE_VERSION,
            CMD_SET_LORA_PARAMS,
            CMD_GET_SETTINGS,
            CMD_SET_GATEWAY,
            CMD_WIFI_TOGGLE,
            CMD_ADDR_CONFLICT,
            CMD_GET_BATTERY,
            CMD_GET_MAC,
            CMD_BLE_TOGGLE,
            CMD_RECEIVED_ACK,
            CMD_RECEIVED_PING,
            CMD_RECEIVED_ACK_SIGNAL,
            CMD_RAW_TX,
            CMD_RAW_RX_MODE,
            CMD_RAW_RX,
            CMD_DISCOVER,
        ] {
            assert!(
                is_known_command(cmd),
                "CMD 0x{:02X} must be recognised",
                cmd
            );
        }
        // Any command with a fixed reply length is by definition a real command.
        for cmd in 0u8..=255 {
            if exact_packet_len(cmd).is_some() {
                assert!(
                    is_known_command(cmd),
                    "CMD 0x{:02X} has a length but is unknown",
                    cmd
                );
            }
        }
        assert!(!is_known_command(0x99), "arbitrary bytes are not commands");
    }

    /// Multipart must refuse payloads it cannot encode instead of truncating them.
    #[test]
    fn test_multipart_rejects_oversized_payload() {
        let src = test_src();
        let dst = test_dst();

        let max_ok = vec![0xAA; MAX_MULTIPART_PAYLOAD_LEN];
        let parts = try_build_multipart_packets(&src, &dst, CMD_DOGE_TX, &max_ok)
            .expect("a payload at the limit must encode");
        assert_eq!(parts.len(), MAX_MULTIPART_PARTS as usize);
        // Reassembling the chunks must reproduce the original payload exactly.
        let rebuilt: Vec<u8> = parts
            .iter()
            .flat_map(|p| p[MULTIPART_HDR_LEN..].iter().copied())
            .collect();
        assert_eq!(rebuilt, max_ok, "no bytes may be lost across the split");
        // Every part agrees on the total and carries the same session id.
        let session = &parts[0][10..12];
        for (i, p) in parts.iter().enumerate() {
            assert_eq!(p[8] as usize, parts.len(), "part {} has the wrong total", i);
            assert_eq!(p[9] as usize, i, "part {} has the wrong index", i);
            assert_eq!(&p[10..12], session, "part {} has a different session id", i);
        }

        let too_big = vec![0xAA; MAX_MULTIPART_PAYLOAD_LEN + 1];
        assert!(
            try_build_multipart_packets(&src, &dst, CMD_DOGE_TX, &too_big).is_err(),
            "an unencodable payload must error, not be silently truncated"
        );
    }

    const NEW_FW: &str = "RadioDoge NV3FW11";
    const OLD_FW: &str = "RadioDoge NV3FW10";

    /// Firmware older than FW11 mis-frames multipart, so it is held to one
    /// packet; FW11 and newer get the full multipart ceiling.
    #[test]
    fn test_check_host_payload_fits() {
        // Old firmware: single packet only.
        assert!(check_host_payload_fits(0, Some(OLD_FW)).is_ok());
        assert!(check_host_payload_fits(MAX_SINGLE_PAYLOAD_LEN, Some(OLD_FW)).is_ok());
        let err = check_host_payload_fits(MAX_SINGLE_PAYLOAD_LEN + 1, Some(OLD_FW))
            .expect_err("oversized payloads must be rejected on old firmware");
        assert!(
            err.contains("193"),
            "the error should name the actual size: {}",
            err
        );
        assert!(
            err.contains("v0.4.2"),
            "the error should say what to flash: {}",
            err
        );

        // Unknown firmware is treated as old — guessing optimistically would
        // transmit a transaction no receiver could reconstruct.
        assert!(check_host_payload_fits(MAX_SINGLE_PAYLOAD_LEN + 1, None).is_err());

        // New firmware: a real signed transaction fits.
        assert!(check_host_payload_fits(MAX_SINGLE_PAYLOAD_LEN + 1, Some(NEW_FW)).is_ok());
        assert!(check_host_payload_fits(MAX_MULTIPART_PAYLOAD_LEN, Some(NEW_FW)).is_ok());
        let err = check_host_payload_fits(MAX_MULTIPART_PAYLOAD_LEN + 1, Some(NEW_FW))
            .expect_err("beyond the multipart ceiling is still an error");
        assert!(err.contains("multipart"), "{}", err);
    }

    #[test]
    fn test_firmware_build_number_parsing() {
        assert_eq!(firmware_build_number("RadioDoge NV3FW11"), Some(11));
        assert_eq!(firmware_build_number("NV3FW09"), Some(9));
        assert_eq!(firmware_build_number("NV2FW11"), Some(11));
        // The app strips the "RadioDoge " prefix before storing — still parses.
        assert_eq!(firmware_build_number("NV3FW123"), Some(123));
        assert_eq!(firmware_build_number("no version here"), None);
        assert_eq!(firmware_build_number("FW"), None);

        assert!(!firmware_supports_multipart(None));
        assert!(!firmware_supports_multipart(Some("RadioDoge NV3FW10")));
        assert!(firmware_supports_multipart(Some("RadioDoge NV3FW11")));
        assert!(firmware_supports_multipart(Some("RadioDoge NV3FW12")));

        assert_eq!(max_host_payload_len(None), MAX_SINGLE_PAYLOAD_LEN);
        assert_eq!(
            max_host_payload_len(Some(NEW_FW)),
            MAX_MULTIPART_PAYLOAD_LEN
        );
    }

    /// `build_tx_frames` is the single decision point for how a payload goes on
    /// the wire; every send path uses it, so its choices must be exact.
    #[test]
    fn test_build_tx_frames_chooses_single_or_multipart() {
        let (src, dst) = (test_src(), test_dst());

        // Small payload → exactly one single-packet frame, regardless of firmware.
        for fw in [None, Some(OLD_FW), Some(NEW_FW)] {
            let frames = build_tx_frames(&src, &dst, CMD_DOGE_TX, b"small", fw).unwrap();
            assert_eq!(frames.len(), 1);
            assert_eq!(frames[0][0], CMD_DOGE_TX);
            assert_eq!(
                frames[0][1], FLAG_STANDARD,
                "a single frame is not multipart"
            );
            assert_eq!(&frames[0][SINGLE_HDR_LEN..], b"small");
        }

        // Exactly at the single-packet limit — still one frame, no multipart.
        let at_limit = vec![0x5Au8; MAX_SINGLE_PAYLOAD_LEN];
        let frames = build_tx_frames(&src, &dst, CMD_DOGE_TX, &at_limit, Some(NEW_FW)).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].len(), SINGLE_HDR_LEN + MAX_SINGLE_PAYLOAD_LEN);

        // One byte over → multipart, and the sequence reassembles byte-exact.
        let over = vec![0xA5u8; MAX_SINGLE_PAYLOAD_LEN + 1];
        let frames = build_tx_frames(&src, &dst, CMD_DOGE_TX, &over, Some(NEW_FW)).unwrap();
        assert!(frames.len() > 1);
        let mut rx = MultipartReassembler::new();
        let mut out = None;
        for f in &frames {
            if let Some(d) = ingest_packet(f, 0, &mut rx, 0) {
                out = Some(d);
            }
        }
        assert_eq!(hex::decode(&out.unwrap().payload_hex).unwrap(), over);

        // Old firmware refuses the same payload rather than mis-framing it.
        assert!(build_tx_frames(&src, &dst, CMD_DOGE_TX, &over, Some(OLD_FW)).is_err());
    }

    /// Truncating an over-long message must not split a multi-byte character.
    #[test]
    fn test_build_message_truncates_on_char_boundary() {
        // 'é' is 2 bytes, so a naive cut at 192 would land mid-character.
        let text = "é".repeat(200);
        let pkt = build_message(&test_src(), &test_dst(), &text);
        let payload = &pkt[SINGLE_HDR_LEN..];
        assert!(payload.len() <= MAX_SINGLE_PAYLOAD_LEN);
        std::str::from_utf8(payload).expect("truncated payload must stay valid UTF-8");

        // ASCII text is unaffected and still fills the packet.
        let ascii = "a".repeat(200);
        let pkt = build_message(&test_src(), &test_dst(), &ascii);
        assert_eq!(pkt.len() - SINGLE_HDR_LEN, MAX_SINGLE_PAYLOAD_LEN);
    }

    /// The frequency field must survive a round trip. The old 2-byte encoding
    /// turned 915000 kHz into 63032 kHz by dropping the top 4 bits.
    #[test]
    fn test_set_lora_params_round_trip() {
        for freq_khz in [433_050u32, 470_000, 868_000, 915_000, 923_000] {
            let pkt = build_set_lora_params(&test_src(), 9, 1, 7, freq_khz, 17);
            assert_eq!(pkt[0], CMD_SET_LORA_PARAMS);
            let payload = &pkt[SINGLE_HDR_LEN..];
            assert_eq!(payload.len(), 8, "payload stays 8 bytes");

            let (sf, bw, cr, freq, power) = parse_set_lora_params(payload).expect("payload parses");
            assert_eq!(sf, 9);
            assert_eq!(bw, 1);
            assert_eq!(cr, 7);
            assert_eq!(power, 17);
            assert_eq!(
                freq, freq_khz,
                "frequency must round-trip exactly; the old 16-bit field could not hold {}",
                freq_khz
            );
        }

        // The specific regression: 915 MHz no longer truncates.
        let pkt = build_set_lora_params(&test_src(), 7, 0, 5, 915_000, 5);
        let (_, _, _, freq, _) = parse_set_lora_params(&pkt[SINGLE_HDR_LEN..]).unwrap();
        assert_eq!(freq, 915_000);
        assert_ne!(freq, 63_032, "this was the truncated value before v0.4.1");

        assert!(
            parse_set_lora_params(&[0u8; 7]).is_none(),
            "short payloads are rejected"
        );
    }

    /// Resync skips noise and never runs past a real packet start.
    #[test]
    fn test_resync_offset_skips_noise() {
        let pkt = build_ping(&test_src(), &test_dst());

        // No noise — nothing to skip.
        assert_eq!(resync_offset(&pkt), 0);

        // A buffer that is entirely noise is entirely discarded.
        let all_noise = vec![b'z'; 64];
        assert_eq!(resync_offset(&all_noise), all_noise.len());
        assert_eq!(resync_offset(&[]), 0);

        // Resync must never skip past a real packet start.
        for cmd in 0u8..=255 {
            if !is_known_command(cmd) {
                continue;
            }
            // 'x','y' cannot start a packet, so the packet begins at index 2.
            let buf = [b'x', b'y', cmd, 0x00];
            assert_eq!(
                resync_offset(&buf),
                2,
                "cmd 0x{:02X} should be found at index 2",
                cmd
            );
        }
    }

    /// A packet must never be rejected by the plausibility check, at any hop
    /// count, single or multipart. False negatives would drop real traffic;
    /// false positives only cost a discarded garbage packet.
    #[test]
    fn test_looks_like_packet_start_accepts_every_real_packet() {
        let (src, dst) = (test_src(), test_dst());
        for hops in 0..=15u8 {
            for base in [FLAG_STANDARD, FLAG_MULTIPART] {
                let mut pkt = build_doge_tx(&src, &dst, b"payload");
                pkt[1] = flags_with_hops(base, hops);
                assert!(
                    looks_like_packet_start(&pkt),
                    "a packet with base {:#04x} and {} hops must be recognised",
                    base,
                    hops
                );
                assert_eq!(resync_offset(&pkt), 0);
            }
        }
    }

    /// Resynchronisation is a heuristic: this protocol has no frame delimiter
    /// or checksum, and the command set overlaps printable ASCII (`0x20` is both
    /// CMD_GET_FIRMWARE_VERSION and the space character), so firmware log text
    /// can still produce a false packet start.
    ///
    /// Two things must hold. The flags check must cut the false starts down
    /// substantially, and — more importantly — a false start must never lose a
    /// real packet that follows: scanning onward always finds it.
    #[test]
    fn test_resync_recovers_from_false_starts_in_log_text() {
        let lines: [&[u8]; 4] = [
            b"[LoRa] Sending PING to 10.0.2\n",
            b"[GATEWAY] broadcast OK txid=abc123\n",
            b"[DEBUG] Packet type: 3, Is multipart: 0\n",
            b"Gateway mode restored: ON\n",
        ];

        // The flags check must reject strictly more noise than the command byte
        // alone, which is the point of the extra byte.
        let mut cmd_only = 0usize;
        let mut with_flags = 0usize;
        for line in lines {
            cmd_only += line.iter().filter(|&&b| is_known_command(b)).count();
            with_flags += (0..line.len())
                .filter(|&i| looks_like_packet_start(&line[i..]))
                .count();
        }
        assert!(
            with_flags < cmd_only,
            "the flags check should reduce false starts ({} -> {})",
            cmd_only,
            with_flags
        );

        // A real packet after log text is always reachable: repeatedly resyncing
        // and stepping past false starts converges on it, exactly as the framing
        // loop does when it discards a garbage packet and continues.
        let pkt = build_ping(&test_src(), &test_dst());
        for line in lines {
            let mut buf = line.to_vec();
            let pkt_at = buf.len();
            buf.extend_from_slice(&pkt);

            let mut pos = 0usize;
            let mut found = None;
            while pos < buf.len() {
                pos += resync_offset(&buf[pos..]);
                if pos >= buf.len() {
                    break;
                }
                if pos == pkt_at {
                    found = Some(pos);
                    break;
                }
                pos += 1; // false start — step past it and keep scanning
            }
            assert_eq!(
                found,
                Some(pkt_at),
                "the real packet after {:?} must still be found",
                String::from_utf8_lossy(line)
            );
        }
    }

    // ─── Multipart reassembly ────────────────────────────────────────────────

    fn multipart_for(payload: &[u8]) -> Vec<Vec<u8>> {
        try_build_multipart_packets(&test_src(), &test_dst(), CMD_DOGE_TX, payload)
            .expect("payload should encode")
    }

    #[test]
    fn test_reassembles_split_payload_in_order() {
        let payload: Vec<u8> = (0..500u32).map(|i| (i % 251) as u8).collect();
        let packets = multipart_for(&payload);
        assert!(packets.len() > 1, "payload should actually split");

        let mut rx = MultipartReassembler::new();
        let mut out = None;
        for (i, pkt) in packets.iter().enumerate() {
            let part = parse_multipart(pkt).expect("each frame parses");
            let done = rx.push(&part, 0);
            if i + 1 < packets.len() {
                assert!(done.is_none(), "must not complete before the last part");
            } else {
                out = done;
            }
        }
        let done = out.expect("final part completes the payload");
        assert_eq!(
            done.payload, payload,
            "reassembled payload must be byte-exact"
        );
        assert_eq!(done.command, CMD_DOGE_TX);
        assert_eq!(done.source, test_src());
        assert_eq!(done.destination, test_dst());
        assert_eq!(
            rx.pending_sessions(),
            0,
            "completed session must be released"
        );
    }

    #[test]
    fn test_reassembles_out_of_order_and_ignores_duplicates() {
        let payload = vec![0x5Au8; 600];
        let packets = multipart_for(&payload);
        assert!(packets.len() >= 3);

        let mut rx = MultipartReassembler::new();
        // Deliver last-to-first, and send every part twice.
        let mut out = None;
        for pkt in packets.iter().rev() {
            let part = parse_multipart(pkt).unwrap();
            if let Some(done) = rx.push(&part, 0) {
                out = Some(done);
            }
            // A duplicate must not double-count toward completion.
            if let Some(done) = rx.push(&part, 0) {
                out = Some(done);
            }
        }
        assert_eq!(out.expect("completes despite reordering").payload, payload);
    }

    /// A duplicate must never let a session look complete while parts are missing.
    #[test]
    fn test_duplicates_alone_never_complete_a_session() {
        let payload = vec![0x11u8; 600];
        let packets = multipart_for(&payload);
        let first = parse_multipart(&packets[0]).unwrap();

        let mut rx = MultipartReassembler::new();
        for _ in 0..50 {
            assert!(
                rx.push(&first, 0).is_none(),
                "resending one part must never complete a multi-part payload"
            );
        }
    }

    /// Two senders transmitting at once must not have their chunks interleaved.
    #[test]
    fn test_concurrent_sessions_stay_separate() {
        let a_payload = vec![0xAAu8; 400];
        let b_payload = vec![0xBBu8; 400];
        let src_b = NodeAddress::new(20, 5, 9);

        let a =
            try_build_multipart_packets(&test_src(), &test_dst(), CMD_DOGE_TX, &a_payload).unwrap();
        let b = try_build_multipart_packets(&src_b, &test_dst(), CMD_MESSAGE, &b_payload).unwrap();

        let mut rx = MultipartReassembler::new();
        let mut a_done = None;
        let mut b_done = None;
        // Interleave the two streams.
        for i in 0..a.len().max(b.len()) {
            if let Some(p) = a.get(i) {
                if let Some(d) = rx.push(&parse_multipart(p).unwrap(), 0) {
                    a_done = Some(d);
                }
            }
            if let Some(p) = b.get(i) {
                if let Some(d) = rx.push(&parse_multipart(p).unwrap(), 0) {
                    b_done = Some(d);
                }
            }
        }
        let a_done = a_done.expect("stream A completes");
        let b_done = b_done.expect("stream B completes");
        assert_eq!(a_done.payload, a_payload);
        assert_eq!(a_done.command, CMD_DOGE_TX);
        assert_eq!(b_done.payload, b_payload);
        assert_eq!(b_done.command, CMD_MESSAGE);
        assert_eq!(b_done.source, src_b);
    }

    #[test]
    fn test_stale_session_expires_and_does_not_corrupt_a_retry() {
        let payload = vec![0xC3u8; 600];
        let packets = multipart_for(&payload);

        let mut rx = MultipartReassembler::new();
        rx.push(&parse_multipart(&packets[0]).unwrap(), 0);
        assert_eq!(rx.pending_sessions(), 1);

        // Long after the timeout, the abandoned session is dropped.
        let later = MULTIPART_SESSION_TIMEOUT_SECS + 1;
        rx.push(&parse_multipart(&packets[1]).unwrap(), later);
        assert_eq!(
            rx.pending_sessions(),
            1,
            "the expired session was replaced, not added to"
        );

        // A clean retransmission of the whole sequence still assembles correctly.
        let mut out = None;
        for pkt in &packets {
            if let Some(d) = rx.push(&parse_multipart(pkt).unwrap(), later) {
                out = Some(d);
            }
        }
        assert_eq!(out.expect("retry completes").payload, payload);
    }

    /// A peer that opens sequences and never finishes them must not grow memory.
    #[test]
    fn test_session_table_is_bounded() {
        let payload = vec![0x77u8; 600];
        let mut rx = MultipartReassembler::new();

        for n in 0..(MAX_CONCURRENT_MULTIPART_SESSIONS * 4) {
            // A distinct source each time forces a distinct session key.
            let src = NodeAddress::new(30, (n / 256) as u8, (n % 256) as u8);
            let packets =
                try_build_multipart_packets(&src, &test_dst(), CMD_DOGE_TX, &payload).unwrap();
            rx.push(&parse_multipart(&packets[0]).unwrap(), 0);
            assert!(
                rx.pending_sessions() <= MAX_CONCURRENT_MULTIPART_SESSIONS,
                "session table must stay bounded, saw {}",
                rx.pending_sessions()
            );
        }
    }

    #[test]
    fn test_parse_multipart_rejects_malformed_frames() {
        let payload = vec![0x01u8; 400];
        let good = multipart_for(&payload);

        // A single (non-multipart) packet is not a multipart frame.
        assert!(parse_multipart(&build_ping(&test_src(), &test_dst())).is_none());
        // Too short to hold a 12-byte multipart header.
        assert!(parse_multipart(&good[0][..MULTIPART_HDR_LEN - 1]).is_none());

        // total_parts = 0 is structurally impossible.
        let mut zero = good[0].clone();
        zero[8] = 0;
        assert!(parse_multipart(&zero).is_none());

        // index >= total_parts would index past the session buffer.
        let mut oob = good[0].clone();
        oob[9] = oob[8];
        assert!(
            parse_multipart(&oob).is_none(),
            "out-of-range index must be rejected"
        );

        // total_parts beyond the protocol maximum.
        let mut huge = good[0].clone();
        huge[8] = MAX_MULTIPART_PARTS + 1;
        huge[9] = 0;
        assert!(parse_multipart(&huge).is_none());
    }

    /// A relayed multipart frame carries hops in the flags' upper nibble; that
    /// must not stop it being recognised as multipart.
    #[test]
    fn test_multipart_survives_relay_hops() {
        let payload = vec![0x42u8; 400];
        let packets = multipart_for(&payload);

        let mut rx = MultipartReassembler::new();
        let mut out = None;
        for pkt in &packets {
            let relayed = relay_packet(pkt).expect("multipart frames relay");
            assert!(
                is_multipart_flags(relayed[1]),
                "relay must preserve the multipart bit"
            );
            if let Some(d) = rx.push(&parse_multipart(&relayed).unwrap(), 0) {
                out = Some(d);
            }
        }
        let done = out.expect("relayed sequence still assembles");
        assert_eq!(done.payload, payload);
        assert_eq!(done.hops, 1, "hop count should survive reassembly");
    }

    /// ingest_packet is what both framing loops call: single packets pass
    /// straight through, multipart surfaces only once complete.
    #[test]
    fn test_ingest_packet_handles_both_shapes() {
        let mut rx = MultipartReassembler::new();

        // A single packet is returned immediately.
        let ping = build_ping(&test_src(), &test_dst());
        let got = ingest_packet(&ping, -70, &mut rx, 0).expect("single packet passes through");
        assert_eq!(got.command, CMD_PING);
        assert_eq!(got.rssi, -70);

        // A multipart sequence yields nothing until the last frame.
        let payload = vec![0x9Eu8; 400];
        let packets = multipart_for(&payload);
        for pkt in &packets[..packets.len() - 1] {
            assert!(ingest_packet(pkt, -70, &mut rx, 0).is_none());
        }
        let done = ingest_packet(packets.last().unwrap(), -70, &mut rx, 0)
            .expect("final frame completes the payload");
        assert_eq!(hex::decode(&done.payload_hex).unwrap(), payload);
        assert_eq!(done.command, CMD_DOGE_TX);
    }

    /// A signed transaction too large for one packet must survive the
    /// split → reassemble round trip intact, and be recognised as signed.
    #[test]
    #[cfg(feature = "native")]
    fn test_signed_tx_round_trips_through_multipart() {
        // A plausible signed-tx shape: version prefix plus body, over the limit.
        let mut tx = vec![0x01, 0x00, 0x00, 0x00];
        tx.extend((0..300u32).map(|i| (i % 256) as u8));
        assert!(tx.len() > MAX_SINGLE_PAYLOAD_LEN);
        assert!(crate::wallet::is_signed_tx_payload(&tx));

        let packets = multipart_for(&tx);
        let mut rx = MultipartReassembler::new();
        let mut out = None;
        for pkt in &packets {
            if let Some(d) = ingest_packet(pkt, 0, &mut rx, 0) {
                out = Some(d);
            }
        }
        let done = out.expect("transaction reassembles");
        let recovered = hex::decode(&done.payload_hex).unwrap();
        assert_eq!(
            recovered, tx,
            "a signed transaction must survive byte-exact"
        );
        assert!(
            crate::wallet::is_signed_tx_payload(&recovered),
            "the gateway must still recognise it as a signed transaction"
        );
    }

    /// Framing must size multipart frames by their 13-byte header and the chunk
    /// length it declares, not the 8-byte single-packet header.
    #[test]
    fn test_frame_packet_len_handles_multipart() {
        let payload = vec![0xEEu8; 400];
        let packets = multipart_for(&payload);
        let first = &packets[0];

        assert_eq!(
            frame_packet_len(first[0], first),
            Some(first.len()),
            "a complete multipart frame is consumed whole"
        );
        // Still arriving: every prefix short of the whole frame must wait.
        for n in 0..first.len() {
            assert_eq!(
                frame_packet_len(first[0], &first[..n]),
                None,
                "a {}-byte prefix of a {}-byte multipart frame must wait",
                n,
                first.len()
            );
        }
        // Back-to-back frames: the first must not swallow the second.
        let mut two = first.clone();
        two.extend_from_slice(&packets[1]);
        assert_eq!(frame_packet_len(two[0], &two), Some(first.len()));
    }

    /// The regression the chunk-length byte exists for.
    ///
    /// The final part of a sequence is almost always short. Without a declared
    /// length the framer assumed every chunk was full and consumed 187 payload
    /// bytes, eating whatever packet was queued behind it — for a gateway that
    /// is a `TX_ACK` swallowed by the transaction it acknowledges.
    #[test]
    fn test_short_final_multipart_part_does_not_swallow_the_next_packet() {
        // 200 bytes → part 0 is full (187), part 1 carries just 13.
        let payload: Vec<u8> = (0..200u32).map(|i| (i % 256) as u8).collect();
        let packets = multipart_for(&payload);
        assert_eq!(packets.len(), 2);
        let last = packets.last().unwrap();
        assert!(
            last.len() < MULTIPART_HDR_LEN + MULTIPART_CHUNK_LEN,
            "the final part must actually be short for this test to mean anything"
        );

        // The short final part, immediately followed by an unrelated packet.
        let ack = build_message(&test_dst(), &test_src(), "TX_ACK:deadbeef");
        let mut stream = last.clone();
        stream.extend_from_slice(&ack);

        let n = frame_packet_len(stream[0], &stream).expect("frame is complete");
        assert_eq!(
            n,
            last.len(),
            "the short part must end where the sender ended it"
        );

        // And the whole stream still decodes into both packets, in order.
        let mut rx = MultipartReassembler::new();
        let mut acc = packets[0].clone();
        acc.extend_from_slice(&stream);
        let mut decoded = Vec::new();
        while !acc.is_empty() {
            let len = match frame_packet_len(acc[0], &acc) {
                Some(l) => l,
                None => break,
            };
            if let Some(p) = ingest_packet(&acc[..len], 0, &mut rx, 0) {
                decoded.push(p);
            }
            acc.drain(..len);
        }
        assert_eq!(decoded.len(), 2, "the transaction and the ACK both survive");
        assert_eq!(hex::decode(&decoded[0].payload_hex).unwrap(), payload);
        assert_eq!(
            decoded[1].decoded.as_deref(),
            Some("✅ TX confirmed: txid=deadbeef")
        );
    }

    /// A frame whose declared chunk length is impossible must be rejected, not
    /// reassembled from bytes the sender never wrote.
    #[test]
    fn test_multipart_rejects_bad_declared_length() {
        let packets = multipart_for(&vec![0x33u8; 400]);

        // Declared longer than the protocol allows.
        let mut too_long = packets[0].clone();
        too_long[MULTIPART_LEN_OFFSET] = (MULTIPART_CHUNK_LEN + 1) as u8;
        assert!(parse_multipart(&too_long).is_none());

        // Declared longer than the bytes actually present.
        let mut truncated = packets[0].clone();
        truncated.truncate(MULTIPART_HDR_LEN + 10);
        assert!(parse_multipart(&truncated).is_none());

        // A zero-length chunk is structurally legal and must parse (the
        // reassembler simply contributes nothing for that part).
        let mut empty = packets[0][..MULTIPART_HDR_LEN].to_vec();
        empty[MULTIPART_LEN_OFFSET] = 0;
        let part = parse_multipart(&empty).expect("a zero-length chunk is well-formed");
        assert!(part.chunk.is_empty());
    }

    /// A gateway board emits a legacy 3-byte result code every time it relays a
    /// host MESSAGE, which is what a `TX_ACK` is. Framed as an 8-byte desktop
    /// packet it swallowed five bytes of whatever came next.
    #[test]
    fn test_legacy_result_code_is_framed_at_three_bytes() {
        let host_ack = [LEGACY_RESULT_CODE, 0x01, 0x06]; // {RESULT_CODE, 1, ACK}

        // Resynchronisation must accept it, or the bytes are dropped one at a
        // time and the framer lands mid-code.
        assert!(looks_like_packet_start(&host_ack));
        assert_eq!(resync_offset(&host_ack), 0);

        assert_eq!(frame_packet_len(LEGACY_RESULT_CODE, &host_ack), Some(3));
        assert_eq!(frame_packet_len(LEGACY_RESULT_CODE, &host_ack[..2]), None);

        // It carries no addresses, so it yields no packet — but the three bytes
        // are consumed and the packet behind it survives intact.
        let ack_msg = build_message(&test_dst(), &test_src(), "TX_ACK:c0ffee");
        let mut stream = host_ack.to_vec();
        stream.extend_from_slice(&ack_msg);

        let mut rx = MultipartReassembler::new();
        let mut decoded = Vec::new();
        while !stream.is_empty() {
            let skip = resync_offset(&stream);
            if skip > 0 {
                stream.drain(..skip);
                continue;
            }
            let len = match frame_packet_len(stream[0], &stream) {
                Some(l) => l,
                None => break,
            };
            if let Some(p) = ingest_packet(&stream[..len], 0, &mut rx, 0) {
                decoded.push(p);
            }
            stream.drain(..len);
        }
        assert_eq!(decoded.len(), 1, "only the MESSAGE is a packet");
        assert_eq!(
            decoded[0].decoded.as_deref(),
            Some("✅ TX confirmed: txid=c0ffee")
        );
    }

    /// Verify exact_packet_len returns the correct size for every fixed-length command
    /// and None for all variable-length commands.
    #[test]
    fn test_exact_packet_len_coverage() {
        // Fixed-length commands and their expected total byte counts
        let fixed = [
            (CMD_GET_NODE_ADDR, 8usize),
            (CMD_PING, 8),
            (CMD_SET_LORA_PARAMS, 8),
            (CMD_ADDR_CONFLICT, 8),
            (CMD_SET_NODE_ADDRS, 8),
            (CMD_SET_GATEWAY, 9),
            (CMD_WIFI_TOGGLE, 9),
            (CMD_BLE_TOGGLE, 9),
            (CMD_GET_SETTINGS, 13),
            (CMD_GET_BATTERY, 10),
            (CMD_GET_MAC, 14),
            (CMD_DISCOVER, 8),
        ];
        for (cmd, expected) in fixed {
            assert_eq!(
                exact_packet_len(cmd),
                Some(expected),
                "CMD 0x{:02X} should have fixed length {}",
                cmd,
                expected
            );
        }

        // Variable-length commands must return None
        let variable = [
            CMD_MESSAGE,
            CMD_BROADCAST,
            CMD_MULTIPART,
            CMD_DOGE_TX,
            CMD_REQUEST_BALANCE,
            CMD_GET_FIRMWARE_VERSION,
        ];
        for cmd in variable {
            assert_eq!(
                exact_packet_len(cmd),
                None,
                "CMD 0x{:02X} should be variable-length (None)",
                cmd
            );
        }
    }

    /// Verify that the null-terminator scan logic used for CMD_GET_FIRMWARE_VERSION
    /// correctly stops at the '\0' and does not consume bytes from a subsequent packet.
    #[test]
    fn test_firmware_version_null_terminator_scan() {
        let src = test_src();
        let ver_string = b"v1.2.3\0";

        // Manually build a CMD_GET_FIRMWARE_VERSION response followed by CMD_GET_SETTINGS
        let mut combined = vec![CMD_GET_FIRMWARE_VERSION, 0x00];
        combined.extend_from_slice(&[src.region, src.community, src.node]);
        combined.extend_from_slice(&[0xFF, 0xFF, 0xFF]); // broadcast dst
        combined.extend_from_slice(ver_string);
        // Append a CMD_GET_SETTINGS response immediately after
        combined.extend_from_slice(&build_get_settings(&src));

        // Simulate the null-terminator scan from the framing loop
        let after_hdr = &combined[SINGLE_HDR_LEN..];
        let payload_len = after_hdr
            .iter()
            .position(|&b| b == 0)
            .map(|i| i + 1)
            .unwrap_or_else(|| after_hdr.len().min(MAX_SINGLE_PAYLOAD_LEN));
        let packet_len = (SINGLE_HDR_LEN + payload_len).min(combined.len());

        let parsed = parse_incoming(&combined[..packet_len], 0)
            .expect("Should parse firmware version packet");

        assert_eq!(parsed.command, CMD_GET_FIRMWARE_VERSION);
        // Payload must be only "v1.2.3\0", not "v1.2.3\0" + GET_SETTINGS bytes
        let raw_payload = hex::decode(&parsed.payload_hex).expect("valid hex");
        assert_eq!(
            raw_payload, ver_string,
            "Firmware version payload must end at the null terminator"
        );
    }
}

#[cfg(test)]
mod unbounded_frame_tests {
    use super::*;

    #[test]
    fn message_is_unbounded_fixed_and_multipart_are_not() {
        let m = build_message(
            &NodeAddress::new(10, 0, 1),
            &NodeAddress::new(10, 0, 2),
            "much hello",
        );
        assert!(is_unbounded_frame(CMD_MESSAGE, &m));
        let p = build_ping(&NodeAddress::new(10, 0, 1), &NodeAddress::new(10, 0, 2));
        assert!(!is_unbounded_frame(CMD_PING, &p));
        let mp = try_build_multipart_packets(
            &NodeAddress::new(10, 0, 1),
            &NodeAddress::new(10, 0, 2),
            CMD_MESSAGE,
            &[b'x'; 400],
        )
        .unwrap();
        assert!(!is_unbounded_frame(CMD_MESSAGE, &mp[0]));
        assert!(!is_unbounded_frame(
            CMD_GET_FIRMWARE_VERSION,
            &build_get_firmware_version(&NodeAddress::new(10, 0, 1))
        ));
    }
}
