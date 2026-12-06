//! Tauri commands for the Screen tab: importing pictures into the Library and Uploading Slots.

use std::path::PathBuf;
use std::sync::mpsc;

use gmk87_protocol::frames::MAX_TOTAL_FRAMES;
use gmk87_render::{Crop, SourceFrame};
use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::device::{DeviceHandle, Request, SettingsPatch, UploadJob};
use crate::library::{even_sample, png_data_url, typical_delay, Design, Library, SlotRecord};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub frame_count: usize,
    /// Frames that will be kept (GIFs longer than the cap are thinned evenly).
    pub kept_frames: usize,
    pub delay_ms: u16,
    /// First frame, scaled down for the crop editor.
    pub preview_url: String,
}

#[derive(Deserialize, Clone, Copy)]
pub struct CropArg {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

fn decode_file(path: &str) -> Result<Vec<SourceFrame>, String> {
    let bytes = std::fs::read(PathBuf::from(path)).map_err(|e| format!("couldn't read the file: {e}"))?;
    gmk87_render::decode(&bytes).map_err(|e| e.to_string())
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn inspect_image(path: String) -> Result<ImageInfo, String> {
    blocking(move || {
        let frames = decode_file(&path)?;
        let first = &frames[0].image;
        let (w, h) = first.dimensions();
        let scale = (720.0 / w.max(1) as f32).min(1.0);
        let small = image::imageops::resize(first, ((w as f32 * scale) as u32).max(1), ((h as f32 * scale) as u32).max(1), FilterType::Triangle);
        Ok(ImageInfo {
            width: w,
            height: h,
            frame_count: frames.len(),
            kept_frames: frames.len().min(MAX_TOTAL_FRAMES),
            delay_ms: typical_delay(&frames.iter().map(|f| f.delay_ms).collect::<Vec<_>>()),
            preview_url: png_data_url(&small)?,
        })
    })
    .await
}

#[tauri::command]
pub async fn create_design(library: State<'_, Library>, path: String, crop: CropArg, name: String) -> Result<Design, String> {
    let root = library.root().to_path_buf();
    blocking(move || {
        let frames = decode_file(&path)?;
        let delay = typical_delay(&frames.iter().map(|f| f.delay_ms).collect::<Vec<_>>());
        let crop = Crop { x: crop.x, y: crop.y, w: crop.w, h: crop.h };
        let fitted: Vec<_> = even_sample(frames.len(), MAX_TOTAL_FRAMES).into_iter().map(|i| gmk87_render::fit(&frames[i].image, crop)).collect();
        let name = if name.trim().is_empty() {
            PathBuf::from(&path).file_stem().map_or("Untitled".into(), |s| s.to_string_lossy().into_owned())
        } else {
            name
        };
        Library::open(&root)?.create(&name, &fitted, delay)
    })
    .await
}

#[tauri::command]
pub fn list_designs(library: State<'_, Library>) -> Result<Vec<Design>, String> {
    library.list()
}

#[tauri::command]
pub async fn design_frames(library: State<'_, Library>, id: String) -> Result<Vec<String>, String> {
    let root = library.root().to_path_buf();
    blocking(move || Library::open(&root)?.frame_urls(&id)).await
}

#[tauri::command]
pub fn rename_design(library: State<'_, Library>, id: String, name: String) -> Result<Design, String> {
    library.rename(&id, &name)
}

#[tauri::command]
pub fn delete_design(library: State<'_, Library>, id: String) -> Result<(), String> {
    library.delete(&id)
}

#[tauri::command]
pub fn slot_record(library: State<'_, Library>) -> SlotRecord {
    library.slots()
}

/// Uploads both Slots (`None` = empty, a black Frame), then records what's in them.
#[tauri::command]
pub async fn upload_slots(
    library: State<'_, Library>,
    device: State<'_, DeviceHandle>,
    slot1: Option<String>,
    slot2: Option<String>,
    frame_delay_ms: u16,
    screen_source: String,
) -> Result<(), String> {
    let root = library.root().to_path_buf();
    let device = device.inner().clone();
    blocking(move || {
        let lib = Library::open(&root)?;
        let encode = |id: &Option<String>| -> Result<Vec<Vec<u8>>, String> {
            match id {
                Some(id) => Ok(lib.frames(id)?.iter().map(gmk87_render::encode).collect()),
                None => Ok(vec![gmk87_render::encode(&gmk87_render::solid(0, 0, 0))]),
            }
        };
        let (f1, f2) = (encode(&slot1)?, encode(&slot2)?);
        if f1.len() + f2.len() > MAX_TOTAL_FRAMES {
            return Err(format!("{} frames in total; the keyboard holds at most {MAX_TOTAL_FRAMES}.", f1.len() + f2.len()));
        }
        let (tx, rx) = mpsc::channel();
        device.send(Request::Upload(UploadJob {
            slot1: f1,
            slot2: f2,
            settings: SettingsPatch { screen_source: Some(screen_source), frame_delay_ms: Some(frame_delay_ms), ..Default::default() },
            done: Box::new(move |r| {
                let _ = tx.send(r);
            }),
        }));
        rx.recv().map_err(|_| "the device worker stopped".to_string())??;
        lib.set_slots(&SlotRecord { known: true, slot1, slot2 })
    })
    .await
}
