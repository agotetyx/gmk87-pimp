//! The device worker: one thread owns all HID access, so commands never overlap on the wire.
//! It polls for plug/unplug by listing devices (which sends nothing), and on connect runs the
//! approved handshake: VIA version, Settings Block read, clock sync.
//!
//! Over the 2.4 GHz Receiver only the VIA interface is opened (ADR 0003): the handshake is the
//! VIA version alone, and Key Lighting is written through VIA without reading it back (VIA
//! lighting reads over the Receiver are wrong, protocol.md §7b).

use std::ffi::CString;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use chrono::{Datelike, Local, Timelike};
use gmk87_hid::{discover, ChannelError, VendorChannel, ViaChannel};
use gmk87_protocol::device::{access, needs_selector_repair, Access, FirmwareLine};
use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{KeyChange, Keymap, LAYOUT};
use gmk87_protocol::settings::{self as block_limits, ClockTime, ScreenSource, SettingsBlock};
use gmk87_protocol::via::{self, LightingValue};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};

const POLL_INTERVAL: Duration = Duration::from_millis(1500);
/// Automatic clock sync on connect happens at most this often: every write erases a flash page,
/// and a flaky cable or hub can make the Keyboard reconnect every few seconds.
const AUTO_SYNC_EVERY: Duration = Duration::from_secs(30 * 60);
/// Reconnects within [`STORM_WINDOW`] that mark the connection unstable. While unstable the app
/// refuses to write (a write landing on a drop is lost, seen at Gate C).
const STORM_RECONNECTS: usize = 3;
const STORM_WINDOW: Duration = Duration::from_secs(60);

/// What the UI shows about the Keyboard.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "state", rename_all = "camelCase")]
#[allow(clippy::large_enum_variant)] // published a few times a minute at most
pub enum DeviceStatus {
    /// Nothing found.
    Disconnected,
    /// The Keyboard is on Bluetooth: recognised, but nothing can be sent to it.
    Bluetooth { slot: u8 },
    /// The Keyboard, by cable or through the 2.4 GHz Receiver.
    #[serde(rename_all = "camelCase")]
    Connected {
        link: Link,
        /// The Keyboard's firmware by cable; "2.4 GHz" through the Receiver (whose version is its own).
        firmware: String,
        via_protocol: Option<u16>,
        writable: bool,
        selector_repaired: bool,
        settings: Option<SettingsView>,
        last_clock_sync: Option<String>,
        unstable: bool,
        busy: bool,
        upload: Option<UploadProgress>,
        error: Option<String>,
    },
}

/// How the app reaches the Keyboard.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    Cable,
    Receiver,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UploadProgress {
    pub done: usize,
    pub total: usize,
}

/// The Settings Block, decoded for the UI.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub effect: u8,
    pub brightness: u8,
    pub speed: u8,
    pub reverse_direction: bool,
    pub rainbow: bool,
    pub color: [u8; 3],
    pub win_lock: bool,
    pub logo_mode: u8,
    pub logo_brightness: u8,
    pub logo_rainbow: bool,
    pub logo_color: u8,
    pub screen_source: String,
    pub slot_frames: [u8; 2],
    pub frame_delay_ms: u16,
    pub stored_clock: Option<String>,
    pub raw_hex: String,
}

impl From<&SettingsBlock> for SettingsView {
    fn from(b: &SettingsBlock) -> Self {
        let (s1, s2) = b.slot_frames();
        Self {
            effect: b.effect(),
            brightness: b.brightness(),
            speed: b.speed(),
            reverse_direction: b.reverse_direction(),
            rainbow: b.rainbow(),
            color: b.color(),
            win_lock: b.win_lock(),
            logo_mode: b.logo_mode(),
            logo_brightness: b.logo_brightness(),
            logo_rainbow: b.logo_rainbow(),
            logo_color: b.logo_color(),
            screen_source: match b.screen_source() {
                ScreenSource::BuiltInClock => "clock".into(),
                ScreenSource::Slot1 => "slot1".into(),
                ScreenSource::Slot2 => "slot2".into(),
                ScreenSource::Other(v) => format!("unknown({v})"),
            },
            slot_frames: [s1, s2],
            frame_delay_ms: b.frame_delay_ms(),
            stored_clock: b.clock().map(|c| {
                format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", c.year, c.month, c.day, c.hour, c.minute, c.second)
            }),
            raw_hex: b.as_bytes().iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" "),
        }
    }
}

