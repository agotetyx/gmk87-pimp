//! Gate F: ONE read-only VIA request ("get protocol version", 0x01) through the 2.4 GHz
//! Receiver's VIA interface (PID 0x5088, usage page 0xFF60). Nothing else is opened or sent;
//! the Receiver's vendor (0xFF1C) and updater (0xFFEF) interfaces are never touched.
//! Run: cargo run -p gmk87-hid --example gate_f

use gmk87_hid::ViaChannel;
use gmk87_protocol::via;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
        .ok_or("no Receiver VIA interface (0x5088, page 0xFF60)")?;
    println!("opening {:?}", info.path());
    let mut via = ViaChannel::new(info.open_device(&api)?);
    let started = std::time::Instant::now();
    match via.transact(&via::get_protocol_version()) {
        Ok(reply) => println!(
            "reply after {} ms: protocol {} | raw {:02X?}",
            started.elapsed().as_millis(),
            via::parse_protocol_version(&reply),
            &reply[..8]
        ),
        Err(e) => println!("no usable reply after {} ms: {e}", started.elapsed().as_millis()),
    }
    Ok(())
}
