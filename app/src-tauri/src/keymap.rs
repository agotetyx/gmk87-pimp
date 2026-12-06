//! Keymap commands: read, write Pending Changes, the Original Keymap and backup files.
//!
//! Backup files use GMK87Control's format ({ Layers, Rows, Cols, Hex, ViaProtocol }), so the
//! two apps can read each other's backups. A backup is only loaded under the same VIA protocol:
//! the two firmware lines number Keycodes differently.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use gmk87_protocol::keycodes::Numbering;
use gmk87_protocol::keymap::{factory_base, KeyChange, KeyPos, Keymap, COLS, LAYERS, LAYOUT, ROWS};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::device::{DeviceHandle, KeymapJob, Request};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct BackupFile {
    layers: u8,
    rows: u8,
    cols: u8,
    hex: String,
    via_protocol: Option<u16>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutKeyView {
    row: u8,
    col: u8,
    x: f32,
    y: f32,
    w: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceView {
    code: u16,
    label: String,
    group: &'static str,
}

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Pos {
    layer: u8,
    row: u8,
    col: u8,
}

impl From<KeyPos> for Pos {
    fn from(p: KeyPos) -> Self {
        Self { layer: p.layer, row: p.row, col: p.col }
    }
}

impl From<Pos> for KeyPos {
    fn from(p: Pos) -> Self {
        Self { layer: p.layer, row: p.row, col: p.col }
    }
}

/// Everything the Keymap tab draws.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeymapView {
    via_protocol: u16,
    /// [layer][row][col] Keycodes.
    layers: Vec<Vec<Vec<u16>>>,
    /// The Original Keymap, same shape.
    original: Vec<Vec<Vec<u16>>>,
    /// A name for every Keycode in `layers`, `original` and the picker.
    labels: BTreeMap<u16, String>,
    layout: Vec<LayoutKeyView>,
    picker: Vec<ChoiceView>,
    /// The factory Layer 0 Keycode of each `layout` key, for the pick keyboard.
    factory_base: Vec<u16>,
    fn_codes: Vec<u16>,
    locked: Vec<Pos>,
    /// True when the Original was saved by this read (first time on this computer).
    original_just_saved: bool,
}

/// A loaded backup, as Keycodes and their names.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupView {
    layers: Vec<Vec<Vec<u16>>>,
    labels: BTreeMap<u16, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeIn {
    pos: Pos,
    code: u16,
}

fn layers_of(m: &Keymap) -> Vec<Vec<Vec<u16>>> {
    (0..LAYERS).map(|l| m.layer(l)).collect()
}

fn label_all(n: Numbering, maps: &[&Keymap], extra: impl IntoIterator<Item = u16>) -> BTreeMap<u16, String> {
    let mut out = BTreeMap::new();
    for m in maps {
        for l in 0..LAYERS {
            for row in m.layer(l) {
                for code in row {
                    out.entry(code).or_insert_with(|| n.label(code));
                }
            }
        }
    }
    for code in extra {
        out.entry(code).or_insert_with(|| n.label(code));
    }
    out
}

fn original_path(app: &AppHandle, protocol: u16) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("keymap");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("original-via{protocol}.json")))
}

fn write_backup(path: &Path, m: &Keymap, protocol: u16) -> Result<(), String> {
    let file = BackupFile { layers: LAYERS, rows: ROWS, cols: COLS, hex: m.to_hex(), via_protocol: Some(protocol) };
    std::fs::write(path, serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn read_backup(path: &Path, protocol: u16) -> Result<Keymap, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file: BackupFile = serde_json::from_str(&text).map_err(|_| "That isn't a GMK87 keymap backup.".to_string())?;
    if (file.layers, file.rows, file.cols) != (LAYERS, ROWS, COLS) {
        return Err(format!("That backup is {}×{}×{}; the GMK87 is {LAYERS}×{ROWS}×{COLS}.", file.layers, file.rows, file.cols));
    }
    match file.via_protocol {
        Some(p) if p != protocol => Err(format!(
            "That backup was made on firmware with VIA protocol {p}; this keyboard uses {protocol}, which numbers keys differently."
        )),
        _ => Keymap::from_hex(&file.hex).map_err(|e| e.to_string()),
    }
}

async fn run_job(device: DeviceHandle, writes: Vec<KeyChange>, allow_no_fn: bool) -> Result<(u16, Keymap), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (tx, rx) = mpsc::channel();
        device.send(Request::Keymap(KeymapJob {
            writes,
            allow_no_fn,
            done: Box::new(move |r| {
                let _ = tx.send(r);
            }),
        }));
        rx.recv().map_err(|_| "the device worker stopped".to_string())?
    })
    .await
    .map_err(|e| e.to_string())?
}