/// Lighting and Win-lock changes from the UI. Unset fields keep the Keyboard's current value.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub effect: Option<u8>,
    pub brightness: Option<u8>,
    pub speed: Option<u8>,
    pub reverse_direction: Option<bool>,
    pub rainbow: Option<bool>,
    pub color: Option<[u8; 3]>,
    pub win_lock: Option<bool>,
    pub logo_mode: Option<u8>,
    pub logo_brightness: Option<u8>,
    pub logo_rainbow: Option<bool>,
    pub logo_color: Option<u8>,
    /// "clock", "slot1" or "slot2".
    pub screen_source: Option<String>,
    pub frame_delay_ms: Option<u16>,
}

fn parse_source(s: &str) -> Option<ScreenSource> {
    match s {
        "clock" => Some(ScreenSource::BuiltInClock),
        "slot1" => Some(ScreenSource::Slot1),
        "slot2" => Some(ScreenSource::Slot2),
        _ => None,
    }
}

impl SettingsPatch {
    fn apply(&self, b: &mut SettingsBlock) {
        if let Some(v) = self.effect { b.set_effect(v) }
        if let Some(v) = self.brightness { b.set_brightness(v) }
        if let Some(v) = self.speed { b.set_speed(v) }
        if let Some(v) = self.reverse_direction { b.set_reverse_direction(v) }
        if let Some(v) = self.rainbow { b.set_rainbow(v) }
        if let Some(v) = self.color { b.set_color(v) }
        if let Some(v) = self.win_lock { b.set_win_lock(v) }
        if let Some(v) = self.logo_mode { b.set_logo_mode(v) }
        if let Some(v) = self.logo_brightness { b.set_logo_brightness(v) }
        if let Some(v) = self.logo_rainbow { b.set_logo_rainbow(v) }
        if let Some(v) = self.logo_color { b.set_logo_color(v) }
        if let Some(v) = self.screen_source.as_deref().and_then(parse_source) { b.set_screen_source(v) }
        if let Some(v) = self.frame_delay_ms { b.set_frame_delay_ms(v) }
    }
}

/// A full Upload: both Slots' Frames (encoded, 64 KiB each) and the settings to go with them.
pub struct UploadJob {
    pub slot1: Vec<Vec<u8>>,
    pub slot2: Vec<Vec<u8>>,
    pub settings: SettingsPatch,
    /// Called with the outcome, once the Upload has been checked.
    pub done: Box<dyn FnOnce(Result<(), String>) + Send>,
}

/// The VIA protocol and the Keymap as read back, or a message for the user.
pub type KeymapResult = Result<(u16, Keymap), String>;

/// Read the Keymap, after first writing `writes` (empty for a plain read).
pub struct KeymapJob {
    pub writes: Vec<KeyChange>,
    /// Allow a result with no Fn Key on Layer 0 (the user confirmed).
    pub allow_no_fn: bool,
    /// Called with the VIA protocol and the Keymap as read back.
    pub done: Box<dyn FnOnce(KeymapResult) + Send>,
}

/// Requests the UI can make of the worker.
pub enum Request {
    Refresh,
    SyncClock,
    Apply(SettingsPatch),
    Upload(UploadJob),
    Keymap(KeymapJob),
}

/// Handle used by Tauri commands.
#[derive(Clone)]
pub struct DeviceHandle {
    tx: Sender<Request>,
}

impl DeviceHandle {
    pub fn send(&self, r: Request) {
        let _ = self.tx.send(r);
    }
}

struct Session {
    link: Link,
    key: (u16, String),
    via_path: Option<String>,
    line: Option<FirmwareLine>,
    vendor: Option<VendorChannel<HidDevice>>,
    via_protocol: Option<u16>,
    selector_repaired: bool,
    settings: Option<SettingsBlock>,
    last_clock_sync: Option<String>,
    unstable: bool,
    error: Option<String>,
    firmware: String,
}

