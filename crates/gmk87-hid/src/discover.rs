//! Finds the Keyboard by listing HID devices. Listing sends nothing to any device.

use gmk87_protocol::device::{self, Connection};

/// One HID interface of the Keyboard (or Receiver).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    /// Platform path used to open it. Only set for interfaces the app may open.
    pub path: Option<String>,
}

/// A Keyboard or Receiver found on the USB bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyboardFound {
    pub connection: Connection,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub vendor_id: u16,
    pub product_id: u16,
    /// USB `bcdDevice`: the firmware version, e.g. `0x0112` for V0112.
    pub bcd_device: u16,
    pub interfaces: Vec<Interface>,
}

impl KeyboardFound {
    fn path_for(&self, page: u16, usage: u16) -> Option<&str> {
        self.interfaces
            .iter()
            .find(|i| i.usage_page == page && i.usage == usage)
            .and_then(|i| i.path.as_deref())
    }

    /// Path of the Vendor Channel, if present and allowed.
    pub fn vendor_path(&self) -> Option<&str> {
        self.path_for(device::USAGE_PAGE_VENDOR, device::USAGE_VENDOR)
    }

    /// Path of the VIA Channel, if present and allowed.
    pub fn via_path(&self) -> Option<&str> {
        self.path_for(device::USAGE_PAGE_VIA, device::USAGE_VIA)
    }

    /// Firmware version as text, e.g. "V0112".
    pub fn firmware_label(&self) -> String {
        format!("V{:04X}", self.bcd_device)
    }
}

/// Everything found in one scan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Discovery {
    pub keyboards: Vec<KeyboardFound>,
}

impl Discovery {
    /// The cable-connected Keyboard, if there is exactly one.
    pub fn cable(&self) -> Option<&KeyboardFound> {
        let mut cables = self.keyboards.iter().filter(|k| k.connection == Connection::Cable);
        let first = cables.next();
        if cables.next().is_some() { None } else { first }
    }

    /// The 2.4 GHz Receiver, if there is exactly one.
    pub fn receiver(&self) -> Option<&KeyboardFound> {
        let mut rx = self.keyboards.iter().filter(|k| k.connection == Connection::Receiver);
        let first = rx.next();
        if rx.next().is_some() { None } else { first }
    }

    /// The Bluetooth slot of a Keyboard connected over Bluetooth, if any.
    pub fn bluetooth_slot(&self) -> Option<u8> {
        self.keyboards.iter().find_map(|k| match k.connection {
            Connection::Bluetooth(n) => Some(n),
            _ => None,
        })
    }

    pub fn receiver_only(&self) -> bool {
        !self.keyboards.is_empty() && self.keyboards.iter().all(|k| k.connection == Connection::Receiver)
    }
}

#[derive(Debug)]
pub struct DiscoveryError(pub String);

impl std::fmt::Display for DiscoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HID discovery failed: {}", self.0)
    }
}

impl std::error::Error for DiscoveryError {}

/// Raw facts about one HID interface, independent of hidapi so grouping can be tested.
#[derive(Debug, Clone)]
pub struct RawInterface {
    pub vendor_id: u16,
    pub product_id: u16,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub bcd_device: u16,
    pub serial: Option<String>,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    pub path: String,
}

/// Groups raw interfaces into Keyboards, ignoring other devices and hiding paths of
/// interfaces the app must never open (e.g. the firmware updater).
pub fn group(raw: impl IntoIterator<Item = RawInterface>) -> Discovery {
    let mut keyboards: Vec<(String, KeyboardFound)> = Vec::new();
    for r in raw {
        let Some(connection) = device::classify(r.vendor_id, r.product_id, r.product.as_deref()) else {
            continue;
        };
        // Interfaces of one physical device share VID/PID, version and serial.
        let key = format!("{:04x}:{:04x}:{:04x}:{}", r.vendor_id, r.product_id, r.bcd_device, r.serial.clone().unwrap_or_default());
        let iface = Interface {
            usage_page: r.usage_page,
            usage: r.usage,
            interface_number: r.interface_number,
            // Nothing is ever opened over Bluetooth.
            path: (!matches!(connection, Connection::Bluetooth(_)) && device::may_open(r.usage_page, r.usage))
                .then(|| r.path.clone()),
        };
        match keyboards.iter_mut().find(|(k, _)| *k == key) {
            Some((_, kb)) => {
                if !kb.interfaces.contains(&iface) {
                    kb.interfaces.push(iface);
                }
            }
            None => keyboards.push((
                key,
                KeyboardFound {
                    connection,
                    product: r.product,
                    manufacturer: r.manufacturer,
                    vendor_id: r.vendor_id,
                    product_id: r.product_id,
                    bcd_device: r.bcd_device,
                    interfaces: vec![iface],
                },
            )),
        }
    }
    for (_, kb) in &mut keyboards {
        kb.interfaces.sort_by_key(|i| (i.interface_number, i.usage_page, i.usage));
    }
    Discovery { keyboards: keyboards.into_iter().map(|(_, kb)| kb).collect() }
}

