//! Speed range test: shows Wave at raw speeds 4, 5, 6, 7, 8, 9 (0 = fastest) for 6 s each,
//! then restores the original settings. Values 5-9 are written raw because the app clamps to 4.
//! Run: cargo run -p gmk87-hid --example speed_test

use std::{thread, time::Duration};

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};
use gmk87_protocol::settings::SettingsBlock;

const SPEED_BYTE: usize = 3;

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

    for speed in 4..=9u8 {
        let mut raw = original.as_bytes().to_vec();
        raw[1] = 1; // Wave
        raw[2] = 9; // full brightness
        raw[SPEED_BYTE] = speed;
        vendor.write_settings(&SettingsBlock::from_bytes(&raw)?)?;
        let read = vendor.read_settings(line.settings_len())?;
        println!("Speed {speed} now showing (read back {})", read.speed());
        thread::sleep(Duration::from_secs(6));
    }
    vendor.write_settings(&original)?;
    let restored = vendor.read_settings(line.settings_len())?;
    println!("Restored: effect {} brightness {} speed {}", restored.effect(), restored.brightness(), restored.speed());
    Ok(())
}