impl Session {
    /// The key numbering, when the VIA protocol is one the app knows.
    fn numbering(&self) -> Option<Numbering> {
        self.via_protocol.and_then(Numbering::for_protocol)
    }

    /// Cable: a supported firmware line. Receiver: VIA answered with a known protocol.
    fn writable(&self) -> bool {
        match self.link {
            Link::Cable => self.line.is_some(),
            Link::Receiver => self.numbering().is_some(),
        }
    }

    fn status(&self) -> DeviceStatus {
        DeviceStatus::Connected {
            link: self.link,
            firmware: self.firmware.clone(),
            via_protocol: self.via_protocol,
            writable: self.writable(),
            selector_repaired: self.selector_repaired,
            settings: self.settings.as_ref().map(SettingsView::from),
            last_clock_sync: self.last_clock_sync.clone(),
            unstable: self.unstable,
            busy: false,
            upload: None,
            error: self.error.clone(),
        }
    }
}

fn now_as_clock() -> ClockTime {
    let now = Local::now();
    ClockTime {
        year: now.year() as u16,
        month: now.month() as u8,
        day: now.day() as u8,
        weekday: now.weekday().num_days_from_sunday() as u8,
        hour: now.hour() as u8,
        minute: now.minute() as u8,
        second: now.second() as u8,
    }
}

/// Starts the worker. `publish` is called with every status change.
pub fn start(publish: impl Fn(DeviceStatus) + Send + 'static) -> DeviceHandle {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("gmk87-device".into())
        .spawn(move || run(rx, publish))
        .expect("spawn device worker");
    DeviceHandle { tx }
}

fn run(rx: Receiver<Request>, publish: impl Fn(DeviceStatus)) {
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => {
            eprintln!("HID unavailable: {e}");
            return;
        }
    };
    let mut session: Option<Session> = None;
    let mut last = None;
    let mut last_auto_sync: Option<Instant> = None;
    let mut connects: Vec<Instant> = Vec::new();

    loop {
        let request = match rx.recv_timeout(POLL_INTERVAL) {
            Ok(r) => Some(r),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };

        // Show "working" while a request runs; the next status clears it.
        if request.is_some()
            && let Some(DeviceStatus::Connected { busy, .. }) = last.as_mut()
        {
            *busy = true;
            publish(last.clone().expect("just matched"));
        }
        let status = poll(&mut api, &mut session, &mut last_auto_sync, &mut connects, request, &publish);
        if last.as_ref() != Some(&status) {
            publish(status.clone());
            last = Some(status);
        }
    }
}

