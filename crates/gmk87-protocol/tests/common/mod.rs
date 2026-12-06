//! Loads the vendor-app USB captures in `tests/fixtures/captures/` (see tools/extract_captures.py).

#![allow(dead_code)]

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dir {
    Out,
    In,
}

#[derive(Debug, Clone)]
pub struct Captured {
    pub dir: Dir,
    pub bytes: Vec<u8>,
}

impl Captured {
    pub fn cmd(&self) -> u8 {
        self.bytes[3]
    }
    pub fn len(&self) -> usize {
        self.bytes[4] as usize
    }
    pub fn pos(&self) -> u32 {
        u32::from(self.bytes[5]) | u32::from(self.bytes[6]) << 8 | u32::from(self.bytes[7]) << 16
    }
    pub fn payload(&self) -> &[u8] {
        &self.bytes[8..8 + self.len()]
    }
}

pub fn load(name: &str) -> Vec<Captured> {
    let path = format!("{}/../../tests/fixtures/captures/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (dir, hex) = l.split_once(' ').expect("direction and hex");
            Captured {
                dir: if dir == ">" { Dir::Out } else { Dir::In },
                bytes: decode_hex(hex),
            }
        })
        .collect()
}

pub fn outs(name: &str) -> Vec<Captured> {
    load(name).into_iter().filter(|p| p.dir == Dir::Out).collect()
}

pub const ALL: &[&str] = &[
    "timeSync",
    "colorPreservationTest",
    "gmk87sniffed",
    "disconnect-connect-changetimeframe-upload",
];

fn decode_hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
