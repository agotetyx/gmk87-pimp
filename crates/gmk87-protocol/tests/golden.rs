//! Golden tests: our packets must match what the vendor app sent, byte for byte.

mod common;

use common::{load, outs, Dir, ALL};
use gmk87_protocol::settings::SettingsBlock;
use gmk87_protocol::vendor::{self, Command, Reply};
use gmk87_protocol::{frames, sequence};

/// The parts of a vendor packet the firmware acts on: command, length, position and payload.
/// The vendor app leaves stale buffer bytes after the payload (and its checksum covers them),
/// so bytes past the stated length are not compared.
fn meaningful(p: &[u8]) -> Vec<u8> {
    let len = p[4] as usize;
    p[3..8 + len].to_vec()
}

fn checksum_is_valid(p: &[u8]) -> bool {
    let sum = p[3..].iter().fold(0u16, |a, &b| a.wrapping_add(u16::from(b)));
    sum.to_le_bytes() == [p[1], p[2]] && p[0] == 0x04
}

fn assert_same(ours: &[Vec<u8>], captured: &[Vec<u8>]) {
    assert_eq!(ours.len(), captured.len(), "packet count");
    for (i, (o, c)) in ours.iter().zip(captured).enumerate() {
        assert_eq!(meaningful(o), meaningful(c), "packet {i}");
        assert!(checksum_is_valid(o), "our packet {i} has a bad checksum");
        assert!(o[8 + o[4] as usize..].iter().all(|&b| b == 0), "our packet {i} is not zero-padded");
    }
}

#[test]
fn every_captured_packet_rebuilds_identically() {
    let mut checked = 0;
    for name in ALL {
        for p in outs(name) {
            let cmd = Command::try_from(p.cmd()).unwrap_or_else(|_| panic!("{name}: cmd {:#04x} not allowed", p.cmd()));
            let built = vendor::packet(cmd, p.payload(), p.pos()).unwrap();
            assert!(checksum_is_valid(&p.bytes), "{name}: captured checksum invalid");
            assert_eq!(meaningful(&built), meaningful(&p.bytes), "{name}: cmd {:#04x} pos {}", p.cmd(), p.pos());
            assert!(checksum_is_valid(&built));
            checked += 1;
        }
    }
    assert!(checked > 4000, "only {checked} packets checked");
}

#[test]
fn every_captured_reply_parses_and_echoes_its_command() {
    for name in ALL {
        let packets = load(name);
        for pair in packets.chunks(2) {
            let [out, reply] = pair else { panic!("{name}: unpaired packet") };
            assert_eq!(out.dir, Dir::Out);
            assert_eq!(reply.dir, Dir::In);
            let parsed = Reply::parse(&reply.bytes).unwrap();
            assert_eq!(parsed.command, out.cmd(), "{name}");
            assert!(!parsed.is_error(), "{name}: unexpected error reply");
        }
    }
}

/// Settings Block bytes, assembled from the `0x05` replies in a capture.
fn settings_from_capture(name: &str) -> SettingsBlock {
    let packets = load(name);
    let mut raw = Vec::new();
    for pair in packets.chunks(2) {
        if pair[0].cmd() == 0x05 && pair[0].len() == 4 {
            raw.extend_from_slice(&Reply::parse(&pair[1].bytes).unwrap().data);
        }
        if raw.len() == 48 {
            break;
        }
    }
    SettingsBlock::from_bytes(&raw).unwrap()
}

#[test]
fn read_sequence_matches_capture() {
    let captured: Vec<_> = outs("timeSync").into_iter().take(25).map(|p| p.bytes).collect();
    let ours: Vec<_> = sequence::read_settings(48).into_iter().map(|s| s.packet.to_vec()).collect();
    assert_same(&ours, &captured);
}

#[test]
fn clock_sync_reproduces_vendor_write_exactly() {
    // The vendor app wrote 2025-10-28 14:24:57 (a Tuesday) after this read.
    let mut block = settings_from_capture("timeSync");
    block.set_clock(gmk87_protocol::settings::ClockTime { year: 2025, month: 10, day: 28, weekday: 2, hour: 14, minute: 24, second: 57 });

    let captured: Vec<_> = outs("timeSync").into_iter().skip(25).map(|p| p.bytes).collect();
    let ours: Vec<_> = sequence::write_settings(&block).into_iter().map(|s| s.packet.to_vec()).collect();
    assert_same(&ours, &captured);
}

#[test]
fn upload_matches_vendor_capture() {
    let captured = outs("gmk87sniffed");

    // Settings and frame data exactly as the vendor app sent them.
    let config = &captured[2];
    assert_eq!(config.cmd(), 0x06);
    let block = SettingsBlock::from_bytes(config.payload()).unwrap();
    let stream: Vec<u8> = captured.iter().filter(|p| p.cmd() == 0x21).flat_map(|p| p.payload().to_vec()).collect();
    assert_eq!(stream.len(), 2 * frames::FRAME_BYTES);
    let slot1 = vec![stream[..frames::FRAME_BYTES].to_vec()];
    let slot2 = vec![stream[frames::FRAME_BYTES..].to_vec()];

    let ours: Vec<_> = sequence::upload(&block, &slot1, &slot2).unwrap().into_iter().map(|s| s.packet.to_vec()).collect();
    let captured: Vec<_> = captured.into_iter().map(|p| p.bytes).collect();
    assert_same(&ours, &captured);
}

/// The captured Upload is two solid-colour Frames. Each fills exactly the first 64 800 bytes
/// (240×135 RGB565); the vendor app fills the rest of the 64 KiB with leftover memory, which the
/// Keyboard ignores, so our zero padding is equivalent.
#[test]
fn captured_frames_are_240x135_solid_with_junk_padding() {
    let stream: Vec<u8> = outs("gmk87sniffed").iter().filter(|p| p.cmd() == 0x21).flat_map(|p| p.payload().to_vec()).collect();
    for frame in stream.chunks(frames::FRAME_BYTES) {
        let pixels = &frame[..frames::PIXEL_BYTES];
        assert!(pixels.chunks(2).all(|px| px == &pixels[..2]), "image area is one colour");
        assert!(frame[frames::PIXEL_BYTES..].iter().any(|&b| b != 0), "padding is not zeroed by the vendor app");
    }
}
