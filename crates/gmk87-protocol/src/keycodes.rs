//! Keycode numbering for the two GMK87 firmware lines, ported from GMK87Control
//! (MIT, © 2026 Srilal Sachintha). See docs/protocol.md §6.
//!
//! - VIA protocol 9 (V0104/V0105): pre-0.19 QMK numbering (`MO` = `0x5100`, custom = `0x5F80`).
//! - VIA protocol 11 (V0112): modern numbering (`MO` = `0x5220`, custom = `0x7F00`).
//!
//! The Fn Key: GMK87Control found `0x5F10` working on both lines and `MO(1)` not working on its
//! V0112. The owner's V0112 ships with `MO(1)` (`0x5221`) on the Fn key and Fn works, so both
//! codes count as Fn (docs/protocol.md §7).

/// The vendor Fn keycode, the same on both firmware lines.
pub const FN: u16 = 0x5F10;
pub const NONE: u16 = 0x0000;
pub const TRANSPARENT: u16 = 0x0001;
/// Seen in factory keymaps on unused positions.
pub const VENDOR_BLOCKED: u16 = 0xFFFF;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numbering {
    /// VIA protocol 9.
    Legacy,
    /// VIA protocol 11.
    Modern,
}

impl Numbering {
    /// `None` for a protocol whose numbering we don't know (the Keymap is then read-only).
    pub fn for_protocol(protocol: u16) -> Option<Self> {
        match protocol {
            9 => Some(Self::Legacy),
            11 => Some(Self::Modern),
            _ => None,
        }
    }

    fn r(self) -> &'static Ranges {
        match self {
            Self::Legacy => &LEGACY,
            Self::Modern => &MODERN,
        }
    }
}

struct Ranges {
    mod_tap: (u16, u16),
    layer_tap: (u16, u16),
    layer_mod: Option<(u16, u16)>,
    to: u16,
    to_mask: u16,
    momentary: u16,
    default_layer: u16,
    toggle_layer: u16,
    one_shot_layer: u16,
    one_shot_mod: u16,
    layer_tap_toggle: u16,
    layer_range: u16,
    rgb: u16,
    /// Jumps to the bootloader. Never written (ADR 0003).
    reset: u16,
    macro_base: u16,
    custom: u16,
    mouse_base: u16,
    vendor: &'static [&'static str],
}

static LEGACY: Ranges = Ranges {
    mod_tap: (0x6000, 0x7FFF),
    layer_tap: (0x4000, 0x4FFF),
    layer_mod: None,
    to: 0x5010,
    to_mask: 0x0F,
    momentary: 0x5100,
    default_layer: 0x5200,
    toggle_layer: 0x5300,
    one_shot_layer: 0x5400,
    one_shot_mod: 0x5500,
    layer_tap_toggle: 0x5800,
    layer_range: 0x100,
    rgb: 0x5CC2,
    reset: 0x5C00,
    macro_base: 0x5F12,
    custom: 0x5F80,
    mouse_base: 0xF0,
    vendor: &[
        "2.4G mode", "BT 1", "BT 2", "BT 3", "Lock Win key", "Desktop light low", "Desktop light high",
        "Logo LED mode", "Logo LED colour", "Screen page", "Key scan delay", "Screen power", "USER12", "USER13",
    ],
};

static MODERN: Ranges = Ranges {
    mod_tap: (0x2000, 0x3FFF),
    layer_tap: (0x4000, 0x4FFF),
    layer_mod: Some((0x5000, 0x51FF)),
    to: 0x5200,
    to_mask: 0x1F,
    momentary: 0x5220,
    default_layer: 0x5240,
    toggle_layer: 0x5260,
    one_shot_layer: 0x5280,
    one_shot_mod: 0x52A0,
    layer_tap_toggle: 0x52C0,
    layer_range: 0x20,
    rgb: 0x7820,
    reset: 0x7C00,
    macro_base: 0x7702,
    custom: 0x7F00,
    mouse_base: 0xCD,
    vendor: &[
        "2.4G mode", "BT 1", "BT 2", "BT 3", "Lock Win key", "Logo LED mode", "Logo LED colour",
        "Screen page", "Key scan delay", "Screen power", "VIA v2/v3 switch", "Vendor 11", "Vendor 12",
    ],
};

