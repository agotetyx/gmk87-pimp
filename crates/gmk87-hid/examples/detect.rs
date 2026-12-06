//! Read-only: lists HID devices and prints any GMK87 found. Sends nothing to the Keyboard.
//! Run: cargo run -p gmk87-hid --example detect

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = gmk87_hid::discover(&mut api)?;
    if found.keyboards.is_empty() {
        println!("No GMK87 found.");
    }
    for kb in &found.keyboards {
        println!("{:?} {:?} ({:?}) {:04X}:{:04X} firmware {}", kb.connection, kb.product, kb.manufacturer, kb.vendor_id, kb.product_id, kb.firmware_label());
        for i in &kb.interfaces {
            let state = if i.path.is_some() { "may open" } else { "never opened" };
            println!("  interface {} usage page {:#06x} usage {:#04x}: {state}", i.interface_number, i.usage_page, i.usage);
        }
    }
    Ok(())
}