fn view(app: &AppHandle, protocol: u16, map: &Keymap) -> Result<KeymapView, String> {
    let n = Numbering::for_protocol(protocol).ok_or("unknown key numbering")?;
    let path = original_path(app, protocol)?;
    let mut just_saved = false;
    let original = match read_backup(&path, protocol) {
        Ok(o) => o,
        Err(_) => {
            write_backup(&path, map, protocol)?;
            just_saved = true;
            map.clone()
        }
    };
    let picker: Vec<ChoiceView> =
        n.picker().into_iter().map(|c| ChoiceView { code: c.code, label: c.label, group: c.group }).collect();
    Ok(KeymapView {
        via_protocol: protocol,
        layers: layers_of(map),
        original: layers_of(&original),
        labels: label_all(n, &[map, &original], picker.iter().map(|c| c.code).chain(factory_base(n))),
        layout: LAYOUT
            .iter()
            .map(|k| LayoutKeyView { row: k.row, col: k.col, x: k.x as f32 / 100.0, y: k.y as f32 / 100.0, w: k.w as f32 / 100.0 })
            .collect(),
        picker,
        factory_base: factory_base(n).to_vec(),
        fn_codes: vec![n.fn_code(), gmk87_protocol::keycodes::FN],
        locked: map.locked(n).into_iter().map(Pos::from).collect(),
        original_just_saved: just_saved,
    })
}

#[tauri::command]
pub async fn read_keymap(app: AppHandle, device: State<'_, DeviceHandle>) -> Result<KeymapView, String> {
    let (protocol, map) = run_job(device.inner().clone(), Vec::new(), false).await?;
    view(&app, protocol, &map)
}

/// WRITES the given keys (Apply), then returns the Keymap as read back.
#[tauri::command]
pub async fn write_keys(
    app: AppHandle,
    device: State<'_, DeviceHandle>,
    changes: Vec<ChangeIn>,
    allow_no_fn: bool,
) -> Result<KeymapView, String> {
    let writes = changes.into_iter().map(|c| KeyChange { pos: c.pos.into(), code: c.code }).collect();
    let (protocol, map) = run_job(device.inner().clone(), writes, allow_no_fn).await?;
    view(&app, protocol, &map)
}

#[tauri::command]
pub async fn save_keymap_backup(device: State<'_, DeviceHandle>, path: String) -> Result<(), String> {
    let (protocol, map) = run_job(device.inner().clone(), Vec::new(), false).await?;
    write_backup(Path::new(&path), &map, protocol)
}

#[tauri::command]
pub fn load_keymap_backup(path: String, via_protocol: u16) -> Result<BackupView, String> {
    let n = Numbering::for_protocol(via_protocol).ok_or("unknown key numbering")?;
    let m = read_backup(Path::new(&path), via_protocol)?;
    Ok(BackupView { layers: layers_of(&m), labels: label_all(n, &[&m], []) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backups_round_trip_and_refuse_other_numbering() {
        let dir = std::env::temp_dir().join(format!("kp-keymap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("b.json");
        let mut m = Keymap::from_buffer(&vec![0; gmk87_protocol::keymap::BUFFER_LEN]).unwrap();
        m.set(KeyPos { layer: 2, row: 3, col: 4 }, 0x29).unwrap();
        write_backup(&path, &m, 11).unwrap();
        assert_eq!(read_backup(&path, 11).unwrap(), m);
        assert!(read_backup(&path, 9).is_err());
        // The owner's research backup (written by the read-only example) loads too.
        let research = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/keymap-original-2026-12-06.json");
        assert!(read_backup(&research, 11).is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod preview_dump {
    #[test]
    #[ignore]
    fn dump_view_json() {
        use super::*;
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/keymap-original-2026-12-06.json")).unwrap();
        let f: BackupFile = serde_json::from_str(&text).unwrap();
        let map = Keymap::from_hex(&f.hex).unwrap();
        let n = Numbering::Modern;
        let picker: Vec<ChoiceView> = n.picker().into_iter().map(|c| ChoiceView { code: c.code, label: c.label, group: c.group }).collect();
        let v = KeymapView {
            via_protocol: 11,
            layers: layers_of(&map),
            original: layers_of(&map),
            labels: label_all(n, &[&map], picker.iter().map(|c| c.code).chain(factory_base(n))),
            layout: LAYOUT.iter().map(|k| LayoutKeyView { row: k.row, col: k.col, x: k.x as f32 / 100.0, y: k.y as f32 / 100.0, w: k.w as f32 / 100.0 }).collect(),
            picker,
            factory_base: factory_base(n).to_vec(),
            fn_codes: vec![n.fn_code(), gmk87_protocol::keycodes::FN],
            locked: map.locked(n).into_iter().map(Pos::from).collect(),
            original_just_saved: true,
        };
        std::fs::write(std::env::var("OUT").unwrap(), serde_json::to_string(&v).unwrap()).unwrap();
    }
}
