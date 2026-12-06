//! The Settings Block. See docs/protocol.md §4.
//!
//! The block is always read, changed and written back whole; bytes we don't understand are
//! carried through untouched.

use std::fmt;

/// Documented length, and the full block on V0104-line firmware.
pub const SHORT_LEN: usize = 48;
/// Full block on V0112-line firmware.
pub const LONG_LEN: usize = 64;

mod offset {
    pub const EFFECT: usize = 1;
    pub const BRIGHTNESS: usize = 2;
    pub const SPEED: usize = 3;
    pub const DIRECTION: usize = 4;
    pub const RAINBOW: usize = 5;
    pub const RED: usize = 6;
    pub const GREEN: usize = 7;
    pub const BLUE: usize = 8;
    pub const WIN_LOCK: usize = 21;
    pub const LOGO_MODE: usize = 28;
    pub const LOGO_BRIGHTNESS: usize = 29;
    /// Unknown: no source documents it. Reads 2 by default; the owner is testing it.
    pub const LOGO_BYTE_30: usize = 30;
    pub const LOGO_RAINBOW: usize = 31;
    pub const LOGO_COLOR: usize = 32;
    pub const SCREEN_SOURCE: usize = 33;
    pub const SLOT1_FRAMES: usize = 34;
    pub const CLOCK: usize = 35;
    pub const FRAME_DELAY: usize = 43;
    pub const SLOT2_FRAMES: usize = 46;
    pub const VIA_PROTOCOL: usize = 0x31;
}

pub const MAX_EFFECT: u8 = 18;
pub const MAX_BRIGHTNESS: u8 = 9;
/// Raw speed: 0 is fastest, 9 slowest. 5–9 confirmed distinct on the owner's Keyboard (2026-12-06).
pub const MAX_SPEED: u8 = 9;
/// Range offered for the experimental byte 30 (its neighbours use 0–9).
pub const MAX_LOGO_BYTE_30: u8 = 9;
/// Logo Bar mode 4 exists but makes the whole Keyboard blink one colour (seen on the owner's
/// Keyboard, 2026-12-06), so the app writes at most 3.
pub const MAX_LOGO_MODE: u8 = 3;
pub const MAX_LOGO_BRIGHTNESS: u8 = 9;
pub const MAX_LOGO_COLOR: u8 = 8;
pub const MIN_FRAME_DELAY_MS: u16 = 60;

/// VIA protocol numbers the firmware accepts in byte `0x31`.
pub const VIA_PROTOCOL_V2: u8 = 9;
pub const VIA_PROTOCOL_V3: u8 = 11;

/// What the Screen shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenSource {
    BuiltInClock,
    Slot1,
    Slot2,
    /// A value the firmware stored that we don't recognise; kept as-is.
    Other(u8),
}

impl From<u8> for ScreenSource {
    fn from(v: u8) -> Self {
        match v {
            0 => Self::BuiltInClock,
            1 => Self::Slot1,
            2 => Self::Slot2,
            other => Self::Other(other),
        }
    }
}

impl From<ScreenSource> for u8 {
    fn from(s: ScreenSource) -> Self {
        match s {
            ScreenSource::BuiltInClock => 0,
            ScreenSource::Slot1 => 1,
            ScreenSource::Slot2 => 2,
            ScreenSource::Other(v) => v,
        }
    }
}

/// Local time to store on the Keyboard. `weekday` is 0 = Sunday … 6 = Saturday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub weekday: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrongLength(pub usize);

impl fmt::Display for WrongLength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "settings block must be {SHORT_LEN} or {LONG_LEN} bytes, got {}", self.0)
    }
}

