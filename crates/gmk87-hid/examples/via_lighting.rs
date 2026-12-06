//! Read-only: VIA channel 3 lighting values next to the Settings Block's lighting fields.
//! Run: cargo run -p gmk87-hid --example via_lighting

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::via::LightingValue;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?);
    for v in [LightingValue::Brightness, LightingValue::Effect, LightingValue::Speed, LightingValue::Color] {
        match via.get_lighting(v) {
            Ok(bytes) => println!("VIA ch3 {v:?}: {bytes:?}"),
            Err(e) => println!("VIA ch3 {v:?}: {e}"),
        }
    }
    let mut vendor = VendorChannel::new(api.open_path(&std::ffi::CString::new(kb.vendor_path().ok_or("no vendor")?)?)?);
    let b = vendor.read_settings(64)?;
    println!("Block: effect {} brightness {} speed {} rainbow {} colour {:?}", b.effect(), b.brightness(), b.speed(), b.rainbow(), b.color());
    Ok(())
}
