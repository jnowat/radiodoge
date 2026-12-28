//! App-format hop-to-hop relay with duplicate suppression (v0.3.114).
//!
//! A board that hears a desktop/app-format packet (`CMD_DOGE_TX`,
//! `CMD_REQUEST_BALANCE`, or any desktop multipart frame) that is **not**
//! addressed to it may retransmit it once, so a sender and a gateway no longer
//! need to be in direct LoRa range. This module is the host-side reference for
//! that rule; the Heltec firmware mirrors it (`MaybeQueueAppRelay` in
//! `heltec-firmware-v3.ino`) and both are pinned by the tests below.
//!
//! A relay is only safe with **both** guards in place, because either one alone
//! still lets a mesh storm through:
//!
//! - **Hop limit.** The relayed copy is byte-identical except that the hop count
//!   in the flags byte's upper nibble is incremented (see
//!   [`crate::radio::relay_packet_with_limit`]). A packet that already carries
//!   [`APP_RELAY_MAX_HOPS`] hops is dropped. The cap matches the firmware's
//!   `MAX_REBROADCAST_HOPS` (3), deliberately below the host-wide
//!   [`crate::radio::MAX_MESH_HOPS`] (8).
//! - **Dedup table.** Every relay candidate is hashed with 32-bit FNV-1a over the
//!   packet with the hop nibble cleared, so the copies of one packet that arrive
//!   over different paths (or at different hop counts) hash identically. A
//!   multipart frame is additionally keyed by `(source, session, part)`, so the
//!   parts of one payload are independent entries and each is relayed exactly
//!   once, in the order heard. Entries live for [`APP_RELAY_DEDUP_TTL_MS`]
//!   (2 minutes, the same window as the firmware's broadcast dedup).
//!
//! What is never relayed:
//!
//! - a packet addressed to this node (it is the destination; it delivers instead),
//! - a packet addressed to the broadcast address (every node already heard it),
//! - a packet whose source is this node (our own transmission echoed back),
//! - anything other than the app-format commands above (native firmware formats
//!   have their own rebroadcast path, and single-frame `MESSAGE` replies stay
//!   single-hop in this first cut).
//!
//! Until a three-board test (sender → relay → gateway) has passed on hardware,
//! production sends are still treated as single-hop.

use crate::radio::{
    hops_from_flags, is_multipart_flags, relay_packet_with_limit, CMD_DOGE_TX, CMD_MESSAGE,
    CMD_REQUEST_BALANCE, MULTIPART_HDR_LEN, MULTIPART_LEN_OFFSET, SINGLE_HDR_LEN,
};
use crate::types::NodeAddress;

/// Maximum hops an app-format packet may travel. Matches the firmware's
/// `MAX_REBROADCAST_HOPS` so the host and the boards agree on one cap.
pub const APP_RELAY_MAX_HOPS: u8 = 3;

/// How long a relayed packet is remembered, in milliseconds (2 minutes).
pub const APP_RELAY_DEDUP_TTL_MS: u64 = 120_000;

/// Entries the dedup table holds before evicting the oldest. Sized for one full
/// multipart transaction (up to 20 parts) plus a few single-frame packets; the
/// firmware uses the same figure.
pub const APP_RELAY_DEDUP_CAPACITY: usize = 32;

/// 32-bit FNV-1a, the same hash the firmware uses for broadcast dedup.
pub fn fnv1a32(bytes: &[u8]) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for &b in bytes {
        h ^= b as u32;
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// Dedup identity of one relay candidate.
///
/// `session` and `part` are `Some` only for multipart frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RelayKey {
    pub source: [u8; 3],
    pub session: Option<u16>,
    pub part: Option<u8>,
    /// FNV-1a of the packet with the hop nibble cleared.
    pub hash: u32,
}

