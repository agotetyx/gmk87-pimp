//! VIA Channel (usage page `0xFF60`) packets. See docs/protocol.md §6.
//!
//! Only the commands below can be built. Bootloader jump (`0x0B`), EEPROM reset (`0x0A`),
//! clear-all (`0x06`) and bulk keymap write (`0x13`, a single-key write on V0112) have no
//! constructor (ADR 0003).

/// VIA reports are 32 bytes of data; on the wire a leading report ID `0x00` is added.
pub const REPORT_LEN: usize = 32;
/// Largest keymap chunk one read can return (32-byte report minus a 4-byte header).
pub const MAX_KEYMAP_CHUNK: u8 = 28;

/// VIA protocol versions the GMK87 firmware lines report.
pub const PROTOCOL_V0104_LINE: u16 = 9;
pub const PROTOCOL_V0112_LINE: u16 = 11;

/// V0112 lighting lives on VIA custom channel 3.
pub const LIGHTING_CHANNEL: u8 = 3;

/// Value ids on [`LIGHTING_CHANNEL`] (read from a V0112 Keyboard by GMK87Control).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LightingValue {
    Brightness = 1,
    Effect = 2,
    Speed = 3,
    /// Two bytes: hue, saturation.
    Color = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    GetProtocolVersion = 0x01,
    SetKeycode = 0x05,
    CustomSet = 0x07,
    CustomGet = 0x08,
    CustomSave = 0x09,
    GetLayerCount = 0x11,
    GetKeymapBuffer = 0x12,
}

/// A request: 32 data bytes, command first. The HID layer prepends report ID `0x00`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub command: Command,
    pub data: [u8; REPORT_LEN],
}

fn request(command: Command, args: &[u8]) -> Request {
    let mut data = [0u8; REPORT_LEN];
    data[0] = command as u8;
    data[1..1 + args.len()].copy_from_slice(args);
    Request { command, data }
}

pub fn get_protocol_version() -> Request {
    request(Command::GetProtocolVersion, &[])
}

pub fn get_layer_count() -> Request {
    request(Command::GetLayerCount, &[])
}

/// Reads `size` (≤ 28) bytes of the keymap buffer at `offset`.
pub fn get_keymap_buffer(offset: u16, size: u8) -> Request {
    let [hi, lo] = offset.to_be_bytes();
    request(Command::GetKeymapBuffer, &[hi, lo, size.min(MAX_KEYMAP_CHUNK)])
}

/// WRITES one key on one Layer. The firmware persists it immediately.
pub fn set_keycode(layer: u8, row: u8, col: u8, keycode: u16) -> Request {
    let [hi, lo] = keycode.to_be_bytes();
    request(Command::SetKeycode, &[layer, row, col, hi, lo])
}

pub fn get_lighting(value: LightingValue) -> Request {
    request(Command::CustomGet, &[LIGHTING_CHANNEL, value as u8])
}

/// WRITES a lighting value; takes effect immediately. Call [`save_lighting`] to persist.
pub fn set_lighting(value: LightingValue, bytes: &[u8]) -> Request {
    let mut args = vec![LIGHTING_CHANNEL, value as u8];
    args.extend_from_slice(bytes);
    request(Command::CustomSet, &args)
}

/// An RGB colour as the hue and saturation VIA's colour value takes (both 0–255, QMK scale).
/// Brightness is a separate value, so the colour's own lightness is dropped.
pub fn hue_sat(rgb: [u8; 3]) -> [u8; 2] {
    let [r, g, b] = rgb.map(f32::from);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if max == 0.0 || delta == 0.0 {
        return [0, 0];
    }
    let degrees = if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let hue = (degrees / 360.0 * 256.0).round() as u32 % 256;
    [hue as u8, (delta / max * 255.0).round() as u8]
}

/// WRITES: persists the lighting channel.
pub fn save_lighting() -> Request {
    request(Command::CustomSave, &[LIGHTING_CHANNEL])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyError {
    TooShort,
    /// The firmware answered for a different command.
    Mismatch { expected: u8, got: u8 },
    /// The firmware's "unknown command" answer: `01 ?? 09`.
    Unsupported(u8),
}

impl std::fmt::Display for ReplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort => write!(f, "VIA reply too short"),
            Self::Mismatch { expected, got } => write!(f, "VIA reply for {got:#04x}, expected {expected:#04x}"),
            Self::Unsupported(c) => write!(f, "the Keyboard does not implement VIA command {c:#04x}"),
        }
    }
}