fn poll(
    api: &mut HidApi,
    session: &mut Option<Session>,
    last_auto_sync: &mut Option<Instant>,
    connects: &mut Vec<Instant>,
    request: Option<Request>,
    publish: &impl Fn(DeviceStatus),
) -> DeviceStatus {
    let found = match discover(api) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("{e}");
            return DeviceStatus::Disconnected;
        }
    };
    // The cable wins when both are plugged in: it reaches everything.
    let Some((kb, link)) = found.cable().map(|k| (k, Link::Cable)).or_else(|| found.receiver().map(|k| (k, Link::Receiver)))
    else {
        *session = None;
        match request {
            Some(Request::Upload(job)) => (job.done)(Err("The keyboard isn't connected by cable.".into())),
            Some(Request::Keymap(job)) => (job.done)(Err(match found.bluetooth_slot() {
                Some(_) => "The keymap can't be read over Bluetooth. Use the 2.4 GHz receiver or the cable.".into(),
                None => "The keyboard isn't connected.".into(),
            })),
            _ => {}
        }
        return match found.bluetooth_slot() {
            Some(slot) => DeviceStatus::Bluetooth { slot },
            None => DeviceStatus::Disconnected,
        };
    };

    let key = match link {
        Link::Cable => (kb.bcd_device, kb.vendor_path().unwrap_or_default().to_owned()),
        Link::Receiver => (kb.product_id, kb.via_path().unwrap_or_default().to_owned()),
    };
    if session.as_ref().map(|s| (s.link, &s.key)) != Some((link, &key)) {
        connects.retain(|t| t.elapsed() < STORM_WINDOW);
        connects.push(Instant::now());
        let unstable = connects.len() >= STORM_RECONNECTS;
        let auto_sync = !unstable && last_auto_sync.is_none_or(|t| t.elapsed() >= AUTO_SYNC_EVERY);
        let s = match link {
            Link::Cable => connect(api, kb, key, auto_sync, unstable),
            Link::Receiver => connect_receiver(api, kb, key, unstable),
        };
        if s.last_clock_sync.is_some() {
            *last_auto_sync = Some(Instant::now());
        }
        *session = Some(s);
    }
    let s = session.as_mut().expect("session just set");

    if s.link == Link::Receiver {
        match request {
            Some(Request::Refresh) => {
                s.error = None;
                s.via_protocol = None;
                match open(api, s.via_path.as_deref()).and_then(via_version) {
                    Ok(v) => s.via_protocol = Some(v),
                    Err(e) => s.error = Some(e),
                }
            }
            Some(Request::SyncClock) => s.error = Some(CABLE_ONLY.into()),
            Some(Request::Apply(patch)) => {
                s.error = None;
                if let Err(e) = apply_via(api, s, &patch) {
                    s.error = Some(e);
                }
            }
            Some(Request::Upload(job)) => (job.done)(Err("Screen uploads need the cable.".into())),
            Some(Request::Keymap(job)) => {
                let result = keymap_job(api, s, &job);
                (job.done)(result);
            }
            None => {}
        }
        return s.status();
    }

    match request {
        Some(Request::Refresh) => {
            s.error = None;
            refresh(s);
        }
        Some(Request::SyncClock) => {
            s.error = None;
            sync_clock(s);
        }
        Some(Request::Apply(patch)) => {
            s.error = None;
            apply(s, &patch);
        }
        Some(Request::Upload(job)) => {
            s.error = None;
            let result = upload(s, &job, publish);
            if let Err(e) = &result {
                s.error = Some(e.clone());
            }
            (job.done)(result);
        }
        Some(Request::Keymap(job)) => {
            let result = keymap_job(api, s, &job);
            (job.done)(result);
        }
        None => {}
    }
    s.status()
}

const CABLE_ONLY: &str = "That needs the cable: over 2.4 GHz the app can change only the keymap and Key Lighting effect, brightness, speed and colour.";

/// Asks for the VIA protocol version, with a message that fits the Receiver when it fails.
fn via_version(d: HidDevice) -> Result<u16, String> {
    ViaChannel::new(d).protocol_version().map_err(|e| match e {
        ChannelError::Timeout { .. } => {
            "The keyboard didn't answer through the receiver. Is it switched on and set to 2.4 GHz? Press a key to wake it, then refresh.".into()
        }
        e => e.to_string(),
    })
}

/// The Receiver handshake: one VIA version request (Gate F). Nothing else is read or written.
fn connect_receiver(api: &HidApi, kb: &gmk87_hid::KeyboardFound, key: (u16, String), unstable: bool) -> Session {
    let mut s = Session {
        link: Link::Receiver,
        key,
        via_path: kb.via_path().map(str::to_owned),
        line: None,
        vendor: None,
        via_protocol: None,
        selector_repaired: false,
        settings: None,
        last_clock_sync: None,
        unstable,
        error: None,
        firmware: "2.4 GHz".into(),
    };
    match open(api, kb.via_path()).and_then(via_version) {
        Ok(v) => s.via_protocol = Some(v),
        Err(e) => s.error = Some(e),
    }
    if s.via_protocol.is_some() && s.numbering().is_none() {
        s.error = Some(format!(
            "Through the receiver the keyboard reports VIA protocol {}, which this app doesn't know, so it won't change anything.",
            s.via_protocol.unwrap_or_default()
        ));
    }
    s
}