/// The FNV-1a hash of a packet, ignoring the hop count. Copies of one packet
/// relayed along different paths therefore hash the same.
pub fn hop_invariant_hash(pkt: &[u8]) -> u32 {
    if pkt.len() < 2 {
        return fnv1a32(pkt);
    }
    let mut h: u32 = 2_166_136_261;
    for (i, &b) in pkt.iter().enumerate() {
        let b = if i == 1 { b & 0x0F } else { b };
        h ^= b as u32;
        h = h.wrapping_mul(16_777_619);
    }
    h
}

/// `true` for packets this relay path may carry: single-frame
/// `DOGE_TX` / `REQUEST_BALANCE`, and desktop multipart frames of those
/// commands or `MESSAGE`. Mirrors the firmware's `IsAppRelayCandidate`.
pub fn is_app_relay_candidate(pkt: &[u8]) -> bool {
    if pkt.len() < SINGLE_HDR_LEN {
        return false;
    }
    let cmd = pkt[0];
    let low = pkt[1] & 0x0F;
    if is_multipart_flags(pkt[1]) {
        if pkt.len() < MULTIPART_HDR_LEN {
            return false;
        }
        let chunk_len = pkt[MULTIPART_LEN_OFFSET] as usize;
        if pkt.len() < MULTIPART_HDR_LEN + chunk_len {
            return false;
        }
        return matches!(cmd, CMD_DOGE_TX | CMD_REQUEST_BALANCE | CMD_MESSAGE);
    }
    low == 0 && matches!(cmd, CMD_DOGE_TX | CMD_REQUEST_BALANCE)
}

/// The dedup key for a relay candidate, or `None` if it is not one.
pub fn relay_key(pkt: &[u8]) -> Option<RelayKey> {
    if !is_app_relay_candidate(pkt) {
        return None;
    }
    let source = [pkt[2], pkt[3], pkt[4]];
    let (session, part) = if is_multipart_flags(pkt[1]) {
        (Some(u16::from_be_bytes([pkt[10], pkt[11]])), Some(pkt[9]))
    } else {
        (None, None)
    };
    Some(RelayKey {
        source,
        session,
        part,
        hash: hop_invariant_hash(pkt),
    })
}

/// Time-windowed table of packets already relayed (or already heard).
#[derive(Debug, Clone)]
pub struct RelayDedup {
    entries: Vec<(RelayKey, u64)>,
    ttl_ms: u64,
    capacity: usize,
}

impl Default for RelayDedup {
    fn default() -> Self {
        Self::new(APP_RELAY_DEDUP_TTL_MS, APP_RELAY_DEDUP_CAPACITY)
    }
}

impl RelayDedup {
    pub fn new(ttl_ms: u64, capacity: usize) -> Self {
        Self {
            entries: Vec::new(),
            ttl_ms,
            capacity: capacity.max(1),
        }
    }

    /// Entries currently remembered (after the last expiry pass).
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn expire(&mut self, now_ms: u64) {
        let ttl = self.ttl_ms;
        self.entries
            .retain(|(_, seen)| now_ms.saturating_sub(*seen) < ttl);
    }

    /// Returns `true` if `key` was seen within the TTL. Otherwise records
    /// it (evicting the oldest entry when full) and returns `false`.
    pub fn check_and_record(&mut self, key: RelayKey, now_ms: u64) -> bool {
        self.expire(now_ms);
        if self.entries.iter().any(|(k, _)| *k == key) {
            return true;
        }
        if self.entries.len() >= self.capacity {
            if let Some(oldest) = self
                .entries
                .iter()
                .enumerate()
                .min_by_key(|(_, (_, seen))| *seen)
                .map(|(i, _)| i)
            {
                self.entries.remove(oldest);
            }
        }
        self.entries.push((key, now_ms));
        false
    }
}

/// What a relay does with one packet it heard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayDecision {
    /// Retransmit these bytes (hop count incremented).
    Relay(Vec<u8>),
    /// Not an app-format relay candidate.
    NotRelayable,
    /// Addressed to this node: deliver it, never relay it.
    AddressedToSelf,
    /// Addressed to the broadcast address: every node in range already heard it.
    Broadcast,
    /// Our own transmission heard back from another relay.
    OwnPacket,
    /// Already carries the maximum number of hops.
    HopLimit,
    /// Already relayed (or heard) within the dedup window.
    Duplicate,
}

