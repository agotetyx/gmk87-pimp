//! HID transport for the Zuoya GMK87: finding the Keyboard and moving bytes.
//! Protocol decisions live in `gmk87-protocol`; this crate only executes them.

pub mod channel;
pub mod discover;

pub use channel::{ChannelError, ReportIo, VendorChannel, ViaChannel};
pub use discover::{discover, Discovery, DiscoveryError, Interface, KeyboardFound};
