//! Talking to the two allowed interfaces. Every byte sent is built by `gmk87-protocol`.

use std::thread::sleep;
use std::time::{Duration, Instant};

use gmk87_protocol::sequence::{Step, Wait};
use gmk87_protocol::settings::{SettingsBlock, SHORT_LEN};
use gmk87_protocol::vendor::{Reply, REPORT_LEN as VENDOR_REPORT_LEN};
use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{self, KeyChange, Keymap};
use gmk87_protocol::{sequence, via};

const NORMAL_WAIT: Duration = Duration::from_secs(5);
const PROBE_WAIT: Duration = Duration::from_secs(1);
/// Erasing flash for 86 Frames: generous, like the reference uploader's 50 s per reply.
const ERASE_WAIT: Duration = Duration::from_secs(120);
const VIA_WAIT: Duration = Duration::from_millis(600);

#[derive(Debug)]
pub enum ChannelError {
    Hid(String),
    /// No matching reply in time.
    Timeout { command: u8, position: u32 },
    /// The Keyboard reported failure (reply byte 7).
    Rejected { command: u8, position: u32 },
    Via(via::ReplyError),
    Settings(String),
    Keymap(String),
}

impl std::fmt::Display for ChannelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Hid(e) => write!(f, "HID error: {e}"),
            Self::Timeout { command, position } => write!(f, "no reply to command {command:#04x} at position {position}"),
            Self::Rejected { command, position } => write!(f, "the Keyboard rejected command {command:#04x} at position {position}"),
            Self::Via(e) => write!(f, "{e}"),
            Self::Settings(e) => write!(f, "{e}"),
            Self::Keymap(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ChannelError {}

impl From<hidapi::HidError> for ChannelError {
    fn from(e: hidapi::HidError) -> Self {
        Self::Hid(e.to_string())
    }
}

/// Raw report I/O, so the step runner can be tested with a fake Keyboard.
pub trait ReportIo {
    fn write(&mut self, report: &[u8]) -> Result<(), ChannelError>;
    /// Reads one input report, or `None` on timeout.
    fn read(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, ChannelError>;
}

impl ReportIo for hidapi::HidDevice {
    fn write(&mut self, report: &[u8]) -> Result<(), ChannelError> {
        hidapi::HidDevice::write(self, report)?;
        Ok(())
    }

    fn read(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, ChannelError> {
        let mut buf = [0u8; 65];
        let ms = i32::try_from(timeout.as_millis()).unwrap_or(i32::MAX);
        let n = self.read_timeout(&mut buf, ms)?;
        Ok((n > 0).then(|| buf[..n].to_vec()))
    }
}

/// The Vendor Channel (`0xFF1C`).
pub struct VendorChannel<Io: ReportIo> {
    io: Io,
}

impl<Io: ReportIo> VendorChannel<Io> {
    pub fn new(io: Io) -> Self {
        Self { io }
    }

    /// Throws away stale input reports (e.g. replies meant for another program).
    fn drain(&mut self) -> Result<(), ChannelError> {
        while self.io.read(Duration::from_millis(20))?.is_some() {}
        Ok(())
    }

    /// Sends one step and waits for the reply that echoes its command.
    fn run_step(&mut self, step: &Step) -> Result<Reply, ChannelError> {
        if step.pause_before_ms > 0 {
            sleep(Duration::from_millis(step.pause_before_ms));
        }
        self.io.write(&step.packet)?;
        let position = u32::from_le_bytes([step.packet[5], step.packet[6], step.packet[7], 0]);
        let command = step.command as u8;
        let wait = match step.wait {
            Wait::Normal => NORMAL_WAIT,
            Wait::Probe => PROBE_WAIT,
            Wait::Erase => ERASE_WAIT,
        };
        let started = Instant::now();
        let deadline = Instant::now() + wait;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            let Some(report) = self.io.read(left)? else { break };
            match Reply::parse(&report) {
                Some(reply) if reply.answers(step.command) => {
                    if reply.is_error() {
                        return Err(ChannelError::Rejected { command, position });
                    }
                    if started.elapsed() > Duration::from_secs(1) {
                        eprintln!("[gmk87] command {command:#04x} took {} ms", started.elapsed().as_millis());
                    }
                    return Ok(reply);
                }
                _ => continue, // a reply for something else: keep reading
            }
        }
        Err(ChannelError::Timeout { command, position })
    }

    /// Runs a whole sequence, reporting progress as (done, total).
    pub fn run(&mut self, steps: &[Step], mut progress: impl FnMut(usize, usize)) -> Result<Vec<Reply>, ChannelError> {
        self.drain()?;
        let mut replies = Vec::with_capacity(steps.len());
        for (i, step) in steps.iter().enumerate() {
            replies.push(self.run_step(step)?);
            progress(i + 1, steps.len());
        }
        Ok(replies)
    }

    /// Reads the Settings Block. Tries 64 bytes; if the extra 16 don't answer, it's a 48-byte block.
    pub fn read_settings(&mut self, len: usize) -> Result<SettingsBlock, ChannelError> {
        let steps = sequence::read_settings(len);
        self.drain()?;
        let mut data = Vec::with_capacity(len);
        for step in &steps {
            match self.run_step(step) {
                Ok(reply) if sequence::is_settings_data(step) => data.extend_from_slice(&reply.data),
                Ok(_) => {}
                Err(ChannelError::Timeout { .. }) if step.wait == Wait::Probe && data.len() >= SHORT_LEN => {
                    data.truncate(SHORT_LEN);
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        SettingsBlock::from_bytes(&data).map_err(|e| ChannelError::Settings(e.to_string()))
    }

    /// Writes the whole Settings Block.
    pub fn write_settings(&mut self, block: &SettingsBlock) -> Result<(), ChannelError> {
        self.run(&sequence::write_settings(block), |_, _| {})?;
        Ok(())
    }

    /// Replaces both Slots. `block` should be freshly read; its frame counts are set from the
    /// Slots. Frames are 64 KiB each (`gmk87_render::encode`). Reports progress as (done, total).
    pub fn upload(
        &mut self,
        block: &SettingsBlock,
        slot1: &[Vec<u8>],
        slot2: &[Vec<u8>],
        progress: impl FnMut(usize, usize),
    ) -> Result<(), ChannelError> {
        let steps = sequence::upload(block, slot1, slot2).map_err(|e| ChannelError::Settings(e.to_string()))?;
        self.run(&steps, progress)?;
        Ok(())
    }
}

/// Report length of vendor output reports, for sanity checks by callers.
pub const VENDOR_REPORT: usize = VENDOR_REPORT_LEN;

/// The VIA Channel (`0xFF60`).
pub struct ViaChannel<Io: ReportIo> {
    io: Io,
}

impl<Io: ReportIo> ViaChannel<Io> {
    pub fn new(io: Io) -> Self {
        Self { io }
    }

    /// Sends one request and returns the checked 32-byte reply.
    pub fn transact(&mut self, req: &via::Request) -> Result<Vec<u8>, ChannelError> {
        while self.io.read(Duration::from_millis(10))?.is_some() {}
        let mut report = Vec::with_capacity(via::REPORT_LEN + 1);
        report.push(0x00); // report ID
        report.extend_from_slice(&req.data);
        self.io.write(&report)?;
        let reply = self.io.read(VIA_WAIT)?.ok_or(ChannelError::Timeout { command: req.command as u8, position: 0 })?;
        // Some platforms hand back the report ID byte; strip it.
        let reply = if reply.len() == via::REPORT_LEN + 1 && reply[0] == 0 { reply[1..].to_vec() } else { reply };
        via::check_reply(req, &reply).map_err(ChannelError::Via)?;
        Ok(reply)
    }

    pub fn protocol_version(&mut self) -> Result<u16, ChannelError> {
        let reply = self.transact(&via::get_protocol_version())?;
        Ok(via::parse_protocol_version(&reply))
    }

    pub fn layer_count(&mut self) -> Result<u8, ChannelError> {
        let reply = self.transact(&via::get_layer_count())?;
        Ok(via::parse_layer_count(&reply))
    }

    /// Reads all four Layers (35 small reads). Refuses a Keyboard that reports another Layer count.
    pub fn read_keymap(&mut self, mut progress: impl FnMut(usize, usize)) -> Result<Keymap, ChannelError> {
        let layers = self.layer_count()?;
        if layers != keymap::LAYERS {
            return Err(ChannelError::Keymap(format!("the Keyboard reports {layers} Layers, expected {}", keymap::LAYERS)));
        }
        let mut buf = Vec::with_capacity(keymap::BUFFER_LEN);
        for (offset, size) in keymap::read_chunks() {
            let reply = self.transact(&via::get_keymap_buffer(offset, size))?;
            let chunk = via::parse_keymap_chunk(&reply, offset, size)
                .ok_or_else(|| ChannelError::Keymap(format!("keymap read answered the wrong offset (asked {offset})")))?;
            buf.extend_from_slice(chunk);
            progress(buf.len(), keymap::BUFFER_LEN);
        }
        Keymap::from_buffer(&buf).map_err(|e| ChannelError::Keymap(e.to_string()))
    }

    /// WRITES one key. The firmware saves it immediately. The bootloader key is refused.
    pub fn set_keycode(&mut self, numbering: Numbering, change: KeyChange) -> Result<(), ChannelError> {
        let KeyChange { pos, code } = change;
        if numbering.is_forbidden(code) {
            return Err(ChannelError::Keymap(format!("refusing to write {} (ADR 0003)", numbering.label(code))));
        }
        if pos.layer >= keymap::LAYERS || pos.row >= keymap::ROWS || pos.col >= keymap::COLS {
            return Err(ChannelError::Keymap(format!("key position {pos:?} is outside the keymap")));
        }
        self.transact(&via::set_keycode(pos.layer, pos.row, pos.col, code))?;
        Ok(())
    }

    /// Reads one V0112 lighting value from VIA custom channel 3 (read-only).
    pub fn get_lighting(&mut self, value: via::LightingValue) -> Result<Vec<u8>, ChannelError> {
        let len = if value == via::LightingValue::Color { 2 } else { 1 };
        let reply = self.transact(&via::get_lighting(value))?;
        Ok(via::parse_custom_value(&reply, len).to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// A fake Keyboard that answers every vendor packet like the real one: echo bytes 0..8,
    /// with Settings Block data for reads.
    struct FakeKeyboard {
        settings: Vec<u8>,
        sent: Vec<Vec<u8>>,
        pending: VecDeque<Vec<u8>>,
        settings_len: usize,
    }

    impl ReportIo for FakeKeyboard {
        fn write(&mut self, report: &[u8]) -> Result<(), ChannelError> {
            self.sent.push(report.to_vec());
            let mut reply = report[..8].to_vec();
            let pos = report[5] as usize;
            if report[3] == 0x05 && report[4] == 4 {
                if pos >= self.settings_len {
                    return Ok(()); // firmware without the extra bytes stays silent
                }
                reply[4..8].copy_from_slice(&self.settings[pos..pos + 4]);
            }
            self.pending.push_back(reply);
            Ok(())
        }

        fn read(&mut self, _timeout: Duration) -> Result<Option<Vec<u8>>, ChannelError> {
            Ok(self.pending.pop_front())
        }
    }

    fn fake(len: usize) -> FakeKeyboard {
        FakeKeyboard { settings: (0..64).collect(), sent: vec![], pending: VecDeque::new(), settings_len: len }
    }

    #[test]
    fn reads_a_64_byte_block() {
        let mut ch = VendorChannel::new(fake(64));
        let block = ch.read_settings(64).unwrap();
        assert_eq!(block.as_bytes(), (0..64).collect::<Vec<u8>>().as_slice());
    }

    #[test]
    fn falls_back_to_48_bytes_when_extra_reads_are_silent() {
        let mut ch = VendorChannel::new(fake(48));
        let block = ch.read_settings(64).unwrap();
        assert_eq!(block.len(), 48);
    }

    #[test]
    fn every_sent_packet_is_on_the_allow_list() {
        let mut ch = VendorChannel::new(fake(64));
        let block = ch.read_settings(64).unwrap();
        ch.write_settings(&block).unwrap();
        for p in &ch.io.sent {
            assert!(gmk87_protocol::vendor::Command::try_from(p[3]).is_ok());
        }
    }

    /// A fake VIA interface holding a keymap buffer.
    struct FakeVia {
        buf: Vec<u8>,
        pending: VecDeque<Vec<u8>>,
        writes: usize,
    }

    impl ReportIo for FakeVia {
        fn write(&mut self, report: &[u8]) -> Result<(), ChannelError> {
            let d = &report[1..];
            let mut reply = d.to_vec();
            match d[0] {
                0x11 => reply[1] = 4,
                0x12 => {
                    let off = usize::from(u16::from_be_bytes([d[1], d[2]]));
                    let n = usize::from(d[3]);
                    reply[4..4 + n].copy_from_slice(&self.buf[off..off + n]);
                }
                0x05 => {
                    let i = ((usize::from(d[1]) * 8 + usize::from(d[2])) * 15 + usize::from(d[3])) * 2;
                    self.buf[i] = d[4];
                    self.buf[i + 1] = d[5];
                    self.writes += 1;
                }
                _ => unreachable!("unexpected VIA command {:#04x}", d[0]),
            }
            self.pending.push_back(reply);
            Ok(())
        }

        fn read(&mut self, _timeout: Duration) -> Result<Option<Vec<u8>>, ChannelError> {
            Ok(self.pending.pop_front())
        }
    }

    #[test]
    fn reads_and_writes_the_keymap() {
        use gmk87_protocol::keymap::KeyPos;
        let buf: Vec<u8> = (0..keymap::BUFFER_LEN).map(|i| i as u8).collect();
        let mut via = ViaChannel::new(FakeVia { buf: buf.clone(), pending: VecDeque::new(), writes: 0 });
        let map = via.read_keymap(|_, _| {}).unwrap();
        assert_eq!(map.to_buffer(), buf);

        let pos = KeyPos { layer: 3, row: 2, col: 5 };
        via.set_keycode(Numbering::Modern, KeyChange { pos, code: 0x0029 }).unwrap();
        assert_eq!(via.read_keymap(|_, _| {}).unwrap().get(pos).unwrap(), 0x0029);

        let refused = via.set_keycode(Numbering::Modern, KeyChange { pos, code: 0x7C00 });
        assert!(matches!(refused, Err(ChannelError::Keymap(_))));
        assert_eq!(via.io.writes, 1, "the bootloader key never reaches the Keyboard");
    }
}
