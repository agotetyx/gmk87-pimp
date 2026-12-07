//! Gate J: the first VIA brightness, speed and colour writes, through the 2.4 GHz Receiver.
//! Each sets one value on custom channel 3, then saves. Nothing is read back: VIA lighting reads
//! over the Receiver are wrong (protocol.md §7b), so the owner checks by eye.
//!   brightness <0-9>
//!   speed <0-9>          0 = fastest
//!   colour <r> <g> <b>   sent as hue + saturation
//! Run: cargo run -p gmk87-hid --example gate_j -- brightness 3

use gmk87_hid::ViaChannel;
use gmk87_protocol::via::{self, LightingValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize| -> Result<u8, Box<dyn std::error::Error>> { Ok(args.get(i).ok_or("missing value")?.parse::<u8>()?) };
    let (value, bytes) = match args.first().map(String::as_str) {
        Some("brightness") => (LightingValue::Brightness, vec![num(1)?.min(9)]),
        Some("speed") => (LightingValue::Speed, vec![num(1)?.min(9)]),
        Some("colour") => (LightingValue::Color, via::hue_sat([num(1)?, num(2)?, num(3)?]).to_vec()),
        _ => return Err("brightness <0-9> | speed <0-9> | colour <r> <g> <b>".into()),
    };
    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
        .ok_or("no Receiver VIA interface")?;
    let mut via = ViaChannel::new(info.open_device(&api)?);
    via.transact(&via::set_lighting(value, &bytes))?;
    via.transact(&via::save_lighting())?;
    println!("set {value:?} = {bytes:?} and saved");
    Ok(())
}
