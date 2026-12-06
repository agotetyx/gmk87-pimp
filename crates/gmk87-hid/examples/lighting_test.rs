//! Gate C: the first lighting write. Lowers Key Lighting brightness (9 -> 4) with one full
//! Settings Block write, holds it for 10 seconds so the owner can look, then writes the original
//! block back. Shows the byte diff and VIA channel 3 after each step.
//! Run: cargo run -p gmk87-hid --example lighting_test

use std::{thread, time::Duration};

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};
use gmk87_protocol::settings::SettingsBlock;
use gmk87_protocol::via::LightingValue;

fn diff(label: &str, a: &SettingsBlock, b: &SettingsBlock) {
    println!("{label}:");
    for (i, (x, y)) in a.as_bytes().iter().zip(b.as_bytes()).enumerate() {
        if x != y {
            println!("  {i:#04x}: {x:02x} -> {y:02x}");
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?);
    let Access::ReadWrite(line) = access(kb.bcd_device, Some(via.protocol_version()?)) else {
        return Err("read-only firmware".into());
    };
    let mut vendor = VendorChannel::new(api.open_path(&std::ffi::CString::new(kb.vendor_path().ok_or("no vendor")?)?)?);

    let original = vendor.read_settings(line.settings_len())?;
    let mut dimmed = original.clone();
    dimmed.set_brightness(4);
    println!("Writing brightness {} -> 4. Look at the keyboard now.", original.brightness());
    vendor.write_settings(&dimmed)?;
    let after = vendor.read_settings(line.settings_len())?;
    diff("Changed", &original, &after);
    println!("VIA ch3 brightness now: {:?}", via.get_lighting(LightingValue::Brightness)?);

    thread::sleep(Duration::from_secs(10));

    println!("Restoring the original block.");
    vendor.write_settings(&original)?;
    let restored = vendor.read_settings(line.settings_len())?;
    diff("Differences from the original (should be none)", &original, &restored);
    println!("VIA ch3 brightness now: {:?}", via.get_lighting(LightingValue::Brightness)?);
    Ok(())
}
