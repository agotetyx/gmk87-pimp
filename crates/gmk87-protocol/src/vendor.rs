//! Vendor Channel (usage page `0xFF1C`) packets. See docs/protocol.md §3.
//!
//! Only commands on the allow-list can be represented. The blocked ones (`0x22` Boot Animation,
//! `0x24` Clock Face Assets, and every unknown code) have no `Command` variant, so they cannot be
//! built anywhere in the app (ADR 0003).

use std::fmt;

/// Size of every vendor output report, including the report ID.
pub const REPORT_LEN: usize = 64;
/// Report ID of the vendor output report.
pub const REPORT_ID: u8 = 0x04;
/// Largest payload one packet can carry.
pub const MAX_PAYLOAD: usize = 56;
/// Largest position the 24-bit field can address.
pub const MAX_POSITION: u32 = 0x00FF_FFFF;

/// The vendor commands the app is allowed to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Command {
    /// Begin a transaction.
    Begin = 0x01,
    /// Commit / end a transaction.
    Commit = 0x02,
    /// Staging step before a settings read.
    PrepareRead = 0x03,
    /// Read 4 bytes of the Settings Block.
    ReadSettings = 0x05,
    /// Write part of the Settings Block.
    WriteSettings = 0x06,
    /// Frame data for an Upload.
    FrameData = 0x21,
    /// Start an Upload (erases both Slots).
    StartUpload = 0x23,
}

/// A command code that is not on the allow-list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockedCommand(pub u8);

impl fmt::Display for BlockedCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "vendor command {:#04x} is not on the allow-list", self.0)
    }
}

impl std::error::Error for BlockedCommand {}

impl TryFrom<u8> for Command {
    type Error = BlockedCommand;

    fn try_from(code: u8) -> Result<Self, Self::Error> {
        Ok(match code {
            0x01 => Self::Begin,
            0x02 => Self::Commit,
            0x03 => Self::PrepareRead,
            0x05 => Self::ReadSettings,
            0x06 => Self::WriteSettings,
            0x21 => Self::FrameData,
            0x23 => Self::StartUpload,
            other => return Err(BlockedCommand(other)),
        })
    }
}

/// Why a packet could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PacketError {
    PayloadTooLong(usize),
    PositionTooLarge(u32),
}

impl fmt::Display for PacketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLong(n) => write!(f, "payload of {n} bytes exceeds {MAX_PAYLOAD}"),
            Self::PositionTooLarge(p) => write!(f, "position {p:#x} exceeds 24 bits"),
        }
    }
}

impl std::error::Error for PacketError {}

/// A finished 64-byte vendor report, ready to write to the HID device.
pub type Packet = [u8; REPORT_LEN];

/// Builds one vendor report: `[04][sum lo][sum hi][cmd][len][pos 24-bit LE][payload…]`.
pub fn packet(command: Command, payload: &[u8], position: u32) -> Result<Packet, PacketError> {
    if payload.len() > MAX_PAYLOAD {
        return Err(PacketError::PayloadTooLong(payload.len()));
    }
    if position > MAX_POSITION {
        return Err(PacketError::PositionTooLarge(position));
    }
    let mut buf = [0u8; REPORT_LEN];
    buf[0] = REPORT_ID;
    buf[3] = command as u8;
    buf[4] = payload.len() as u8;
    buf[5..8].copy_from_slice(&position.to_le_bytes()[..3]);
    buf[8..8 + payload.len()].copy_from_slice(payload);
    let sum = checksum(&buf);
    buf[1..3].copy_from_slice(&sum.to_le_bytes());
    Ok(buf)
}

/// 16-bit sum of bytes 3..63.
pub fn checksum(report: &[u8; REPORT_LEN]) -> u16 {
    report[3..].iter().fold(0u16, |acc, &b| acc.wrapping_add(u16::from(b)))
}

/// A reply from the Keyboard on the vendor interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reply {
    /// The command being answered (byte 3).
    pub command: u8,
    /// Bytes 4..8: data for reads, an echo of the request header otherwise.
    pub data: [u8; 4],
}

/// Error value in reply byte 7 ([exe] 0x480ba1 / 0x480bc0).
const ERROR_MARKERS: [u8; 2] = [0xFF, 0xFE];

impl Reply {
    /// Parses an input report. Replies are 8 bytes; longer reports are accepted and truncated.
    /// The report ID and checksum bytes (0..3) are ignored because macOS may rewrite them.
    pub fn parse(report: &[u8]) -> Option<Self> {
        if report.len() < 8 {
            return None;
        }
        Some(Self { command: report[3], data: [report[4], report[5], report[6], report[7]] })
    }

    /// Whether this reply answers `command`.
    pub fn answers(&self, command: Command) -> bool {
        self.command == command as u8
    }

    /// The vendor app treats `0xFF` / `0xFE` in byte 7 as failure for data transfers.
    /// Read replies can legitimately contain those values, so only check this for writes.
    pub fn is_error(&self) -> bool {
        matches!(self.command, 0x06 | 0x21) && ERROR_MARKERS.contains(&self.data[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_commands_cannot_be_built() {
        for code in [0x00, 0x04, 0x07, 0x10, 0x14, 0x22, 0x24, 0xAA, 0xFF] {
            assert_eq!(Command::try_from(code), Err(BlockedCommand(code)), "{code:#04x}");
        }
    }

    #[test]
    fn allow_list_round_trips() {
        for code in [0x01, 0x02, 0x03, 0x05, 0x06, 0x21, 0x23] {
            assert_eq!(Command::try_from(code).unwrap() as u8, code);
        }
    }

    #[test]
    fn begin_packet_layout() {
        let p = packet(Command::Begin, &[], 0).unwrap();
        assert_eq!(&p[..8], &[0x04, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
        assert!(p[8..].iter().all(|&b| b == 0));
    }

    #[test]
    fn position_is_24_bit_little_endian() {
        let p = packet(Command::FrameData, &[0xAB], 0x01_02_03).unwrap();
        assert_eq!(&p[4..9], &[1, 0x03, 0x02, 0x01, 0xAB]);
    }

    #[test]
    fn rejects_oversized_payload_and_position() {
        assert_eq!(packet(Command::FrameData, &[0; 57], 0), Err(PacketError::PayloadTooLong(57)));
        assert_eq!(packet(Command::FrameData, &[], 0x0100_0000), Err(PacketError::PositionTooLarge(0x0100_0000)));
    }

    #[test]
    fn short_replies_are_rejected() {
        assert_eq!(Reply::parse(&[4, 1, 0, 1]), None);
    }
}
