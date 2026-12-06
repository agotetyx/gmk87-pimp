//! Pure protocol code for the Zuoya GMK87: device recognition, packets, the Settings Block and
//! command sequences. No USB or I/O lives here (ADR 0001); see docs/protocol.md.

pub mod device;
pub mod frames;
pub mod keycodes;
pub mod keymap;
pub mod sequence;
pub mod settings;
pub mod vendor;
pub mod via;
