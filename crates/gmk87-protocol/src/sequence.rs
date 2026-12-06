//! Complete command sequences, as plain lists of packets. The HID layer only executes them.
//! Each sequence matches the vendor app's captured traffic (tests/golden.rs).

use crate::frames::{self, FrameError};
use crate::settings::{SettingsBlock, LONG_LEN, SHORT_LEN};
use crate::vendor::{self, Command, Packet, MAX_PAYLOAD};

pub use crate::settings::ClockTime;

/// How long to wait for a reply before giving up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Normal reply wait (5 s).
    Normal,
    /// Short wait used to probe for the extra 16 bytes of a 64-byte Settings Block (1 s).
    Probe,
    /// Start Upload: the Keyboard erases flash for every Frame before it replies, which takes
    /// far longer than 5 s for a full Upload (the vendor's reference uploader waits 50 s per reply).
    /// Also used for the Upload's final commit.
    Erase,
}

/// One packet to send, and what to expect back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub packet: Packet,
    pub command: Command,
    /// Pause before sending. The reference tools wait 100 ms before every commit.
    pub pause_before_ms: u64,
    pub wait: Wait,
}

impl Step {
    fn new(command: Command, payload: &[u8], position: u32) -> Self {
        let packet = vendor::packet(command, payload, position).expect("sequence builds valid packets");
        let pause_before_ms = if command == Command::Commit { 100 } else { 0 };
        let wait = if command == Command::StartUpload { Wait::Erase } else { Wait::Normal };
        Self { packet, command, pause_before_ms, wait }
    }

    fn probing(mut self) -> Self {
        self.wait = Wait::Probe;
        self
    }
}

/// Reads the Settings Block. Replies to the `ReadSettings` steps that carry 4 bytes hold the data,
/// in order. For `len == 64`, the last four reads use [`Wait::Probe`]: if they time out the
/// firmware has a 48-byte block (V0104 line).
pub fn read_settings(len: usize) -> Vec<Step> {
    assert!(len == SHORT_LEN || len == LONG_LEN, "settings block is 48 or 64 bytes");
    let mut steps = vec![Step::new(Command::Begin, &[], 0)];
    steps.extend((0..9).map(|i| Step::new(Command::PrepareRead, &[0; 4], i * 4)));
    steps.push(Step::new(Command::PrepareRead, &[0], 36));
    steps.push(Step::new(Command::Commit, &[], 0));
    steps.push(Step::new(Command::ReadSettings, &[0], 0));
    for pos in (0..len as u32).step_by(4) {
        let step = Step::new(Command::ReadSettings, &[0; 4], pos);
        steps.push(if pos as usize >= SHORT_LEN { step.probing() } else { step });
    }
    steps
}

/// Whether a reply to `step` carries Settings Block data.
pub fn is_settings_data(step: &Step) -> bool {
    step.command == Command::ReadSettings && step.packet[4] == 4
}

/// Writes the whole Settings Block, repairing a damaged VIA protocol selector on the way.
pub fn write_settings(block: &SettingsBlock) -> Vec<Step> {
    let mut block = block.clone();
    block.repair_via_protocol();
    let raw = block.as_bytes();
    let mut steps = vec![Step::new(Command::Begin, &[], 0)];
    for (i, chunk) in raw.chunks(MAX_PAYLOAD).enumerate() {
        steps.push(Step::new(Command::WriteSettings, chunk, (i * MAX_PAYLOAD) as u32));
    }
    steps.push(Step::new(Command::Commit, &[], 0));
    steps
}

/// Replaces both Slots. `block` should already hold the wanted Screen Source, frame delay and clock;
/// the frame counts are set here from the Slots. Order as the vendor app sends it:
/// `01`, write settings (`01 06… 02`), `23`, `21` × N, `02`.
pub fn upload(block: &SettingsBlock, slot1: &[Vec<u8>], slot2: &[Vec<u8>]) -> Result<Vec<Step>, FrameError> {
    let data = frames::stream(slot1, slot2)?;
    let mut block = block.clone();
    block.set_slot_frames(slot1.len() as u8, slot2.len() as u8);

    let mut steps = vec![Step::new(Command::Begin, &[], 0)];
    steps.extend(write_settings(&block));
    steps.push(Step::new(Command::StartUpload, &[], 0));
    for (i, chunk) in data.chunks(MAX_PAYLOAD).enumerate() {
        steps.push(Step::new(Command::FrameData, chunk, (i * MAX_PAYLOAD) as u32));
    }
    // The final commit may also wait on flash; waiting longer costs nothing.
    let mut commit = Step::new(Command::Commit, &[], 0);
    commit.wait = Wait::Erase;
    steps.push(commit);
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_block_write_is_56_plus_8() {
        let block = SettingsBlock::from_bytes(&[0; LONG_LEN]).unwrap();
        let steps = write_settings(&block);
        let lens: Vec<_> = steps.iter().map(|s| (s.command, s.packet[4], s.packet[5])).collect();
        assert_eq!(
            lens,
            vec![(Command::Begin, 0, 0), (Command::WriteSettings, 56, 0), (Command::WriteSettings, 8, 56), (Command::Commit, 0, 0)]
        );
    }

    #[test]
    fn write_repairs_damaged_via_selector() {
        let mut raw = vec![0; LONG_LEN];
        raw[0x31] = 0xFF;
        let steps = write_settings(&SettingsBlock::from_bytes(&raw).unwrap());
        // byte 0x31 (49) of the block is in the first 56-byte chunk
        assert_eq!(steps[1].packet[8 + 0x31], 11);
    }

    #[test]
    fn long_read_probes_the_extra_bytes() {
        let steps = read_settings(LONG_LEN);
        let data: Vec<_> = steps.iter().filter(|s| is_settings_data(s)).collect();
        assert_eq!(data.len(), 16);
        assert!(data[..12].iter().all(|s| s.wait == Wait::Normal));
        assert!(data[12..].iter().all(|s| s.wait == Wait::Probe));
    }

    #[test]
    fn commits_pause_first() {
        assert!(read_settings(SHORT_LEN).iter().all(|s| (s.command == Command::Commit) == (s.pause_before_ms == 100)));
    }

    #[test]
    fn upload_sets_frame_counts() {
        let block = SettingsBlock::from_bytes(&[0; SHORT_LEN]).unwrap();
        let f = vec![0; frames::FRAME_BYTES];
        let steps = upload(&block, &[f.clone(), f.clone()], &[f]).unwrap();
        let write = &steps[2];
        assert_eq!(write.command, Command::WriteSettings);
        assert_eq!((write.packet[8 + 34], write.packet[8 + 46]), (2, 1));
    }

    #[test]
    fn start_upload_waits_for_the_erase() {
        let block = SettingsBlock::from_bytes(&[0; LONG_LEN]).unwrap();
        let frame = vec![0u8; crate::frames::FRAME_BYTES];
        let steps = upload(&block, &[frame], &[]).unwrap();
        let last = steps.len() - 1;
        for (i, s) in steps.iter().enumerate() {
            let expected = if s.command == Command::StartUpload || i == last { Wait::Erase } else { Wait::Normal };
            assert_eq!(s.wait, expected, "step {i} {:?}", s.command);
        }
    }
}
