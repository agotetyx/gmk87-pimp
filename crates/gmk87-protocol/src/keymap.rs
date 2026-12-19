//! The Keymap: four Layers of 16-bit Keycodes on the GMK87's 8×15 matrix, plus the physical
//! key arrangement used to draw it. See docs/protocol.md §6.
//!
//! The arrangement comes from the vendor VIA definition as shipped in GMK87Control
//! (MIT, © 2026 Srilal Sachintha).

/// Matrix size from the vendor VIA definition.
pub const ROWS: u8 = 8;
pub const COLS: u8 = 15;
/// The firmware reports 4 Layers; the app refuses anything else.
pub const LAYERS: u8 = 4;
/// Bytes in the whole VIA keymap buffer: Layers × rows × cols × 2.
pub const BUFFER_LEN: usize = LAYERS as usize * ROWS as usize * COLS as usize * 2;

/// The knob's turn directions are virtual matrix positions; pressing it is (0,14).
pub const KNOB_LEFT: (u8, u8) = (7, 0);
pub const KNOB_PRESS: (u8, u8) = (0, 14);
pub const KNOB_RIGHT: (u8, u8) = (7, 1);

/// One physical key, positions and width in hundredths of a key unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutKey {
    pub row: u8,
    pub col: u8,
    pub x: u16,
    pub y: u16,
    pub w: u16,
}

const fn k(row: u8, col: u8, x: u16, y: u16, w: u16) -> LayoutKey {
    LayoutKey { row, col, x, y, w }
}

/// Every key the Keyboard has (85 keys plus the knob's press and two turn directions).
pub const LAYOUT: [LayoutKey; 88] = [
    k(0, 0, 10, 0, 100),
    k(0, 1, 170, 0, 100),
    k(0, 2, 280, 0, 100),
    k(0, 3, 390, 0, 100),
    k(0, 4, 500, 0, 100),
    k(0, 5, 660, 0, 100),
    k(0, 6, 770, 0, 100),
    k(0, 7, 880, 0, 100),
    k(0, 8, 990, 0, 100),
    k(0, 9, 1150, 0, 100),
    k(0, 10, 1260, 0, 100),
    k(0, 11, 1370, 0, 100),
    k(0, 12, 1480, 0, 100),
    k(0, 13, 1630, 0, 100),
    k(7, 0, 1790, 0, 100),
    k(0, 14, 1900, 0, 100),
    k(7, 1, 2010, 0, 100),
    k(1, 0, 10, 125, 100),
    k(1, 1, 120, 125, 100),
    k(1, 2, 230, 125, 100),
    k(1, 3, 340, 125, 100),
    k(1, 4, 450, 125, 100),
    k(1, 5, 560, 125, 100),
    k(1, 6, 670, 125, 100),
    k(1, 7, 780, 125, 100),
    k(1, 8, 890, 125, 100),
    k(1, 9, 1000, 125, 100),
    k(1, 10, 1110, 125, 100),
    k(1, 11, 1220, 125, 100),
    k(1, 12, 1330, 125, 100),
    k(1, 13, 1450, 125, 280),
    k(1, 14, 1790, 125, 100),
    k(5, 4, 1900, 125, 100),
    k(3, 14, 2010, 125, 100),
    k(2, 0, 10, 240, 180),
    k(2, 1, 200, 240, 100),
    k(2, 2, 310, 240, 100),
    k(2, 3, 420, 240, 100),
    k(2, 4, 530, 240, 100),
    k(2, 5, 640, 240, 100),
    k(2, 6, 750, 240, 100),
    k(2, 7, 860, 240, 100),
    k(2, 8, 970, 240, 100),
    k(2, 9, 1080, 240, 100),
    k(2, 10, 1190, 240, 100),
    k(2, 11, 1300, 240, 100),
    k(2, 12, 1410, 240, 100),
    k(2, 13, 1520, 240, 210),
    k(2, 14, 1790, 240, 100),
    k(5, 5, 1900, 240, 100),
    k(5, 6, 2010, 240, 100),
    k(3, 0, 10, 355, 225),
    k(3, 1, 245, 355, 100),
    k(3, 2, 355, 355, 100),
    k(3, 3, 465, 355, 100),
    k(3, 4, 575, 355, 100),
    k(3, 5, 685, 355, 100),
    k(3, 6, 795, 355, 100),
    k(3, 7, 905, 355, 100),
    k(3, 8, 1015, 355, 100),
    k(3, 9, 1125, 355, 100),
    k(3, 10, 1235, 355, 100),
    k(3, 11, 1345, 355, 100),
    k(3, 13, 1455, 355, 275),
    k(4, 0, 10, 470, 300),
    k(4, 2, 320, 470, 100),
    k(4, 3, 430, 470, 100),
    k(4, 4, 540, 470, 100),
    k(4, 5, 650, 470, 100),
    k(4, 6, 760, 470, 100),
    k(4, 7, 870, 470, 100),
    k(4, 8, 980, 470, 100),
    k(4, 9, 1090, 470, 100),
    k(4, 10, 1200, 470, 100),
    k(4, 11, 1310, 470, 100),
    k(4, 13, 1420, 470, 310),
    k(4, 14, 1900, 470, 100),
    k(5, 0, 10, 585, 150),
    k(5, 1, 170, 585, 150),
    k(5, 2, 330, 585, 150),
    k(5, 8, 490, 585, 600),
    k(5, 9, 1100, 585, 150),
    k(5, 10, 1260, 585, 150),
    k(5, 11, 1420, 585, 150),
    k(5, 12, 1580, 585, 150),
    k(5, 13, 1790, 585, 100),
    k(5, 14, 1900, 585, 100),
    k(5, 7, 2010, 585, 100),
];

