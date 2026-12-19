//! Recognising the Keyboard and deciding what the app may do with it (ADR 0003).

pub const VENDOR_ID: u16 = 0x320F;
pub const PRODUCT_ID_CABLE: u16 = 0x5055;
pub const PRODUCT_ID_RECEIVER: u16 = 0x5088;
/// The cable product string. The IDs above are shared by other brands' boards.
pub const PRODUCT_NAME: &str = "ZUOYA GMK87";
/// Over Bluetooth (LE) the Keyboard uses other IDs and names itself "ZUOYA GMK87-<n>".
pub const BLUETOOTH_VENDOR_ID: u16 = 0x245A;
pub const BLUETOOTH_PRODUCT_ID: u16 = 0x8276;

pub const USAGE_PAGE_VENDOR: u16 = 0xFF1C;
pub const USAGE_VENDOR: u16 = 0x92;
pub const USAGE_PAGE_VIA: u16 = 0xFF60;
pub const USAGE_VIA: u16 = 0x61;
/// Firmware updater. Never opened, not even to read.
pub const USAGE_PAGE_FIRMWARE_UPDATE: u16 = 0xFFEF;

/// What a HID device is, as far as the app is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    /// The Keyboard over its cable: settings can be read and written.
    Cable,
    /// The 2.4 GHz Receiver: the app opens only its VIA interface (ADR 0003).
    Receiver,
    /// Bluetooth, with the number from its name ("ZUOYA GMK87-1" → 1). Never opened: it offers
    /// neither VIA nor the vendor channel (protocol.md §7c).
    Bluetooth(u8),
}

/// Classifies a HID device from its USB descriptor. `None` means "not ours, ignore it".
pub fn classify(vendor_id: u16, product_id: u16, product: Option<&str>) -> Option<Connection> {
    if (vendor_id, product_id) == (BLUETOOTH_VENDOR_ID, BLUETOOTH_PRODUCT_ID) {
        let n = product?.trim().strip_prefix(PRODUCT_NAME)?.strip_prefix('-')?.parse().ok()?;
        return Some(Connection::Bluetooth(n));
    }
    if vendor_id != VENDOR_ID {
        return None;
    }
    match product_id {
        PRODUCT_ID_CABLE if product.map(str::trim) == Some(PRODUCT_NAME) => Some(Connection::Cable),
        PRODUCT_ID_RECEIVER => Some(Connection::Receiver),
        _ => None,
    }
}

/// Whether an interface may be opened at all.
pub fn may_open(usage_page: u16, usage: u16) -> bool {
    matches!((usage_page, usage), (USAGE_PAGE_VENDOR, USAGE_VENDOR) | (USAGE_PAGE_VIA, USAGE_VIA))
}

/// Firmware line, from the USB `bcdDevice` and the VIA protocol version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirmwareLine {
    /// V0112: 64-byte Settings Block, VIA protocol 11, modern keycodes.
    V0112,
    /// V0104 / V0105: 48-byte Settings Block, VIA protocol 9, legacy keycodes.
    V0104,
}

/// What the app may do with a connected Keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    ReadWrite(FirmwareLine),
    /// Unknown firmware: show its state, change nothing.
    ReadOnly,
}

/// VIA protocol a V0112 Keyboard reports when its Settings Block selector (byte `0x31`) was
/// erased by a 48-byte write. The firmware reports the selector as its protocol version.
pub const DAMAGED_SELECTOR_PROTOCOL: u16 = 0x00FF;

/// Decides access. Writes are only allowed when the firmware version and the VIA protocol agree
/// on a line we support, or when a V0112 Keyboard shows the known damaged-selector state, which
/// the next full Settings Block write repairs.
pub fn access(bcd_device: u16, via_protocol: Option<u16>) -> Access {
    use crate::via::{PROTOCOL_V0104_LINE, PROTOCOL_V0112_LINE};
    match (bcd_device, via_protocol) {
        (0x0112, Some(PROTOCOL_V0112_LINE | DAMAGED_SELECTOR_PROTOCOL)) => Access::ReadWrite(FirmwareLine::V0112),
        (0x0104 | 0x0105, Some(PROTOCOL_V0104_LINE)) => Access::ReadWrite(FirmwareLine::V0104),
        _ => Access::ReadOnly,
    }
}