/// Lists HID devices and returns any Keyboards found. Sends nothing to any device.
pub fn discover(api: &mut hidapi::HidApi) -> Result<Discovery, DiscoveryError> {
    api.refresh_devices().map_err(|e| DiscoveryError(e.to_string()))?;
    let raw = api.device_list().map(|d| RawInterface {
        vendor_id: d.vendor_id(),
        product_id: d.product_id(),
        product: d.product_string().map(str::to_owned),
        manufacturer: d.manufacturer_string().map(str::to_owned),
        bcd_device: d.release_number(),
        serial: d.serial_number().map(str::to_owned),
        usage_page: d.usage_page(),
        usage: d.usage(),
        interface_number: d.interface_number(),
        path: d.path().to_string_lossy().into_owned(),
    });
    Ok(group(raw.collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(pid: u16, product: &str, page: u16, usage: u16, iface: i32) -> RawInterface {
        RawInterface {
            vendor_id: 0x320F,
            product_id: pid,
            product: Some(product.into()),
            manufacturer: Some("RDR".into()),
            bcd_device: 0x0112,
            serial: None,
            usage_page: page,
            usage,
            interface_number: iface,
            path: format!("path-{page:04x}-{usage:02x}"),
        }
    }

    #[test]
    fn groups_interfaces_and_hides_forbidden_paths() {
        let d = group(vec![
            raw(0x5055, "ZUOYA GMK87", 0x0001, 0x06, 0),
            raw(0x5055, "ZUOYA GMK87", 0xFF60, 0x61, 1),
            raw(0x5055, "ZUOYA GMK87", 0xFFEF, 0x00, 2),
            raw(0x5055, "ZUOYA GMK87", 0xFF1C, 0x92, 3),
            raw(0x5055, "Kreo Hive", 0xFF1C, 0x92, 3),
        ]);
        assert_eq!(d.keyboards.len(), 1, "other brand on the same IDs ignored");
        let kb = d.cable().unwrap();
        assert_eq!(kb.interfaces.len(), 4);
        assert_eq!(kb.vendor_path(), Some("path-ff1c-92"));
        assert_eq!(kb.via_path(), Some("path-ff60-61"));
        let updater = kb.interfaces.iter().find(|i| i.usage_page == 0xFFEF).unwrap();
        assert_eq!(updater.path, None, "firmware updater path is never exposed");
        assert_eq!(kb.firmware_label(), "V0112");
    }

    #[test]
    fn bluetooth_is_recognised_and_never_opened() {
        let mut r = raw(0x8276, "ZUOYA GMK87-2", 0xFF01, 0x01, -1);
        r.vendor_id = 0x245A;
        let mut via_like = raw(0x8276, "ZUOYA GMK87-2", 0xFF60, 0x61, -1);
        via_like.vendor_id = 0x245A;
        let d = group(vec![r, via_like]);
        assert_eq!(d.bluetooth_slot(), Some(2));
        assert!(d.keyboards[0].interfaces.iter().all(|i| i.path.is_none()));
        assert!(d.cable().is_none() && d.receiver().is_none());
    }

    #[test]
    fn receiver_only_is_reported() {
        let d = group(vec![raw(0x5088, "Wireless Gaming Keyboard", 0xFF1C, 0x92, 3)]);
        assert!(d.receiver_only());
        assert!(d.receiver().is_some());
        assert!(d.cable().is_none());
    }
}