use crate::keycodes::Numbering;

/// The factory Layer 0 Keycode of each [`LAYOUT`] key, in the same order (read from the owner's
/// Keyboard). The Fn key is stored as the vendor Fn code; use [`factory_base`] for the right one.
const FACTORY_BASE: [u16; 88] = [
    0x0029, 0x003A, 0x003B, 0x003C, 0x003D, 0x003E, 0x003F, 0x0040, 0x0041, 0x0042, 0x0043, 0x0044,
    0x0045, 0x0046, 0x00AA, 0x00A8, 0x00A9, 0x0035, 0x001E, 0x001F, 0x0020, 0x0021, 0x0022, 0x0023,
    0x0024, 0x0025, 0x0026, 0x0027, 0x002D, 0x002E, 0x002A, 0x0049, 0x004A, 0x004B, 0x002B, 0x0014,
    0x001A, 0x0008, 0x0015, 0x0017, 0x001C, 0x0018, 0x000C, 0x0012, 0x0013, 0x002F, 0x0030, 0x0031,
    0x004C, 0x004D, 0x004E, 0x0039, 0x0004, 0x0016, 0x0007, 0x0009, 0x000A, 0x000B, 0x000D, 0x000E,
    0x000F, 0x0033, 0x0034, 0x0028, 0x00E1, 0x001D, 0x001B, 0x0006, 0x0019, 0x0005, 0x0011, 0x0010,
    0x0036, 0x0037, 0x0038, 0x00E5, 0x0052, 0x00E0, 0x00E3, 0x00E2, 0x002C, 0x00E6, 0x5F10, 0x0065,
    0x00E4, 0x0050, 0x0051, 0x004F,
];

/// The factory Layer 0 Keycode of each [`LAYOUT`] key for this firmware line.
pub fn factory_base(n: Numbering) -> [u16; 88] {
    FACTORY_BASE.map(|c| if c == crate::keycodes::FN { n.fn_code() } else { c })
}

/// One key position on one Layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyPos {
    pub layer: u8,
    pub row: u8,
    pub col: u8,
}

/// A change to write: a position and its new Keycode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChange {
    pub pos: KeyPos,
    pub code: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeymapError {
    WrongLength(usize),
    OutOfRange(KeyPos),
    BadHex,
}

impl std::fmt::Display for KeymapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongLength(n) => write!(f, "keymap is {n} bytes, expected {BUFFER_LEN}"),
            Self::OutOfRange(p) => write!(f, "key position {p:?} is outside the keymap"),
            Self::BadHex => write!(f, "keymap data is not valid hex"),
        }
    }
}