impl std::error::Error for WrongLength {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsBlock {
    raw: Vec<u8>,
}

impl SettingsBlock {
    pub fn from_bytes(raw: &[u8]) -> Result<Self, WrongLength> {
        match raw.len() {
            SHORT_LEN | LONG_LEN => Ok(Self { raw: raw.to_vec() }),
            n => Err(WrongLength(n)),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }

    pub fn len(&self) -> usize {
        self.raw.len()
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    pub fn is_long(&self) -> bool {
        self.raw.len() == LONG_LEN
    }

    fn set_clamped(&mut self, at: usize, value: u8, max: u8) {
        self.raw[at] = value.min(max);
    }

    // Key Lighting
    pub fn effect(&self) -> u8 {
        self.raw[offset::EFFECT]
    }
    pub fn set_effect(&mut self, v: u8) {
        self.set_clamped(offset::EFFECT, v, MAX_EFFECT);
    }
    pub fn brightness(&self) -> u8 {
        self.raw[offset::BRIGHTNESS]
    }
    pub fn set_brightness(&mut self, v: u8) {
        self.set_clamped(offset::BRIGHTNESS, v, MAX_BRIGHTNESS);
    }
    /// Raw speed byte, 0 = fastest.
    pub fn speed(&self) -> u8 {
        self.raw[offset::SPEED]
    }
    pub fn set_speed(&mut self, v: u8) {
        self.set_clamped(offset::SPEED, v, MAX_SPEED);
    }
    pub fn reverse_direction(&self) -> bool {
        self.raw[offset::DIRECTION] != 0
    }
    pub fn set_reverse_direction(&mut self, v: bool) {
        self.raw[offset::DIRECTION] = u8::from(v);
    }
    pub fn rainbow(&self) -> bool {
        self.raw[offset::RAINBOW] != 0
    }
    /// Writes `0xFF` for on (what the firmware's own hue key stores), `0` for off.
    /// Leaves the byte alone if the state doesn't change.
    pub fn set_rainbow(&mut self, v: bool) {
        if v != self.rainbow() {
            self.raw[offset::RAINBOW] = if v { 0xFF } else { 0 };
        }
    }
    pub fn color(&self) -> [u8; 3] {
        [self.raw[offset::RED], self.raw[offset::GREEN], self.raw[offset::BLUE]]
    }
    pub fn set_color(&mut self, rgb: [u8; 3]) {
        self.raw[offset::RED..=offset::BLUE].copy_from_slice(&rgb);
    }

    pub fn win_lock(&self) -> bool {
        self.raw[offset::WIN_LOCK] != 0
    }
    pub fn set_win_lock(&mut self, v: bool) {
        self.raw[offset::WIN_LOCK] = u8::from(v);
    }

    // Logo Bar
    pub fn logo_mode(&self) -> u8 {
        self.raw[offset::LOGO_MODE]
    }
    pub fn set_logo_mode(&mut self, v: u8) {
        self.set_clamped(offset::LOGO_MODE, v, MAX_LOGO_MODE);
    }
    pub fn logo_brightness(&self) -> u8 {
        self.raw[offset::LOGO_BRIGHTNESS]
    }
    pub fn set_logo_brightness(&mut self, v: u8) {
        self.set_clamped(offset::LOGO_BRIGHTNESS, v, MAX_LOGO_BRIGHTNESS);
    }
    /// Experimental: byte 30, purpose unknown.
    pub fn logo_byte_30(&self) -> u8 {
        self.raw[offset::LOGO_BYTE_30]
    }
    pub fn set_logo_byte_30(&mut self, v: u8) {
        self.set_clamped(offset::LOGO_BYTE_30, v, MAX_LOGO_BYTE_30);
    }
    pub fn logo_rainbow(&self) -> bool {
        self.raw[offset::LOGO_RAINBOW] != 0
    }
    pub fn set_logo_rainbow(&mut self, v: bool) {
        self.raw[offset::LOGO_RAINBOW] = u8::from(v);
    }
    pub fn logo_color(&self) -> u8 {
        self.raw[offset::LOGO_COLOR]
    }
    pub fn set_logo_color(&mut self, v: u8) {
        self.set_clamped(offset::LOGO_COLOR, v, MAX_LOGO_COLOR);
    }

    // Screen
    pub fn screen_source(&self) -> ScreenSource {
        self.raw[offset::SCREEN_SOURCE].into()
    }
    pub fn set_screen_source(&mut self, s: ScreenSource) {
        self.raw[offset::SCREEN_SOURCE] = s.into();
    }
    pub fn slot_frames(&self) -> (u8, u8) {
        (self.raw[offset::SLOT1_FRAMES], self.raw[offset::SLOT2_FRAMES])
    }
    pub(crate) fn set_slot_frames(&mut self, slot1: u8, slot2: u8) {
        self.raw[offset::SLOT1_FRAMES] = slot1;
        self.raw[offset::SLOT2_FRAMES] = slot2;
    }
    pub fn frame_delay_ms(&self) -> u16 {
        u16::from_le_bytes([self.raw[offset::FRAME_DELAY], self.raw[offset::FRAME_DELAY + 1]])
    }
    pub fn set_frame_delay_ms(&mut self, ms: u16) {
        let ms = ms.max(MIN_FRAME_DELAY_MS);
        self.raw[offset::FRAME_DELAY..offset::FRAME_DELAY + 2].copy_from_slice(&ms.to_le_bytes());
    }

    // Clock
    /// The stored clock, or `None` if the bytes aren't valid BCD (e.g. never set).
    pub fn clock(&self) -> Option<ClockTime> {
        let c = &self.raw[offset::CLOCK..offset::CLOCK + 7];
        let t = ClockTime {
            second: from_bcd(c[0])?,
            minute: from_bcd(c[1])?,
            hour: from_bcd(c[2])?,
            weekday: c[3],
            day: from_bcd(c[4])?,
            month: from_bcd(c[5])?,
            year: 2000 + u16::from(from_bcd(c[6])?),
        };
        let valid = t.second < 60
            && t.minute < 60
            && t.hour < 24
            && t.weekday < 7
            && (1..=31).contains(&t.day)
            && (1..=12).contains(&t.month);
        valid.then_some(t)
    }

    /// Stores `t`. Years outside 2000–2099 are clamped.
    pub fn set_clock(&mut self, t: ClockTime) {
        let year = t.year.clamp(2000, 2099) - 2000;
        let bytes = [
            to_bcd(t.second),
            to_bcd(t.minute),
            to_bcd(t.hour),
            t.weekday % 7,
            to_bcd(t.day),
            to_bcd(t.month),
            to_bcd(year as u8),
        ];
        self.raw[offset::CLOCK..offset::CLOCK + 7].copy_from_slice(&bytes);
    }

    // Firmware state (64-byte blocks only)
    /// The VIA protocol selector at `0x31`; `None` for a 48-byte block.
    pub fn via_protocol(&self) -> Option<u8> {
        self.is_long().then(|| self.raw[offset::VIA_PROTOCOL])
    }

    /// Resets a damaged VIA protocol selector (left at `0xFF` by 48-byte writes) to V3.
    /// Returns whether it changed.
    pub fn repair_via_protocol(&mut self) -> bool {
        match self.via_protocol() {
            Some(VIA_PROTOCOL_V2 | VIA_PROTOCOL_V3) | None => false,
            Some(_) => {
                self.raw[offset::VIA_PROTOCOL] = VIA_PROTOCOL_V3;
                true
            }
        }
    }
}

fn to_bcd(v: u8) -> u8 {
    let v = v % 100;
    ((v / 10) << 4) | (v % 10)
}

fn from_bcd(b: u8) -> Option<u8> {
    let (hi, lo) = (b >> 4, b & 0x0F);
    (hi < 10 && lo < 10).then_some(hi * 10 + lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(len: usize) -> SettingsBlock {
        SettingsBlock::from_bytes(&vec![0; len]).unwrap()
    }

    #[test]
    fn only_48_or_64_bytes() {
        assert!(SettingsBlock::from_bytes(&[0; 47]).is_err());
        assert!(SettingsBlock::from_bytes(&[0; 48]).is_ok());
        assert!(SettingsBlock::from_bytes(&[0; 64]).is_ok());
        assert!(SettingsBlock::from_bytes(&[0; 65]).is_err());
    }

    #[test]
    fn setters_clamp_and_touch_only_their_byte() {
        let mut b = SettingsBlock::from_bytes(&[0xAA; 64]).unwrap();
        b.set_brightness(200);
        assert_eq!(b.brightness(), MAX_BRIGHTNESS);
        let changed: Vec<usize> = b.as_bytes().iter().enumerate().filter(|(_, v)| **v != 0xAA).map(|(i, _)| i).collect();
        assert_eq!(changed, vec![offset::BRIGHTNESS]);
    }

    #[test]
    fn clock_round_trips_as_bcd() {
        let mut b = block(48);
        let t = ClockTime { year: 2026, month: 12, day: 6, weekday: 0, hour: 23, minute: 59, second: 8 };
        b.set_clock(t);
        assert_eq!(&b.as_bytes()[35..42], &[0x08, 0x59, 0x23, 0x00, 0x06, 0x12, 0x26]);
        assert_eq!(b.clock(), Some(t));
    }

    #[test]
    fn unset_clock_reads_as_none() {
        let b = SettingsBlock::from_bytes(&[0xFF; 48]).unwrap();
        assert_eq!(b.clock(), None);
    }

    #[test]
    fn frame_delay_has_a_floor() {
        let mut b = block(48);
        b.set_frame_delay_ms(10);
        assert_eq!(b.frame_delay_ms(), MIN_FRAME_DELAY_MS);
        b.set_frame_delay_ms(1000);
        assert_eq!(&b.as_bytes()[43..45], &[0xE8, 0x03]);
    }

    #[test]
    fn rainbow_writes_ff_and_keeps_existing_nonzero() {
        let mut b = block(48);
        b.set_rainbow(true);
        assert_eq!(b.as_bytes()[5], 0xFF);
        let mut raw = vec![0; 48];
        raw[5] = 1;
        let mut b = SettingsBlock::from_bytes(&raw).unwrap();
        b.set_rainbow(true);
        assert_eq!(b.as_bytes()[5], 1, "already on: unchanged");
    }

    #[test]
    fn via_protocol_repair() {
        let mut b = block(48);
        assert_eq!(b.via_protocol(), None);
        assert!(!b.repair_via_protocol());

        let mut raw = vec![0; 64];
        raw[0x31] = 0xFF;
        let mut b = SettingsBlock::from_bytes(&raw).unwrap();
        assert!(b.repair_via_protocol());
        assert_eq!(b.via_protocol(), Some(VIA_PROTOCOL_V3));

        raw[0x31] = VIA_PROTOCOL_V2;
        let mut b = SettingsBlock::from_bytes(&raw).unwrap();
        assert!(!b.repair_via_protocol());
    }
}