/// V0112's "VIA V2 V3" key (vendor wired V2 JSON, customKeycodes[10]): switches the VIA protocol
/// the firmware reports, which changes how every key is numbered. Never written, like reset.
const MODERN_VIA_SWITCH: u16 = 0x7F0A;

/// Vendor keys offered in the picker, with their group (the rest have unknown or risky effects).
const PICKER_VENDOR: &[(&str, &str)] = &[
    ("2.4G mode", "Connection"),
    ("BT 1", "Connection"),
    ("BT 2", "Connection"),
    ("BT 3", "Connection"),
    ("Logo LED mode", "Lighting"),
    ("Logo LED colour", "Lighting"),
    ("Screen page", "Screen"),
    ("Lock Win key", "Other"),
];

/// Name of a basic (8-bit) HID code, shared by both numberings except the mouse block.
fn basic(code: u16, mouse_base: u16) -> Option<String> {
    let s = match code {
        0x00 => "None",
        0x01 => "Transparent",
        0x04..=0x1D => return Some(((b'A' + (code - 0x04) as u8) as char).to_string()),
        0x1E..=0x26 => return Some((code - 0x1D).to_string()),
        0x27 => "0",
        0x28 => "Enter",
        0x29 => "Esc",
        0x2A => "Backspace",
        0x2B => "Tab",
        0x2C => "Space",
        0x2D => "-",
        0x2E => "=",
        0x2F => "[",
        0x30 => "]",
        0x31 => "\\",
        0x32 => "ISO #",
        0x33 => ";",
        0x34 => "'",
        0x35 => "`",
        0x36 => ",",
        0x37 => ".",
        0x38 => "/",
        0x39 => "Caps Lock",
        0x3A..=0x45 => return Some(format!("F{}", code - 0x39)),
        0x46 => "Print Screen",
        0x47 => "Scroll Lock",
        0x48 => "Pause",
        0x49 => "Insert",
        0x4A => "Home",
        0x4B => "Page Up",
        0x4C => "Delete",
        0x4D => "End",
        0x4E => "Page Down",
        0x4F => "Right",
        0x50 => "Left",
        0x51 => "Down",
        0x52 => "Up",
        0x53 => "Num Lock",
        0x54 => "KP /",
        0x55 => "KP *",
        0x56 => "KP -",
        0x57 => "KP +",
        0x58 => "KP Enter",
        0x59..=0x61 => return Some(format!("KP {}", code - 0x58)),
        0x62 => "KP 0",
        0x63 => "KP .",
        0x64 => "ISO \\",
        0x65 => "Menu",
        0x67 => "KP =",
        0x68..=0x73 => return Some(format!("F{}", code - 0x68 + 13)),
        0xA8 => "Mute",
        0xA9 => "Volume Up",
        0xAA => "Volume Down",
        0xAB => "Next Track",
        0xAC => "Prev Track",
        0xAD => "Media Stop",
        0xAE => "Play/Pause",
        0xB0 => "Eject",
        0xB1 => "Mail",
        0xB2 => "Calculator",
        0xB3 => "My Computer",
        0xB4 => "Web Search",
        0xB5 => "Web Home",
        0xBB => "Fast Forward",
        0xBC => "Rewind",
        0xBD => "Brightness Up",
        0xBE => "Brightness Down",
        0xC1 if mouse_base != 0xF0 => "Mission Control",
        0xC2 if mouse_base != 0xF0 => "Launchpad",
        0xE0 => "Left Ctrl",
        0xE1 => "Left Shift",
        0xE2 => "Left Alt",
        0xE3 => "Left Win",
        0xE4 => "Right Ctrl",
        0xE5 => "Right Shift",
        0xE6 => "Right Alt",
        0xE7 => "Right Win",
        c if c >= mouse_base && c < mouse_base + 19 && c <= 0xFF => return Some(format!("Mouse {}", c - mouse_base)),
        _ => return None,
    };
    Some(s.to_string())
}