impl std::error::Error for KeymapError {}

/// All four Layers, in VIA buffer order: [layer][row][col].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    codes: Vec<u16>,
}

fn index(p: KeyPos) -> Result<usize, KeymapError> {
    if p.layer >= LAYERS || p.row >= ROWS || p.col >= COLS {
        return Err(KeymapError::OutOfRange(p));
    }
    Ok((p.layer as usize * ROWS as usize + p.row as usize) * COLS as usize + p.col as usize)
}

impl Keymap {
    /// From the VIA buffer: big-endian Keycodes.
    pub fn from_buffer(buf: &[u8]) -> Result<Self, KeymapError> {
        if buf.len() != BUFFER_LEN {
            return Err(KeymapError::WrongLength(buf.len()));
        }
        Ok(Self { codes: buf.as_chunks::<2>().0.iter().map(|&c| u16::from_be_bytes(c)).collect() })
    }

    pub fn to_buffer(&self) -> Vec<u8> {
        self.codes.iter().flat_map(|c| c.to_be_bytes()).collect()
    }

    /// The buffer as upper-case hex, the format of backup files (same as GMK87Control's).
    pub fn to_hex(&self) -> String {
        self.to_buffer().iter().map(|b| format!("{b:02X}")).collect()
    }

    pub fn from_hex(hex: &str) -> Result<Self, KeymapError> {
        let hex = hex.trim();
        if !hex.len().is_multiple_of(2) || !hex.is_ascii() {
            return Err(KeymapError::BadHex);
        }
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| KeymapError::BadHex))
            .collect::<Result<Vec<_>, _>>()?;
        Self::from_buffer(&bytes)
    }

    pub fn get(&self, p: KeyPos) -> Result<u16, KeymapError> {
        Ok(self.codes[index(p)?])
    }

    pub fn set(&mut self, p: KeyPos, code: u16) -> Result<(), KeymapError> {
        self.codes[index(p)?] = code;
        Ok(())
    }

    /// One Layer as rows of Keycodes.
    pub fn layer(&self, layer: u8) -> Vec<Vec<u16>> {
        (0..ROWS)
            .map(|row| (0..COLS).map(|col| self.codes[index(KeyPos { layer, row, col }).unwrap_or(0)]).collect())
            .collect()
    }

    /// What must be written to turn `self` into `target`, in buffer order.
    pub fn diff_to(&self, target: &Keymap) -> Vec<KeyChange> {
        let mut out = Vec::new();
        for layer in 0..LAYERS {
            for row in 0..ROWS {
                for col in 0..COLS {
                    let pos = KeyPos { layer, row, col };
                    let i = index(pos).unwrap_or(0);
                    if self.codes[i] != target.codes[i] {
                        out.push(KeyChange { pos, code: target.codes[i] });
                    }
                }
            }
        }
        out
    }

    /// Positions on Layer 0 that hold the Fn Key, counting only keys that physically exist.
    pub fn fn_keys(&self, n: Numbering) -> Vec<KeyPos> {
        LAYOUT
            .iter()
            .map(|k| KeyPos { layer: 0, row: k.row, col: k.col })
            .filter(|&p| self.get(p).is_ok_and(|c| n.is_fn(c)))
            .collect()
    }

    /// Positions holding the bootloader key (factory: Fn+Space). The app never changes them,
    /// so it never has to write that code back.
    pub fn locked(&self, n: Numbering) -> Vec<KeyPos> {
        (0..LAYERS)
            .flat_map(|layer| LAYOUT.iter().map(move |k| KeyPos { layer, row: k.row, col: k.col }))
            .filter(|&p| self.get(p).is_ok_and(|c| n.is_forbidden(c)))
            .collect()
    }
}