/// The Key Lighting values VIA carries (channel 3), in the order they're sent.
/// Anything else in the patch needs the vendor channel, which is cable-only.
fn via_lighting_writes(patch: &SettingsPatch) -> Result<Vec<(LightingValue, Vec<u8>)>, String> {
    let cable_only = patch.reverse_direction.is_some()
        || patch.rainbow.is_some()
        || patch.win_lock.is_some()
        || patch.logo_mode.is_some()
        || patch.logo_brightness.is_some()
        || patch.logo_rainbow.is_some()
        || patch.logo_color.is_some()
        || patch.screen_source.is_some()
        || patch.frame_delay_ms.is_some();
    if cable_only {
        return Err(CABLE_ONLY.into());
    }
    let mut out = Vec::new();
    if let Some(v) = patch.effect {
        out.push((LightingValue::Effect, vec![v.min(block_limits::MAX_EFFECT)]));
    }
    if let Some(v) = patch.brightness {
        out.push((LightingValue::Brightness, vec![v.min(block_limits::MAX_BRIGHTNESS)]));
    }
    if let Some(v) = patch.speed {
        out.push((LightingValue::Speed, vec![v.min(block_limits::MAX_SPEED)]));
    }
    if let Some(rgb) = patch.color {
        out.push((LightingValue::Color, via::hue_sat(rgb).to_vec()));
    }
    Ok(out)
}

/// WRITES Key Lighting through VIA (2.4 GHz), then saves. Nothing is read back: VIA lighting
/// reads over the Receiver don't match the Keyboard (protocol.md §7b).
fn apply_via(api: &HidApi, s: &mut Session, patch: &SettingsPatch) -> Result<(), String> {
    if !s.writable() {
        return Err("The keyboard didn't answer through the receiver yet. Refresh and try again.".into());
    }
    if s.unstable {
        return Err("The receiver keeps reconnecting, so changes are paused. Wait a minute.".into());
    }
    let writes = via_lighting_writes(patch)?;
    if writes.is_empty() {
        return Ok(());
    }
    let mut via = ViaChannel::new(open(api, s.via_path.as_deref())?);
    for (value, bytes) in &writes {
        via.transact(&via::set_lighting(*value, bytes)).map_err(|e| format!("Changing the lighting failed: {}", describe(&e)))?;
    }
    via.transact(&via::save_lighting()).map_err(|e| format!("Saving the lighting failed: {}", describe(&e)))?;
    Ok(())
}

fn open(api: &HidApi, path: Option<&str>) -> Result<HidDevice, String> {
    let path = path.ok_or("interface missing")?;
    let path = CString::new(path).map_err(|e| e.to_string())?;
    api.open_path(&path).map_err(|e| e.to_string())
}

/// The approved connect handshake: VIA version (Gate A), Settings Block read (Gate A),
/// clock sync with selector repair (Gate B) when `auto_sync` allows it.
fn connect(api: &HidApi, kb: &gmk87_hid::KeyboardFound, key: (u16, String), auto_sync: bool, unstable: bool) -> Session {
    let mut s = Session {
        link: Link::Cable,
        key,
        via_path: kb.via_path().map(str::to_owned),
        line: None,
        vendor: None,
        via_protocol: None,
        selector_repaired: false,
        settings: None,
        last_clock_sync: None,
        unstable,
        error: None,
        firmware: kb.firmware_label(),
    };

    match open(api, kb.via_path()).and_then(|d| ViaChannel::new(d).protocol_version().map_err(|e| e.to_string())) {
        Ok(v) => s.via_protocol = Some(v),
        Err(e) => s.error = Some(format!("VIA: {e}")),
    }
    if let Access::ReadWrite(line) = access(kb.bcd_device, s.via_protocol) {
        s.line = Some(line);
    }
    match open(api, kb.vendor_path()) {
        Ok(d) => s.vendor = Some(VendorChannel::new(d)),
        Err(e) => {
            s.error = Some(format!("vendor interface: {e}"));
            return s;
        }
    }
    refresh(&mut s);
    if s.line.is_some() {
        if let Some(block) = &s.settings {
            s.selector_repaired = needs_selector_repair(s.via_protocol, block);
        }
        // A damaged selector is repaired by any full write, so it overrides the rate limit.
        if auto_sync || (s.selector_repaired && !unstable) {
            sync_clock(&mut s);
        }
        if s.selector_repaired
            && let Ok(v) = open(api, kb.via_path()).and_then(|d| ViaChannel::new(d).protocol_version().map_err(|e| e.to_string()))
        {
            s.via_protocol = Some(v);
        }
    }
    s
}

