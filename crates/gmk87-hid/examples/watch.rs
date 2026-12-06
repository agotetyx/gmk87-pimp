//! Read-only: watches the device list for N seconds and prints every change (sends nothing).
//! Run: cargo run -p gmk87-hid --example watch -- 20

use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secs: u64 = std::env::args().nth(1).map_or(Ok(20), |s| s.parse())?;
    let mut api = hidapi::HidApi::new()?;
    let t = Instant::now();
    let mut last = None;
    while t.elapsed() < Duration::from_secs(secs) {
        let found = gmk87_hid::discover(&mut api)?;
        let now = found.cable().map(|k| k.vendor_path().unwrap_or("-").to_owned());
        if now != last {
            println!("[{:>6} ms] {}", t.elapsed().as_millis(), now.as_deref().unwrap_or("GONE"));
            last = now;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("[{:>6} ms] done", t.elapsed().as_millis());
    Ok(())
}
