//! Probe of Settings Block byte 30 (unknown in every source; sits between Logo Bar brightness
//! and Logo Bar rainbow). Puts the Logo Bar in Fixed colour, white, then tries byte 30 = 0, 9, 1,
//! 5 for 6 s each, then restores the original settings.
//! Run: cargo run -p gmk87-hid --example logo_byte30_test

use std::{thread, time::Duration};

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};
use gmk87_protocol::settings::SettingsBlock;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?);
    let Access::ReadWrite(line) = access(kb.bcd_device, Some(via.protocol_version()?)) else {
        return Err("read-only firmware".into());
    };
    drop(via);
    let mut vendor = VendorChannel::new(api.open_path(&std::ffi::CString::new(kb.vendor_path().ok_or("no vendor")?)?)?);
    let original = vendor.read_settings(line.settings_len())?;
    println!("Byte 30 is currently {}", original.as_bytes()[30]);

    for value in [0u8, 9, 1, 5] {
        let mut raw = original.as_bytes().to_vec();
        raw[28] = 3; // Fixed colour
        raw[29] = 9;
        raw[31] = 0; // rainbow off
        raw[32] = 7; // white
        raw[30] = value;
        vendor.write_settings(&SettingsBlock::from_bytes(&raw)?)?;
        let read = vendor.read_settings(line.settings_len())?;
        println!("Byte 30 = {value} now showing (read back {})", read.as_bytes()[30]);
        thread::sleep(Duration::from_secs(6));
    }
    vendor.write_settings(&original)?;
    let restored = vendor.read_settings(line.settings_len())?;
    println!("Restored: byte 30 = {}, Logo mode {}", restored.as_bytes()[30], restored.logo_mode());
    Ok(())
}