fn refresh(s: &mut Session) {
    let len = s.line.map_or(64, FirmwareLine::settings_len);
    let Some(vendor) = s.vendor.as_mut() else { return };
    match vendor.read_settings(len) {
        Ok(block) => s.settings = Some(block),
        Err(e) => s.error = Some(describe(&e)),
    }
}

/// Read the Keyboard's live state, change it, write the whole block, read back.
/// The fresh read keeps changes made on the Keyboard itself (Fn shortcuts) since our last read.
fn write_with(s: &mut Session, change: impl FnOnce(&mut SettingsBlock)) -> Result<SettingsBlock, String> {
    if s.line.is_none() {
        return Err("This firmware is read-only in this version of the app.".into());
    }
    if s.unstable {
        return Err("The keyboard keeps reconnecting, so changes are paused. Check the cable (plug it straight into the computer, not a hub) and wait a minute.".into());
    }
    refresh(s);
    if let Some(e) = s.error.take() {
        return Err(e);
    }
    let (Some(vendor), Some(current)) = (s.vendor.as_mut(), s.settings.as_ref()) else {
        return Err("Settings not read yet.".into());
    };
    let mut block = current.clone();
    change(&mut block);
    vendor.write_settings(&block).map_err(|e| describe(&e))?;
    refresh(s);
    if let Some(e) = s.error.take() {
        return Err(e);
    }
    Ok(block)
}

fn sync_clock(s: &mut Session) {
    match write_with(s, |b| b.set_clock(now_as_clock())) {
        Ok(_) => s.last_clock_sync = Some(Local::now().format("%H:%M:%S").to_string()),
        Err(e) => s.error = Some(e),
    }
}

fn apply(s: &mut Session, patch: &SettingsPatch) {
    match write_with(s, |b| patch.apply(b)) {
        Ok(written) => {
            // Everything but the clock (which the firmware keeps ticking) must read back as written.
            let read = s.settings.as_ref().map(|b| b.as_bytes().to_vec()).unwrap_or_default();
            let clock = 35..42;
            let mismatch = written.as_bytes().iter().zip(&read).enumerate().any(|(i, (w, r))| !clock.contains(&i) && w != r);
            if mismatch {
                s.error = Some("The keyboard didn't keep every change. Re-read and try again.".into());
            }
        }
        Err(e) => s.error = Some(e),
    }
}

/// Fresh read, apply the job's settings, Upload both Slots, then check the frame counts stuck.
fn upload(s: &mut Session, job: &UploadJob, publish: &impl Fn(DeviceStatus)) -> Result<(), String> {
    if s.line.is_none() {
        return Err("This firmware is read-only in this version of the app.".into());
    }
    if s.unstable {
        return Err("The keyboard keeps reconnecting, so uploads are paused. Check the cable and wait a minute.".into());
    }
    refresh(s);
    if let Some(e) = s.error.take() {
        return Err(e);
    }
    let mut block = s.settings.clone().ok_or("Settings not read yet.")?;
    job.settings.apply(&mut block);

    let mut base = s.status();
    if let DeviceStatus::Connected { busy, .. } = &mut base {
        *busy = true;
    }
    let mut last_pct = usize::MAX;
    let vendor = s.vendor.as_mut().ok_or("vendor interface not open")?;
    vendor
        .upload(&block, &job.slot1, &job.slot2, |done, total| {
            let pct = done * 100 / total.max(1);
            if pct != last_pct {
                last_pct = pct;
                let mut st = base.clone();
                if let DeviceStatus::Connected { upload, .. } = &mut st {
                    *upload = Some(UploadProgress { done, total });
                }
                publish(st);
            }
        })
        .map_err(|e| format!("Upload failed: {}. The Slots may be incomplete; try again.", describe(&e)))?;

    refresh(s);
    if let Some(e) = s.error.take() {
        return Err(e);
    }
    let counts = s.settings.as_ref().map(SettingsBlock::slot_frames);
    if counts != Some((job.slot1.len() as u8, job.slot2.len() as u8)) {
        return Err("The upload finished but the keyboard reports different frame counts. Try again.".into());
    }
    Ok(())
}