fn mods(m: u16) -> String {
    let side = if m & 0x10 != 0 { "R" } else { "L" };
    let names: Vec<&str> =
        [(0x01, "Ctl"), (0x02, "Sft"), (0x04, "Alt"), (0x08, "Gui")].iter().filter(|(b, _)| m & b != 0).map(|(_, n)| *n).collect();
    format!("{side}{}", names.join("+"))
}

/// A Keycode the picker offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub code: u16,
    pub label: String,
    pub group: &'static str,
}

const RGB_NAMES: [&str; 11] = [
    "Lights on/off", "Effect next", "Effect previous", "Hue +", "Hue -", "Saturation +", "Saturation -",
    "Brightness +", "Brightness -", "Speed +", "Speed -",
];

impl Numbering {
    /// True for either Fn code (see the module docs).
    pub fn is_fn(self, code: u16) -> bool {
        code == FN || code == self.momentary(1)
    }

    /// The Fn code the picker offers: what the factory keymap uses on each line.
    pub fn fn_code(self) -> u16 {
        match self {
            Self::Legacy => FN,
            Self::Modern => self.momentary(1),
        }
    }

    /// A short readable name for any Keycode; unknown ones show as hex.
    pub fn label(self, code: u16) -> String {
        let r = self.r();
        if code == self.fn_code() {
            return "Fn".into();
        }
        if code == FN {
            return "Fn (vendor)".into();
        }
        if code == VENDOR_BLOCKED {
            return "Blocked".into();
        }
        if code == r.reset {
            return "Reset (bootloader)".into();
        }
        if let Some(s) = basic(code, r.mouse_base) {
            return s;
        }
        let bl = |c: u16| basic(c & 0xFF, r.mouse_base).unwrap_or_else(|| format!("0x{:02X}", c & 0xFF));
        let layer = code & (r.layer_range - 1);
        let in_range = |start: u16| code >= start && code < start + r.layer_range;
        match code {
            0x0100..=0x1FFF => format!("{}({})", mods((code >> 8) & 0x1F), bl(code)),
            c if c >= r.layer_tap.0 && c <= r.layer_tap.1 => format!("LT{}({})", (code >> 8) & 0x0F, bl(code)),
            c if c >= r.mod_tap.0 && c <= r.mod_tap.1 => format!("MT({}, {})", mods((code >> 8) & 0x1F), bl(code)),
            c if r.layer_mod.is_some_and(|(a, b)| c >= a && c <= b) => format!("LM({}, {})", (code >> 5) & 0x0F, mods(code & 0x1F)),
            _ if in_range(r.momentary) => format!("Hold Layer {layer}"),
            _ if in_range(r.default_layer) => format!("DF({layer})"),
            _ if in_range(r.toggle_layer) => format!("Toggle Layer {layer}"),
            _ if in_range(r.one_shot_layer) => format!("OSL({layer})"),
            _ if in_range(r.one_shot_mod) => format!("OSM({})", mods(code & 0x1F)),
            _ if in_range(r.layer_tap_toggle) => format!("TT({layer})"),
            c if c == r.to => "Back to Normal".to_string(),
            c if c >= r.to && c <= r.to + r.to_mask => format!("Go to Layer {}", code & r.to_mask),
            c if c >= r.rgb && c < r.rgb + 11 => RGB_NAMES[(c - r.rgb) as usize].to_string(),
            c if c >= r.macro_base && c < r.macro_base + 16 => format!("Macro {}", c - r.macro_base),
            c if c >= r.custom && c < r.custom + r.vendor.len() as u16 => r.vendor[(c - r.custom) as usize].to_string(),
            _ => format!("0x{code:04X}"),
        }
    }

    /// Keycodes the app refuses to write, whatever the user picks or a backup holds:
    /// the bootloader jump (ADR 0003).
    pub fn is_forbidden(self, code: u16) -> bool {
        code == self.r().reset || (self == Numbering::Modern && code == MODERN_VIA_SWITCH)
    }

    pub fn momentary(self, layer: u8) -> u16 {
        self.r().momentary + u16::from(layer)
    }

    pub fn toggle(self, layer: u8) -> u16 {
        self.r().toggle_layer + u16::from(layer)
    }

    pub fn to_layer(self, layer: u8) -> u16 {
        self.r().to + u16::from(layer)
    }

