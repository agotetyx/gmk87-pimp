//! Writes one Key Lighting brightness (0-9) with a full Settings Block write, logging timing.
//! Run: cargo run -p gmk87-hid --example set_brightness -- 9

use std::time::Instant;

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let level: u8 = std::env::args().nth(1).ok_or("give a brightness 0-9")?.parse()?;
    let t = Instant::now();
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?);
    let Access::ReadWrite(line) = access(kb.bcd_device, Some(via.protocol_version()?)) else {
        return Err("read-only firmware".into());
    };
    drop(via);
    let mut vendor = VendorChannel::new(api.open_path(&std::ffi::CString::new(kb.vendor_path().ok_or("no vendor")?)?)?);
    let before = vendor.read_settings(line.settings_len())?;
    println!("[{:>5} ms] read: brightness {}", t.elapsed().as_millis(), before.brightness());
    let mut block = before.clone();
    block.set_brightness(level);
    vendor.write_settings(&block)?;
    println!("[{:>5} ms] wrote brightness {level}", t.elapsed().as_millis());
    let after = vendor.read_settings(line.settings_len())?;
    println!("[{:>5} ms] read back: brightness {}", t.elapsed().as_millis(), after.brightness());
    for (i, (x, y)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        if x != y {
            println!("  {i:#04x}: {x:02x} -> {y:02x}");
        }
    }
    Ok(())
}