impl std::error::Error for ReplyError {}

/// Checks a reply (32 data bytes, report ID already stripped) against its request.
pub fn check_reply<'a>(req: &Request, reply: &'a [u8]) -> Result<&'a [u8], ReplyError> {
    if reply.len() < REPORT_LEN {
        return Err(ReplyError::TooShort);
    }
    let cmd = req.command as u8;
    if req.command != Command::GetProtocolVersion && reply[0] == 0x01 && reply[2] == 0x09 {
        return Err(ReplyError::Unsupported(cmd));
    }
    if reply[0] != cmd {
        return Err(ReplyError::Mismatch { expected: cmd, got: reply[0] });
    }
    Ok(reply)
}

/// Protocol version from a checked `GetProtocolVersion` reply.
pub fn parse_protocol_version(reply: &[u8]) -> u16 {
    u16::from_be_bytes([reply[1], reply[2]])
}

/// Layer count from a checked `GetLayerCount` reply.
pub fn parse_layer_count(reply: &[u8]) -> u8 {
    reply[1]
}

/// Keymap bytes from a checked `GetKeymapBuffer` reply, if it answers the requested offset.
pub fn parse_keymap_chunk(reply: &[u8], offset: u16, size: u8) -> Option<&[u8]> {
    let size = usize::from(size.min(MAX_KEYMAP_CHUNK));
    (u16::from_be_bytes([reply[1], reply[2]]) == offset).then(|| &reply[4..4 + size])
}

/// Value bytes from a checked `CustomGet` reply.
pub fn parse_custom_value(reply: &[u8], len: usize) -> &[u8] {
    &reply[3..3 + len]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_command_first() {
        assert_eq!(&get_protocol_version().data[..3], &[0x01, 0, 0]);
        assert_eq!(&get_keymap_buffer(0x0102, 40).data[..4], &[0x12, 0x01, 0x02, 28]);
        assert_eq!(&set_keycode(1, 7, 14, 0x5F10).data[..6], &[0x05, 1, 7, 14, 0x5F, 0x10]);
        assert_eq!(&set_lighting(LightingValue::Color, &[10, 255]).data[..5], &[0x07, 3, 4, 10, 255]);
        assert_eq!(&save_lighting().data[..2], &[0x09, 3]);
    }

    #[test]
    fn dangerous_commands_have_no_constructor() {
        // Command is a closed enum: listing every variant proves 0x06, 0x0A, 0x0B and 0x13 are absent.
        let all = [
            Command::GetProtocolVersion,
            Command::SetKeycode,
            Command::CustomSet,
            Command::CustomGet,
            Command::CustomSave,
            Command::GetLayerCount,
            Command::GetKeymapBuffer,
        ];
        for c in all {
            assert!(![0x06, 0x0A, 0x0B, 0x13].contains(&(c as u8)));
        }
    }

    #[test]
    fn reply_checks() {
        let req = get_layer_count();
        let mut ok = [0u8; 32];
        ok[0] = 0x11;
        ok[1] = 4;
        assert_eq!(check_reply(&req, &ok).unwrap()[1], 4);

        let mut unsupported = [0u8; 32];
        unsupported[0] = 0x01;
        unsupported[2] = 0x09;
        assert_eq!(check_reply(&req, &unsupported), Err(ReplyError::Unsupported(0x11)));

        let mut version = [0u8; 32];
        version[0] = 0x01;
        version[2] = 0x0B;
        let v = check_reply(&get_protocol_version(), &version).unwrap();
        assert_eq!(parse_protocol_version(v), 11);

        assert_eq!(check_reply(&req, &[0u8; 8]), Err(ReplyError::TooShort));
    }
}

#[cfg(test)]
mod hue_tests {
    use super::hue_sat;

    #[test]
    fn colours_map_to_qmk_hue_and_saturation() {
        assert_eq!(hue_sat([255, 0, 0]), [0, 255]);
        assert_eq!(hue_sat([0, 255, 0]), [85, 255]);
        assert_eq!(hue_sat([0, 0, 255]), [171, 255]);
        assert_eq!(hue_sat([255, 0, 255]), [213, 255]);
        assert_eq!(hue_sat([255, 255, 255]), [0, 0]);
        assert_eq!(hue_sat([0, 0, 0]), [0, 0]);
        assert_eq!(hue_sat([255, 128, 128]), [0, 127]);
    }
}
