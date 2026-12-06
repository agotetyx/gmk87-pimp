//! Enumeration only: lists every HID interface with VID 0x320F or on Bluetooth. Opens nothing and sends nothing.
//! Run: cargo run -p gmk87-hid --example list_all

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = hidapi::HidApi::new()?;
    for d in api.device_list().filter(|d| d.vendor_id() == 0x320F || matches!(d.bus_type(), hidapi::BusType::Bluetooth)) {
        println!(
            "{:04X}:{:04X} bcd {:04X} if {:>2} page 0x{:04X} usage 0x{:02X} | {:?} / {:?} | {:?}",
            d.vendor_id(),
            d.product_id(),
            d.release_number(),
            d.interface_number(),
            d.usage_page(),
            d.usage(),
            d.manufacturer_string(),
            d.product_string(),
            d.bus_type(),
        );
    }
    Ok(())
}