/// Whether a V0112 Keyboard needs its VIA selector repaired (it then reports protocol 255 and
/// the knob does not work in VIA).
pub fn needs_selector_repair(via_protocol: Option<u16>, block: &crate::settings::SettingsBlock) -> bool {
    via_protocol == Some(DAMAGED_SELECTOR_PROTOCOL)
        || block.via_protocol().is_some_and(|v| v != crate::settings::VIA_PROTOCOL_V2 && v != crate::settings::VIA_PROTOCOL_V3)
}

impl FirmwareLine {
    /// Settings Block length on this line.
    pub fn settings_len(self) -> usize {
        match self {
            Self::V0112 => crate::settings::LONG_LEN,
            Self::V0104 => crate::settings::SHORT_LEN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_the_product_name_on_cable() {
        assert_eq!(classify(0x320F, 0x5055, Some("ZUOYA GMK87")), Some(Connection::Cable));
        assert_eq!(classify(0x320F, 0x5055, Some("Kreo Hive")), None, "same IDs, other brand");
        assert_eq!(classify(0x320F, 0x5055, None), None);
        assert_eq!(classify(0x320F, 0x5088, Some("Wireless Gaming Keyboard")), Some(Connection::Receiver));
        assert_eq!(classify(0x245A, 0x8276, Some("ZUOYA GMK87-1")), Some(Connection::Bluetooth(1)));
        assert_eq!(classify(0x245A, 0x8276, Some("ZUOYA GMK87-3")), Some(Connection::Bluetooth(3)));
        assert_eq!(classify(0x245A, 0x8276, Some("Other Keyboard")), None);
        assert_eq!(classify(0x1234, 0x5055, Some("ZUOYA GMK87")), None);
    }

    #[test]
    fn firmware_updater_is_never_opened() {
        assert!(!may_open(USAGE_PAGE_FIRMWARE_UPDATE, 0));
        assert!(may_open(USAGE_PAGE_VENDOR, USAGE_VENDOR));
        assert!(may_open(USAGE_PAGE_VIA, USAGE_VIA));
        assert!(!may_open(0x01, 0x06), "the typing interface");
    }

    #[test]
    fn access_needs_matching_version_and_protocol() {
        assert_eq!(access(0x0112, Some(11)), Access::ReadWrite(FirmwareLine::V0112));
        assert_eq!(access(0x0104, Some(9)), Access::ReadWrite(FirmwareLine::V0104));
        assert_eq!(access(0x0112, Some(9)), Access::ReadOnly, "disagreeing signals");
        assert_eq!(access(0x0112, None), Access::ReadOnly);
        assert_eq!(access(0x0200, Some(11)), Access::ReadOnly, "unknown version");
    }

    #[test]
    fn damaged_selector_on_v0112_is_writable_and_flagged() {
        // Observed on the owner's Keyboard at Gate A, 2026-12-06.
        assert_eq!(access(0x0112, Some(0xFF)), Access::ReadWrite(FirmwareLine::V0112));
        assert_eq!(access(0x0104, Some(0xFF)), Access::ReadOnly);
        let mut raw = vec![0xFF; 64];
        raw[..48].fill(0);
        let block = crate::settings::SettingsBlock::from_bytes(&raw).unwrap();
        assert!(needs_selector_repair(Some(0xFF), &block));
        raw[0x31] = 11;
        let block = crate::settings::SettingsBlock::from_bytes(&raw).unwrap();
        assert!(!needs_selector_repair(Some(11), &block));
    }
}
