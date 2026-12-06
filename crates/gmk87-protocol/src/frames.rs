//! Screen Frame layout for Uploads. See docs/protocol.md §5.
//! Pixel encoding (RGB565) lives in `gmk87-render`; this module only checks sizes and limits.

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 135;
/// Bytes of pixel data in one Frame (RGB565).
pub const PIXEL_BYTES: usize = WIDTH * HEIGHT * 2;
/// Bytes one Frame occupies in the Upload stream: pixel data padded to 64 KiB.
pub const FRAME_BYTES: usize = (PIXEL_BYTES + 0x7FFF) & !0x7FFF;
/// The app's cap on Frames across both Slots: the owner's Keyboard was seen running 30 + 56
/// (ADR 0003). Higher may work but is untested.
pub const MAX_TOTAL_FRAMES: usize = 86;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    WrongFrameSize { slot: u8, index: usize, len: usize },
    TooManyFrames(usize),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongFrameSize { slot, index, len } => {
                write!(f, "slot {slot} frame {index} is {len} bytes, expected {FRAME_BYTES}")
            }
            Self::TooManyFrames(n) => write!(f, "{n} frames in total; the limit is {MAX_TOTAL_FRAMES}"),
        }
    }
}

impl std::error::Error for FrameError {}

/// Checks both Slots and returns the Upload stream: Slot 1 Frames, then Slot 2 Frames.
pub fn stream(slot1: &[Vec<u8>], slot2: &[Vec<u8>]) -> Result<Vec<u8>, FrameError> {
    let total = slot1.len() + slot2.len();
    if total > MAX_TOTAL_FRAMES {
        return Err(FrameError::TooManyFrames(total));
    }
    let mut out = Vec::with_capacity(total * FRAME_BYTES);
    for (slot, frames) in [(1u8, slot1), (2u8, slot2)] {
        for (index, frame) in frames.iter().enumerate() {
            if frame.len() != FRAME_BYTES {
                return Err(FrameError::WrongFrameSize { slot, index, len: frame.len() });
            }
            out.extend_from_slice(frame);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_is_padded_to_64_kib() {
        assert_eq!(PIXEL_BYTES, 64_800);
        assert_eq!(FRAME_BYTES, 65_536);
    }

    #[test]
    fn stream_orders_slot1_then_slot2() {
        let s = stream(&[vec![1; FRAME_BYTES]], &[vec![2; FRAME_BYTES]]).unwrap();
        assert_eq!((s[0], s[FRAME_BYTES]), (1, 2));
    }

    #[test]
    fn limits_are_enforced() {
        let f = || vec![0; FRAME_BYTES];
        assert_eq!(stream(&vec![f(); 30], &vec![f(); 57]), Err(FrameError::TooManyFrames(87)));
        assert!(stream(&vec![f(); 20], &vec![f(); 16]).is_ok());
        assert!(matches!(stream(&[vec![0; 10]], &[]), Err(FrameError::WrongFrameSize { slot: 1, index: 0, len: 10 })));
    }
}