    /// What the Keycode picker offers, grouped: "Base" (normal keys and modifiers), Media,
    /// Layers, Lighting, Connection, Screen, Other. No macros or mouse keys (their effect on this
    /// firmware is unknown) and never the bootloader key. The lighting keys are the ones the
    /// factory Fn Layer uses.
    pub fn picker(self) -> Vec<Choice> {
        let r = self.r();
        let mut out = Vec::new();
        let mut add = |code: u16, group: &'static str| out.push(Choice { code, label: self.label(code), group });
        add(NONE, "Other");
        add(TRANSPARENT, "Other");
        for code in (0x04u16..=0x73).filter(|&c| basic(c, r.mouse_base).is_some()) {
            add(code, "Base");
        }
        for code in 0xE0u16..=0xE7 {
            add(code, "Base");
        }
        for code in (0xA8u16..=0xC2).filter(|&c| basic(c, r.mouse_base).is_some() && !(r.mouse_base..r.mouse_base + 19).contains(&c)) {
            add(code, "Media");
        }
        add(self.fn_code(), "Layers");
        for layer in [2u8, 3] {
            add(self.momentary(layer), "Layers");
            add(self.toggle(layer), "Layers");
        }
        add(self.to_layer(0), "Layers");
        for i in 0..RGB_NAMES.len() as u16 {
            add(r.rgb + i, "Lighting");
        }
        for (i, name) in r.vendor.iter().enumerate() {
            if let Some(&(_, group)) = PICKER_VENDOR.iter().find(|(n, _)| n == name) {
                add(r.custom + i as u16, group);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_both_numberings() {
        let m = Numbering::Modern;
        let l = Numbering::Legacy;
        assert_eq!(m.label(0x04), "A");
        assert_eq!(m.label(0x1E), "1");
        assert_eq!(m.label(0x3A), "F1");
        assert_eq!(m.label(0x68), "F13");
        assert_eq!(m.label(0xA9), "Volume Up");
        assert_eq!(m.label(0x5221), "Fn");
        assert_eq!(m.label(FN), "Fn (vendor)");
        assert_eq!(l.label(FN), "Fn");
        assert_eq!(l.label(0x5101), "Hold Layer 1");
        assert_eq!(m.label(0x5222), "Hold Layer 2");
        assert_eq!(m.label(0x5262), "Toggle Layer 2");
        assert_eq!(m.label(0x5200), "Back to Normal");
        assert!(m.is_fn(0x5221) && m.is_fn(FN) && !m.is_fn(0x5222));
        assert_eq!(m.label(0x7821), "Effect next");
        assert_eq!(m.label(0xB1), "Mail");
        assert_eq!(m.label(0x7F00), "2.4G mode");
        assert_eq!(m.label(0x7F0A), "VIA v2/v3 switch");
        assert!(m.is_forbidden(0x7F0A));
        assert!(!Numbering::Legacy.is_forbidden(0x7F0A));
        assert_eq!(l.label(0x5F80), "2.4G mode");
        assert_eq!(m.label(0x0204), "LSft(A)");
        assert_eq!(m.label(0x7C00), "Reset (bootloader)");
        assert_eq!(m.label(0xABCD), "0xABCD");
    }

    #[test]
    fn picker_never_offers_the_bootloader_key() {
        for n in [Numbering::Legacy, Numbering::Modern] {
            let p = n.picker();
            assert!(p.iter().all(|c| !n.is_forbidden(c.code)));
            assert!(p.iter().any(|c| n.is_fn(c.code)));
            assert!(p.iter().all(|c| !c.label.starts_with("0x")), "every choice has a name");
            let mut codes: Vec<_> = p.iter().map(|c| c.code).collect();
            codes.sort_unstable();
            codes.dedup();
            assert_eq!(codes.len(), p.len(), "no duplicates");
        }
        assert!(Numbering::Modern.is_forbidden(0x7C00));
        assert!(Numbering::Legacy.is_forbidden(0x5C00));
    }

    #[test]
    fn unknown_protocols_have_no_numbering() {
        assert_eq!(Numbering::for_protocol(11), Some(Numbering::Modern));
        assert_eq!(Numbering::for_protocol(9), Some(Numbering::Legacy));
        assert_eq!(Numbering::for_protocol(255), None);
    }
}
