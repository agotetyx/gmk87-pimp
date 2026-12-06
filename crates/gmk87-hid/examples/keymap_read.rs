//! Read-only: prints all four Layers on the physical arrangement and saves the keymap as hex.
//! Run: cargo run -p gmk87-hid --example keymap_read -- [out.json]

use gmk87_hid::{discover, ViaChannel};
use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{KeyPos, LAYERS, LAYOUT};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut api = hidapi::HidApi::new()?;
    let found = discover(&mut api)?;
    let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
    let mut via = ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?);
    let protocol = via.protocol_version()?;
    let numbering = Numbering::for_protocol(protocol).ok_or(format!("unknown VIA protocol {protocol}"))?;
    let map = via.read_keymap(|_, _| {})?;
    for layer in 0..LAYERS {
        println!("== Layer {layer}");
        let mut y = u16::MAX;
        for k in LAYOUT {
            if k.y != y {
                y = k.y;
                println!();
            }
            let code = map.get(KeyPos { layer, row: k.row, col: k.col })?;
            print!("[{},{} {}] ", k.row, k.col, numbering.label(code));
        }
        println!("\n");
    }
    println!("Fn keys on Layer 0: {:?}", map.fn_keys(numbering));
    if let Some(out) = std::env::args().nth(1) {
        std::fs::write(&out, format!("{{\"Layers\":4,\"Rows\":8,\"Cols\":15,\"Hex\":\"{}\",\"ViaProtocol\":{protocol}}}\n", map.to_hex()))?;
        println!("saved {out}");
    }
    Ok(())
}
