//! Gate A: the first packets sent to the Keyboard. Read-only in effect:
//!   1. VIA "get protocol version" (0x01)
//!   2. Settings Block read (01, 03…, 02, 05…), exactly as the vendor app does on connect.
//!
//! Changes no settings. Run: cargo run -p gmk87-hid --example probe

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    println!("Found {} firmware {}", kb.product.as_deref().unwrap_or("?"), kb.firmware_label());

    let via_path = std::ffi::CString::new(kb.via_path().ok_or("no VIA interface")?)?;
    let mut via = ViaChannel::new(api.open_path(&via_path)?);
    let protocol = via.protocol_version()?;
    println!("VIA protocol: {protocol}");

    let mode = access(kb.bcd_device, Some(protocol));
    println!("App access: {mode:?}");

    let len = match mode {
        Access::ReadWrite(line) => line.settings_len(),
        Access::ReadOnly => 64,
    };
    let vendor_path = std::ffi::CString::new(kb.vendor_path().ok_or("no vendor interface")?)?;
    let mut vendor = VendorChannel::new(api.open_path(&vendor_path)?);
    let block = vendor.read_settings(len)?;

    println!("Settings Block ({} bytes):", block.len());
    for (i, row) in block.as_bytes().chunks(16).enumerate() {
        println!("  {:02x}: {}", i * 16, row.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" "));
    }
    println!("Key Lighting: effect {} brightness {} speed {} rainbow {} colour {:?} reverse {}",
        block.effect(), block.brightness(), block.speed(), block.rainbow(), block.color(), block.reverse_direction());
    println!("Logo Bar: mode {} brightness {} rainbow {} colour preset {}",
        block.logo_mode(), block.logo_brightness(), block.logo_rainbow(), block.logo_color());
    println!("Win-lock {}  Screen Source {:?}  Slot frames {:?}  frame delay {} ms",
        block.win_lock(), block.screen_source(), block.slot_frames(), block.frame_delay_ms());
    println!("Clock: {:?}", block.clock());
    println!("VIA selector byte 0x31: {:?}", block.via_protocol());
    Ok(())
}
