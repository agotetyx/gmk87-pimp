//! Gate G2: a key change the owner can feel, through the 2.4 GHz Receiver.
//! Layer 0 Menu key (5,11): Menu → A, then back.
//! Run: cargo run -p gmk87-hid --example gate_g2 -- write|restore

use gmk87_hid::ViaChannel;
use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{KeyChange, KeyPos};

const POS: KeyPos = KeyPos { layer: 0, row: 5, col: 11 };
const MENU: u16 = 0x0065;
const A: u16 = 0x0004;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let code = match std::env::args().nth(1).as_deref() {
        Some("write") => A,
        Some("restore") => MENU,
        _ => return Err("write | restore".into()),
    };
    let api = hidapi::HidApi::new()?;
    let info = api
        .device_list()
        .find(|d| d.vendor_id() == 0x320F && d.product_id() == 0x5088 && d.usage_page() == 0xFF60 && d.usage() == 0x61)
        .ok_or("no Receiver VIA interface")?;
    let mut via = ViaChannel::new(info.open_device(&api)?);
    let n = Numbering::for_protocol(via.protocol_version()?).ok_or("unknown VIA protocol")?;
    via.set_keycode(n, KeyChange { pos: POS, code })?;
    let back = via.read_keymap(|_, _| {})?.get(POS)?;
    println!("wrote {} to Layer 0 Menu key; Receiver reads back {}", n.label(code), n.label(back));
    Ok(())
}