/// VIA keymap reads: (offset, size) chunks covering the whole buffer.
pub fn read_chunks() -> impl Iterator<Item = (u16, u8)> {
    (0..BUFFER_LEN).step_by(crate::via::MAX_KEYMAP_CHUNK as usize).map(|off| {
        let size = (BUFFER_LEN - off).min(crate::via::MAX_KEYMAP_CHUNK as usize);
        (off as u16, size as u8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_matches_the_matrix() {
        let mut seen = std::collections::HashSet::new();
        for key in LAYOUT {
            assert!(key.row < ROWS && key.col < COLS);
            assert!(seen.insert((key.row, key.col)), "duplicate {key:?}");
        }
        assert!(seen.contains(&KNOB_LEFT) && seen.contains(&KNOB_RIGHT) && seen.contains(&KNOB_PRESS));
    }

    #[test]
    fn buffer_hex_and_diff_round_trip() {
        let mut buf = vec![0u8; BUFFER_LEN];
        buf[0] = 0x00;
        buf[1] = 0x29; // Esc at layer 0 (0,0)
        let a = Keymap::from_buffer(&buf).unwrap();
        assert_eq!(a.get(KeyPos { layer: 0, row: 0, col: 0 }).unwrap(), 0x0029);
        assert_eq!(Keymap::from_hex(&a.to_hex()).unwrap(), a);

        let mut b = a.clone();
        let pos = KeyPos { layer: 3, row: 7, col: 14 };
        b.set(pos, 0x5F10).unwrap();
        assert_eq!(&b.to_buffer()[BUFFER_LEN - 2..], &[0x5F, 0x10], "last position is the end of the buffer");
        assert_eq!(a.diff_to(&b), vec![KeyChange { pos, code: 0x5F10 }]);
        assert!(Keymap::from_buffer(&buf[1..]).is_err());
        assert!(b.set(KeyPos { layer: 4, row: 0, col: 0 }, 1).is_err());
    }

    #[test]
    fn chunks_cover_the_buffer() {
        let chunks: Vec<_> = read_chunks().collect();
        assert_eq!(chunks.iter().map(|&(_, n)| n as usize).sum::<usize>(), BUFFER_LEN);
        assert_eq!(chunks[1].0, 28);
        assert_eq!(chunks.last().unwrap().1, (BUFFER_LEN % 28) as u8);
    }

    #[test]
    fn finds_fn_keys_on_layer_0_only() {
        let mut m = Keymap::from_buffer(&[0; BUFFER_LEN]).unwrap();
        m.set(KeyPos { layer: 0, row: 5, col: 10 }, 0x5221).unwrap(); // MO(1), the owner's factory Fn
        m.set(KeyPos { layer: 0, row: 5, col: 11 }, 0x5F10).unwrap();
        m.set(KeyPos { layer: 1, row: 5, col: 12 }, 0x5F10).unwrap();
        m.set(KeyPos { layer: 0, row: 6, col: 0 }, 0x5F10).unwrap(); // not a physical key
        assert_eq!(
            m.fn_keys(Numbering::Modern),
            vec![KeyPos { layer: 0, row: 5, col: 10 }, KeyPos { layer: 0, row: 5, col: 11 }]
        );
    }

    #[test]
    fn owners_keymap_fn_and_locked_keys() {
        let hex = include_str!("../../../research/keymap-original-2026-12-06.json");
        let start = hex.find("\"Hex\":\"").unwrap() + 7;
        let m = Keymap::from_hex(&hex[start..start + BUFFER_LEN * 2]).unwrap();
        let n = Numbering::Modern;
        assert_eq!(m.fn_keys(n), vec![KeyPos { layer: 0, row: 5, col: 10 }]);
        // Fn+Space holds the bootloader key; (4,13) on the Fn layer holds the VIA v2/v3 switch.
        assert_eq!(m.locked(n), vec![KeyPos { layer: 1, row: 4, col: 13 }, KeyPos { layer: 1, row: 5, col: 8 }]);
        assert_eq!(n.label(m.get(KeyPos { layer: 0, row: KNOB_LEFT.0, col: KNOB_LEFT.1 }).unwrap()), "Volume Down");
        let base = factory_base(n);
        for (k, code) in LAYOUT.iter().zip(base) {
            assert_eq!(m.get(KeyPos { layer: 0, row: k.row, col: k.col }).unwrap(), code, "factory base at {k:?}");
        }
    }
}
