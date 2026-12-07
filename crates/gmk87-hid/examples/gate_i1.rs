//! Gate I1: the read-only Settings Block read (01 03 02 05, as at Gate A) through the 2.4 GHz
//! Receiver's vendor interface (PID 0x5088, usage page 0xFF1C). Sends no write; never opens 0xFFEF.
//! Run: cargo run -p gmk87-hid --example gate_i1

use gmk87_hid::VendorChannel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF1C && d.usage() == 0x92)
        .ok_or("no Receiver vendor interface (0x5088, page 0xFF1C)")?;
    let mut vendor = VendorChannel::new(info.open_device(&api)?);
    let started = std::time::Instant::now();
    match vendor.read_settings(64) {
        Ok(b) => {
            println!("read {} bytes in {} ms", b.as_bytes().len(), started.elapsed().as_millis());
            println!(
                "effect {} brightness {} speed {} rainbow {} colour {:?} | logo mode {} brightness {} rainbow {} colour {} | screen {:?} frames {:?} delay {} | clock {:?}",
                b.effect(), b.brightness(), b.speed(), b.rainbow(), b.color(),
                b.logo_mode(), b.logo_brightness(), b.logo_rainbow(), b.logo_color(),
                b.screen_source(), b.slot_frames(), b.frame_delay_ms(), b.clock()
            );
            println!("raw {:02x?}", b.as_bytes());
        }
        Err(e) => println!("failed after {} ms: {e}", started.elapsed().as_millis()),
    }
    Ok(())
}
