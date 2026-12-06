//! Gate D: the first Upload on V0112. Slot 1 = a test pattern (1 Frame), Slot 2 = solid blue
//! (1 Frame). Shows Slot 1 for 12 s, then Slot 2 for 12 s, then leaves Slot 1 showing.
//! Replaces both Slots' existing images (owner agreed). Then watches the connection for 20 s.
//! Run: cargo run -p gmk87-hid --example upload_test

use std::time::{Duration, Instant};

use gmk87_hid::{discover, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, Access};
use gmk87_protocol::settings::ScreenSource;

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    println!("Before: Slots {:?}, Screen Source {:?}, delay {} ms", before.slot_frames(), before.screen_source(), before.frame_delay_ms());

    let slot1 = vec![gmk87_render::encode(&gmk87_render::test_pattern())];
    let slot2 = vec![gmk87_render::encode(&gmk87_render::solid(0, 90, 255))];
    let mut block = before.clone();
    block.set_screen_source(ScreenSource::Slot1);

    let t = Instant::now();
    let mut last_pct = 0;
    vendor.upload(&block, &slot1, &slot2, |done, total| {
        let pct = done * 100 / total;
        if pct >= last_pct + 25 {
            println!("[{:>5} ms] {pct}% ({done}/{total} packets)", t.elapsed().as_millis());
            last_pct = pct;
        }
    })?;
    println!("[{:>5} ms] Upload finished", t.elapsed().as_millis());

    let after = vendor.read_settings(line.settings_len())?;
    println!("After: Slots {:?}, Screen Source {:?}, delay {} ms", after.slot_frames(), after.screen_source(), after.frame_delay_ms());
    for (i, (x, y)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        if x != y && !(35..42).contains(&i) {
            println!("  {i:#04x}: {x:02x} -> {y:02x}");
        }
    }

    println!("Showing Slot 1 (test pattern) for 12 s");
    std::thread::sleep(Duration::from_secs(12));
    let mut b = vendor.read_settings(line.settings_len())?;
    b.set_screen_source(ScreenSource::Slot2);
    vendor.write_settings(&b)?;
    println!("Showing Slot 2 (solid blue) for 12 s");
    std::thread::sleep(Duration::from_secs(12));
    b.set_screen_source(ScreenSource::Slot1);
    vendor.write_settings(&b)?;
    println!("Back to Slot 1. Watching the connection for 20 s:");
    drop(vendor);

    let w = Instant::now();
    let mut drops = 0;
    let mut present = true;
    while w.elapsed() < Duration::from_secs(20) {
        let now = discover(&mut api)?.cable().is_some();
        if present && !now {
            drops += 1;
        }
        present = now;
        std::thread::sleep(Duration::from_millis(100));
    }
    println!("Connection drops in 20 s: {drops}");
    Ok(())
}
