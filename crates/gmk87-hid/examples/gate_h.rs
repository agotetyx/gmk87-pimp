//! Gate H: Key Lighting over the 2.4 GHz Receiver's VIA interface (V0112 custom channel 3).
//!   read           read brightness, effect, speed, colour (0x08 only)
//!   dim | restore  set brightness one lower / back to the given value, then save (0x07, 0x09)
//!   effect <n>     set the Key Lighting effect (1 = Wave), then save
//! Run: cargo run -p gmk87-hid --example gate_h -- read | dim | restore <value> | effect <n>

use gmk87_hid::ViaChannel;
use gmk87_protocol::via::{self, LightingValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::args().nth(1).ok_or("read | dim | restore <value>")?;
    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
        .ok_or("no Receiver VIA interface")?;
    let mut via = ViaChannel::new(info.open_device(&api)?);
    let read_all = |via: &mut ViaChannel<_>| -> Result<u8, Box<dyn std::error::Error>> {
        let mut brightness = 0;
        for v in [LightingValue::Brightness, LightingValue::Effect, LightingValue::Speed, LightingValue::Color] {
            let bytes = via.get_lighting(v)?;
            println!("  {v:?}: {bytes:?}");
            if v == LightingValue::Brightness {
                brightness = bytes[0];
            }
        }
        Ok(brightness)
    };
    println!("before:");
    let brightness = read_all(&mut via)?;
    if mode == "effect" {
        let n = std::env::args().nth(2).ok_or("effect needs a number")?.parse::<u8>()?;
        if n > 18 {
            return Err("effects are 0-18".into());
        }
        via.transact(&via::set_lighting(LightingValue::Effect, &[n]))?;
        via.transact(&via::save_lighting())?;
        println!("set effect {n} and saved; after:");
        read_all(&mut via)?;
        return Ok(());
    }
    let target = match mode.as_str() {
        "read" => None,
        "dim" => Some(brightness.saturating_sub(1)),
        "restore" => Some(std::env::args().nth(2).ok_or("restore needs a value")?.parse::<u8>()?),
        _ => return Err("read | dim | restore <value>".into()),
    };
    if let Some(value) = target {
        via.transact(&via::set_lighting(LightingValue::Brightness, &[value]))?;
        via.transact(&via::save_lighting())?;
        println!("set brightness {value} and saved; after:");
        read_all(&mut via)?;
    }
    Ok(())
}
