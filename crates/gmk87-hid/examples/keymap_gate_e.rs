//! Gate E: the first key write. Layer 3 (unreachable on the factory Keymap), key (0,4) F4 → F13.
//!   write    write F13, read the whole Keymap back and compare it with the saved original
//!   check    read back only (run after unplugging and replugging)
//!   restore  write F4 back and check the whole Keymap equals the original again
//! Add `receiver` to go through the 2.4 GHz Receiver's VIA interface (Gate G).
//! Run: cargo run -p gmk87-hid --example keymap_gate_e -- write|check|restore [receiver]

use gmk87_hid::{discover, ViaChannel};
use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{KeyChange, KeyPos, Keymap, BUFFER_LEN};

const POS: KeyPos = KeyPos { layer: 3, row: 0, col: 4 };
const F4: u16 = 0x003D;
const F13: u16 = 0x0068;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::args().nth(1).ok_or("write | check | restore")?;
    let saved = std::fs::read_to_string("research/keymap-original-2026-12-06.json")?;
    let start = saved.find("\"Hex\":\"").ok_or("bad backup")? + 7;
    let original = Keymap::from_hex(&saved[start..start + BUFFER_LEN * 2])?;

    let mut api = hidapi::HidApi::new()?;
    let mut via = if std::env::args().nth(2).as_deref() == Some("receiver") {
        let info = api
            .device_list()
            .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
            .ok_or("no Receiver VIA interface")?;
        println!("via the 2.4 GHz Receiver");
        ViaChannel::new(info.open_device(&api)?)
    } else {
        let found = discover(&mut api)?;
        let kb = found.cable().ok_or("no cable-connected GMK87 found")?;
        ViaChannel::new(api.open_path(&std::ffi::CString::new(kb.via_path().ok_or("no VIA")?)?)?)
    };
    let numbering = Numbering::for_protocol(via.protocol_version()?).ok_or("unknown VIA protocol")?;

    let before = via.read_keymap(|_, _| {})?;
    println!("before: Layer 3 (0,4) = {}; differs from original at {:?}", numbering.label(before.get(POS)?), positions(&original, &before));
    let target = match mode.as_str() {
        "write" => Some(F13),
        "restore" => Some(F4),
        "check" => None,
        _ => return Err("write | check | restore".into()),
    };
    if let Some(code) = target
        && before.get(POS)? != code
    {
        via.set_keycode(numbering, KeyChange { pos: POS, code })?;
        println!("wrote {}", numbering.label(code));
    }
    let after = via.read_keymap(|_, _| {})?;
    println!("after:  Layer 3 (0,4) = {}; differs from original at {:?}", numbering.label(after.get(POS)?), positions(&original, &after));
    Ok(())
}

fn positions(a: &Keymap, b: &Keymap) -> Vec<KeyPos> {
    a.diff_to(b).into_iter().map(|c| c.pos).collect()
}
