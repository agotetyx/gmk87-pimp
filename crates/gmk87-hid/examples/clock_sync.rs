//! Gate B: the first write. Syncs the clock with one full Settings Block write, which also
//! repairs a damaged VIA selector (byte 0x31). Then re-reads and shows exactly what changed.
//! Run: cargo run -p gmk87-hid --example clock_sync

use chrono::{Datelike, Local, Timelike};
use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};
use gmk87_protocol::settings::ClockTime;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA interface")?)?)?);
    let protocol = via.protocol_version()?;
    let Access::ReadWrite(line) = access(kb.bcd_device, Some(protocol)) else {
        return Err(format!("firmware {} / VIA {protocol} is read-only", kb.firmware_label()).into());
    };
    let mut vendor = VendorChannel::new(api.open_path(&std::ffi::CString::new(kb.vendor_path().ok_or("no vendor interface")?)?)?);

    let before = vendor.read_settings(line.settings_len())?;
    let now = Local::now();
    let mut block = before.clone();
    block.set_clock(ClockTime {
        year: now.year() as u16,
        month: now.month() as u8,
        day: now.day() as u8,
        weekday: now.weekday().num_days_from_sunday() as u8,
        hour: now.hour() as u8,
        minute: now.minute() as u8,
        second: now.second() as u8,
    });
    println!("Writing clock {}", now.format("%Y-%m-%d %H:%M:%S %A"));
    vendor.write_settings(&block)?;

    let after = vendor.read_settings(line.settings_len())?;
    println!("Changed bytes (offset: before -> after):");
    for (i, (b, a)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        if b != a {
            println!("  {i:#04x}: {b:02x} -> {a:02x}");
        }
    }
    println!("Clock now stored: {:?}", after.clock());
    println!("VIA protocol now: {}", via.protocol_version()?);
    Ok(())
}
