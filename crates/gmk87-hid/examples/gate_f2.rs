//! Gate F2: read-only Keymap read (layer count + keymap buffer) through the 2.4 GHz Receiver's
//! VIA interface, compared with the Original read over the cable. Sends only 0x01, 0x11, 0x12.
//! Run: cargo run -p gmk87-hid --example gate_f2

use gmk87_hid::ViaChannel;
use gmk87_protocol::keymap::{Keymap, BUFFER_LEN};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let saved = std::fs::read_to_string("research/keymap-original-2026-12-06.json")?;
    let start = saved.find("\"Hex\":\"").ok_or("bad backup")? + 7;
    let original = Keymap::from_hex(&saved[start..start + BUFFER_LEN * 2])?;

    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
        .ok_or("no Receiver VIA interface")?;
    let mut via = ViaChannel::new(info.open_device(&api)?);
    let started = std::time::Instant::now();
    println!("protocol {}", via.protocol_version()?);
    let map = via.read_keymap(|_, _| {})?;
    println!("keymap read in {} ms", started.elapsed().as_millis());
    let diff = original.diff_to(&map);
    if diff.is_empty() {
        println!("MATCHES the Original read over the cable, key for key");
    } else {
        println!("{} positions differ, first: {:?}", diff.len(), &diff[..diff.len().min(5)]);
    }
    Ok(())
}