/// Reads the Keymap; with writes, checks them, writes one key at a time and verifies the read-back.
fn keymap_job(api: &HidApi, s: &mut Session, job: &KeymapJob) -> KeymapResult {
    let protocol = s.via_protocol.ok_or("The keyboard's VIA interface didn't answer. Close VIA and refresh.")?;
    let numbering = Numbering::for_protocol(protocol)
        .ok_or_else(|| format!("This firmware reports VIA protocol {protocol}, whose key numbering the app doesn't know."))?;
    let mut via = ViaChannel::new(open(api, s.via_path.as_deref())?);
    let current = via.read_keymap(|_, _| {}).map_err(|e| describe(&e))?;
    if job.writes.is_empty() {
        return Ok((protocol, current));
    }

    if !s.writable() {
        return Err("This firmware is read-only in this version of the app.".into());
    }
    if s.unstable {
        return Err("The keyboard keeps reconnecting, so changes are paused. Check the connection and wait a minute.".into());
    }
    let locked = current.locked(numbering);
    let mut projected = current.clone();
    for c in &job.writes {
        if !LAYOUT.iter().any(|k| k.row == c.pos.row && k.col == c.pos.col) {
            return Err(format!("There's no key at row {}, column {}.", c.pos.row, c.pos.col));
        }
        if locked.contains(&c.pos) {
            return Err("That key holds a key that's never written (bootloader or VIA protocol switch), so it's locked.".into());
        }
        if numbering.is_forbidden(c.code) {
            return Err(format!("{} can't be put on a key.", numbering.label(c.code)));
        }
        projected.set(c.pos, c.code).map_err(|e| e.to_string())?;
    }
    if !job.allow_no_fn && projected.fn_keys(numbering).is_empty() {
        return Err("That would remove the last Fn key.".into());
    }
    for c in &job.writes {
        if current.get(c.pos).ok() != Some(c.code) {
            via.set_keycode(numbering, *c).map_err(|e| format!("Writing a key failed: {}", describe(&e)))?;
        }
    }
    let after = via.read_keymap(|_, _| {}).map_err(|e| describe(&e))?;
    if after != projected {
        return Err("The keyboard didn't keep every key change. Re-read the keymap and check.".into());
    }
    Ok((protocol, after))
}

fn describe(e: &ChannelError) -> String {
    match e {
        ChannelError::Timeout { command: 0x23, .. } => {
            "the keyboard didn't finish preparing its memory for the images in time".into()
        }
        ChannelError::Timeout { .. } => format!("{e}. Is VIA or the vendor app open? Close them and refresh"),
        _ => e.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_via_lighting_goes_over_the_receiver() {
        let ok = SettingsPatch { effect: Some(1), brightness: Some(12), speed: Some(3), color: Some([0, 0, 255]), ..Default::default() };
        let w = via_lighting_writes(&ok).unwrap();
        assert_eq!(
            w,
            vec![
                (LightingValue::Effect, vec![1]),
                (LightingValue::Brightness, vec![9]),
                (LightingValue::Speed, vec![3]),
                (LightingValue::Color, vec![171, 255]),
            ]
        );
        for bad in [
            SettingsPatch { rainbow: Some(true), ..Default::default() },
            SettingsPatch { logo_mode: Some(1), ..Default::default() },
            SettingsPatch { win_lock: Some(true), ..Default::default() },
            SettingsPatch { reverse_direction: Some(true), ..Default::default() },
            SettingsPatch { screen_source: Some("clock".into()), ..Default::default() },
        ] {
            assert!(via_lighting_writes(&bad).is_err());
        }
    }
}