/// Relay policy for one node: its address, hop cap, and dedup table.
#[derive(Debug, Clone)]
pub struct AppRelay {
    local: NodeAddress,
    max_hops: u8,
    dedup: RelayDedup,
}

impl AppRelay {
    pub fn new(local: NodeAddress) -> Self {
        Self {
            local,
            max_hops: APP_RELAY_MAX_HOPS,
            dedup: RelayDedup::default(),
        }
    }

    pub fn with_limits(local: NodeAddress, max_hops: u8, dedup: RelayDedup) -> Self {
        Self {
            local,
            max_hops,
            dedup,
        }
    }

    pub fn dedup(&self) -> &RelayDedup {
        &self.dedup
    }

    /// Decide whether to relay `pkt`, heard at `now_ms`.
    ///
    /// Checks run in the order the firmware applies them: candidate, own echo,
    /// destination, broadcast, hop cap, then dedup. A packet dropped for the hop
    /// cap is still recorded, so later copies of it are suppressed as duplicates.
    pub fn decide(&mut self, pkt: &[u8], now_ms: u64) -> RelayDecision {
        let Some(key) = relay_key(pkt) else {
            return RelayDecision::NotRelayable;
        };
        let local = [self.local.region, self.local.community, self.local.node];
        if key.source == local {
            return RelayDecision::OwnPacket;
        }
        let dst = [pkt[5], pkt[6], pkt[7]];
        if dst == local {
            return RelayDecision::AddressedToSelf;
        }
        if dst == [0xFF, 0xFF, 0xFF] {
            return RelayDecision::Broadcast;
        }
        let duplicate = self.dedup.check_and_record(key, now_ms);
        if hops_from_flags(pkt[1]) >= self.max_hops {
            return RelayDecision::HopLimit;
        }
        if duplicate {
            return RelayDecision::Duplicate;
        }
        match relay_packet_with_limit(pkt, self.max_hops) {
            Some(bytes) => RelayDecision::Relay(bytes),
            None => RelayDecision::HopLimit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radio::{
        build_doge_tx, build_request_balance_to, flags_with_hops, parse_multipart,
        try_build_multipart_packets, MultipartReassembler, FLAG_MULTIPART,
    };

    fn sender() -> NodeAddress {
        NodeAddress::new(10, 0, 2)
    }
    fn relay_node() -> NodeAddress {
        NodeAddress::new(10, 0, 3)
    }
    fn gateway() -> NodeAddress {
        NodeAddress::new(10, 0, 1)
    }
    fn relay() -> AppRelay {
        AppRelay::new(relay_node())
    }
    fn tx() -> Vec<u8> {
        build_doge_tx(&sender(), &gateway(), &[0xAB; 64])
    }

    #[test]
    fn fnv1a_matches_reference_vectors() {
        assert_eq!(fnv1a32(b""), 0x811C_9DC5);
        assert_eq!(fnv1a32(b"a"), 0xE40C_292C);
        assert_eq!(fnv1a32(b"foobar"), 0xBF9C_F968);
    }

    #[test]
    fn relays_doge_tx_not_addressed_to_self_with_hop_incremented() {
        let pkt = tx();
        let RelayDecision::Relay(out) = relay().decide(&pkt, 0) else {
            panic!("a DOGE_TX for another node must be relayed");
        };
        assert_eq!(hops_from_flags(out[1]), 1);
        assert_eq!(out[0], pkt[0]);
        assert_eq!(out[2..], pkt[2..], "only the hop nibble may change");
    }

    #[test]
    fn relays_balance_request() {
        let pkt = build_request_balance_to(&sender(), &gateway(), "DTestAddressNotReal");
        assert!(matches!(relay().decide(&pkt, 0), RelayDecision::Relay(_)));
    }

    #[test]
    fn never_relays_packet_addressed_to_self() {
        let pkt = build_doge_tx(&sender(), &relay_node(), &[1, 2, 3]);
        assert_eq!(relay().decide(&pkt, 0), RelayDecision::AddressedToSelf);
    }

    #[test]
    fn never_relays_broadcast_or_own_echo() {
        let bc = build_doge_tx(&sender(), &NodeAddress::broadcast(), &[1, 2, 3]);
        assert_eq!(relay().decide(&bc, 0), RelayDecision::Broadcast);
        let mut own = build_doge_tx(&relay_node(), &gateway(), &[1, 2, 3]);
        own[1] = flags_with_hops(own[1], 1);
        assert_eq!(relay().decide(&own, 0), RelayDecision::OwnPacket);
    }

    #[test]
    fn ignores_non_app_commands() {
        let mut ping = build_doge_tx(&sender(), &gateway(), &[1]);
        ping[0] = crate::radio::CMD_PING;
        assert_eq!(relay().decide(&ping, 0), RelayDecision::NotRelayable);
        // Single-frame MESSAGE replies stay single-hop in this cut.
        let mut msg = build_doge_tx(&sender(), &gateway(), b"TX_ACK:00");
        msg[0] = CMD_MESSAGE;
        assert_eq!(relay().decide(&msg, 0), RelayDecision::NotRelayable);
        assert_eq!(
            relay().decide(&[0x10, 0, 1], 0),
            RelayDecision::NotRelayable
        );
    }

    #[test]
    fn hop_limit_caps_relaying_at_three() {
        let mut r = relay();
        let mut pkt = tx();
        pkt[1] = flags_with_hops(pkt[1], APP_RELAY_MAX_HOPS - 1);
        let RelayDecision::Relay(out) = r.decide(&pkt, 0) else {
            panic!("hop 2 must still be relayed");
        };
        assert_eq!(hops_from_flags(out[1]), APP_RELAY_MAX_HOPS);

        let mut capped = build_doge_tx(&sender(), &gateway(), &[0xCD; 10]);
        capped[1] = flags_with_hops(capped[1], APP_RELAY_MAX_HOPS);
        assert_eq!(r.decide(&capped, 0), RelayDecision::HopLimit);
    }

    #[test]
    fn suppresses_duplicates_including_copies_at_other_hop_counts() {
        let mut r = relay();
        let pkt = tx();
        assert!(matches!(r.decide(&pkt, 0), RelayDecision::Relay(_)));
        assert_eq!(r.decide(&pkt, 10), RelayDecision::Duplicate);
        // The same packet heard via another relay (one more hop) is still a duplicate.
        let mut via_other = pkt.clone();
        via_other[1] = flags_with_hops(via_other[1], 1);
        assert_eq!(r.decide(&via_other, 20), RelayDecision::Duplicate);
        // A different payload from the same sender is not.
        let other = build_doge_tx(&sender(), &gateway(), &[0x01; 64]);
        assert!(matches!(r.decide(&other, 30), RelayDecision::Relay(_)));
    }

    #[test]
    fn dedup_entries_expire_after_ttl() {
        let mut r = relay();
        let pkt = tx();
        assert!(matches!(r.decide(&pkt, 1_000), RelayDecision::Relay(_)));
        assert_eq!(
            r.decide(&pkt, 1_000 + APP_RELAY_DEDUP_TTL_MS - 1),
            RelayDecision::Duplicate
        );
        assert!(matches!(
            r.decide(&pkt, 1_000 + APP_RELAY_DEDUP_TTL_MS),
            RelayDecision::Relay(_)
        ));
    }

    #[test]
    fn dedup_table_evicts_oldest_when_full() {
        let mut d = RelayDedup::new(APP_RELAY_DEDUP_TTL_MS, 2);
        let k = |h| RelayKey {
            source: [1, 2, 3],
            session: None,
            part: None,
            hash: h,
        };
        assert!(!d.check_and_record(k(1), 0));
        assert!(!d.check_and_record(k(2), 1));
        assert!(!d.check_and_record(k(3), 2));
        assert_eq!(d.len(), 2);
        assert!(!d.check_and_record(k(1), 3), "oldest entry was evicted");
        assert!(d.check_and_record(k(3), 4));
    }

    #[test]
    fn multipart_parts_relay_once_each_in_order_and_reassemble() {
        let payload: Vec<u8> = (0..700u32).map(|i| (i % 251) as u8).collect();
        let parts = try_build_multipart_packets(&sender(), &gateway(), CMD_DOGE_TX, &payload)
            .expect("payload encodes");
        assert!(parts.len() >= 3);
        let mut r = relay();
        let mut relayed = Vec::new();
        for p in &parts {
            assert!(is_multipart_flags(p[1]) && p[1] & 0x0F == FLAG_MULTIPART);
            match r.decide(p, 5) {
                RelayDecision::Relay(out) => relayed.push(out),
                other => panic!("each part must relay once, got {other:?}"),
            }
            // A second copy of the same part (direct + via another relay) is dropped.
            assert_eq!(r.decide(p, 6), RelayDecision::Duplicate);
        }
        assert_eq!(relayed.len(), parts.len());
        for (i, out) in relayed.iter().enumerate() {
            let part = parse_multipart(out).expect("relayed part parses");
            assert_eq!(part.index as usize, i, "relay preserves part order");
            assert_eq!(part.hops, 1);
        }
        let mut rx = MultipartReassembler::new();
        let mut done = None;
        for out in &relayed {
            done = rx.push(&parse_multipart(out).unwrap(), 0).or(done);
        }
        let done = done.expect("relayed parts reassemble");
        assert_eq!(done.payload, payload);
        assert_eq!(
            done.source,
            sender(),
            "the original source survives the relay"
        );
        assert_eq!(done.hops, 1);
    }

    #[test]
    fn multipart_keys_are_per_source_session_and_part() {
        let payload = vec![0x77u8; 400];
        let a = try_build_multipart_packets(&sender(), &gateway(), CMD_DOGE_TX, &payload).unwrap();
        let ka = relay_key(&a[0]).unwrap();
        let kb = relay_key(&a[1]).unwrap();
        assert_eq!(ka.source, [10, 0, 2]);
        assert_eq!(ka.session, kb.session);
        assert_eq!(ka.part, Some(0));
        assert_eq!(kb.part, Some(1));
        assert_ne!(ka, kb);
        let mut hopped = a[0].clone();
        hopped[1] = flags_with_hops(hopped[1], 2);
        assert_eq!(
            relay_key(&hopped),
            Some(ka),
            "hop count is not part of the key"
        );
    }

    #[test]
    fn truncated_multipart_frame_is_not_relayed() {
        let payload = vec![0x11u8; 400];
        let parts =
            try_build_multipart_packets(&sender(), &gateway(), CMD_DOGE_TX, &payload).unwrap();
        let cut = &parts[0][..parts[0].len() - 1];
        assert_eq!(relay().decide(cut, 0), RelayDecision::NotRelayable);
    }

    #[test]
    fn three_hop_chain_reaches_cap_then_stops() {
        // sender -> r1 -> r2 -> r3 -> (r4 drops)
        let mut pkt = tx();
        for (i, node) in [3u8, 4, 5].into_iter().enumerate() {
            let mut r = AppRelay::new(NodeAddress::new(10, 0, node));
            match r.decide(&pkt, 0) {
                RelayDecision::Relay(out) => pkt = out,
                other => panic!("hop {} should relay, got {other:?}", i + 1),
            }
        }
        assert_eq!(hops_from_flags(pkt[1]), 3);
        let mut r4 = AppRelay::new(NodeAddress::new(10, 0, 6));
        assert_eq!(r4.decide(&pkt, 0), RelayDecision::HopLimit);
    }
}
