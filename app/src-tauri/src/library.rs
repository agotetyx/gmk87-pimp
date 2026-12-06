//! The Library: Designs saved on this computer, and a record of which Design is in each Slot
//! (the Keyboard can't send its images back, so this record is the only way to keep one Slot
//! when Uploading the other).
//!
//! Layout under the app data folder:
//!   library/<id>/design.json   name, Frame count, frame delay
//!   library/<id>/000.png …     Frames, already fitted to 240×135
//!   slots.json                 { slot1, slot2 }: Design ids last Uploaded

use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use gmk87_render::{SCREEN_H, SCREEN_W};
use image::{ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Design {
    pub id: String,
    pub name: String,
    pub created: String,
    pub frame_count: usize,
    pub delay_ms: u16,
}

/// Which Design is in each Slot, as far as this app knows.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SlotRecord {
    /// False until this app's first Upload: the Slots hold something we can't see or re-send.
    #[serde(default)]
    pub known: bool,
    /// Design id, or `None` for an empty (black) Slot.
    pub slot1: Option<String>,
    pub slot2: Option<String>,
}

pub struct Library {
    root: PathBuf,
}

fn io(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Ids are made from the time and only contain digits and '-', so they are safe as folder names.
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_digit() || c == '-')
}

pub fn png_data_url(img: &RgbaImage) -> Result<String, String> {
    let mut bytes = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png).map_err(io)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

impl Library {
    pub fn open(data_dir: &Path) -> Result<Self, String> {
        let root = data_dir.to_path_buf();
        fs::create_dir_all(root.join("library")).map_err(io)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn dir(&self, id: &str) -> Result<PathBuf, String> {
        if !valid_id(id) {
            return Err(format!("invalid design id {id:?}"));
        }
        Ok(self.root.join("library").join(id))
    }

    pub fn list(&self) -> Result<Vec<Design>, String> {
        let mut out = Vec::new();
        for entry in fs::read_dir(self.root.join("library")).map_err(io)? {
            let path = entry.map_err(io)?.path().join("design.json");
            if let Ok(text) = fs::read_to_string(&path)
                && let Ok(d) = serde_json::from_str::<Design>(&text)
            {
                out.push(d);
            }
        }
        out.sort_by(|a, b| b.created.cmp(&a.created));
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<Design, String> {
        let text = fs::read_to_string(self.dir(id)?.join("design.json")).map_err(|_| "design not found".to_string())?;
        serde_json::from_str(&text).map_err(io)
    }

    /// Saves Frames (each exactly 240×135) as a new Design.
    pub fn create(&self, name: &str, frames: &[RgbaImage], delay_ms: u16) -> Result<Design, String> {
        if frames.is_empty() {
            return Err("a design needs at least one frame".into());
        }
        let now = chrono::Local::now();
        let mut id = now.format("%Y%m%d-%H%M%S-%3f").to_string();
        while self.dir(&id)?.exists() {
            id.push('0');
        }
        let dir = self.dir(&id)?;
        fs::create_dir_all(&dir).map_err(io)?;
        for (i, f) in frames.iter().enumerate() {
            assert_eq!(f.dimensions(), (SCREEN_W, SCREEN_H));
            f.save_with_format(dir.join(format!("{i:03}.png")), ImageFormat::Png).map_err(io)?;
        }
        let design = Design {
            id,
            name: name.trim().chars().take(60).collect::<String>(),
            created: now.to_rfc3339(),
            frame_count: frames.len(),
            delay_ms,
        };
        fs::write(dir.join("design.json"), serde_json::to_string_pretty(&design).map_err(io)?).map_err(io)?;
        Ok(design)
    }

    pub fn rename(&self, id: &str, name: &str) -> Result<Design, String> {
        let mut d = self.get(id)?;
        d.name = name.trim().chars().take(60).collect();
        fs::write(self.dir(id)?.join("design.json"), serde_json::to_string_pretty(&d).map_err(io)?).map_err(io)?;
        Ok(d)
    }

    /// Deletes a Design. If it is in a Slot, that Slot becomes unknown to the app: the
    /// Keyboard still shows it, but it can no longer be re-sent.
    pub fn delete(&self, id: &str) -> Result<(), String> {
        fs::remove_dir_all(self.dir(id)?).map_err(io)?;
        let mut rec = self.slots();
        if rec.slot1.as_deref() == Some(id) || rec.slot2.as_deref() == Some(id) {
            rec.known = false;
            self.set_slots(&rec)?;
        }
        Ok(())
    }

    pub fn frames(&self, id: &str) -> Result<Vec<RgbaImage>, String> {
        let d = self.get(id)?;
        let dir = self.dir(id)?;
        (0..d.frame_count)
            .map(|i| image::open(dir.join(format!("{i:03}.png"))).map(|img| img.to_rgba8()).map_err(io))
            .collect()
    }

    /// Frames as PNG data URLs, rounded to the Screen's colour depth.
    pub fn frame_urls(&self, id: &str) -> Result<Vec<String>, String> {
        self.frames(id)?.iter().map(|f| png_data_url(&gmk87_render::preview(f))).collect()
    }

    pub fn slots(&self) -> SlotRecord {
        fs::read_to_string(self.root.join("slots.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn set_slots(&self, record: &SlotRecord) -> Result<(), String> {
        fs::write(self.root.join("slots.json"), serde_json::to_string_pretty(record).map_err(io)?).map_err(io)
    }
}

/// Picks `max` Frames spread evenly through `n` (for GIFs longer than the Frame cap).
pub fn even_sample(n: usize, max: usize) -> Vec<usize> {
    if n <= max {
        return (0..n).collect();
    }
    (0..max).map(|i| i * n / max).collect()
}

/// One delay for a whole GIF: the most common frame delay, floored at the firmware minimum.
/// (The Keyboard has a single frame delay for both Slots.)
pub fn typical_delay(delays: &[Option<u32>]) -> u16 {
    let mut counts = std::collections::BTreeMap::new();
    for d in delays.iter().flatten() {
        *counts.entry(*d).or_insert(0usize) += 1;
    }
    let common = counts.into_iter().max_by_key(|&(d, c)| (c, std::cmp::Reverse(d))).map_or(100, |(d, _)| d);
    common.clamp(u32::from(gmk87_render::MIN_DELAY_MS), u32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampling_and_delay() {
        assert_eq!(even_sample(3, 10), vec![0, 1, 2]);
        assert_eq!(even_sample(10, 5), vec![0, 2, 4, 6, 8]);
        assert_eq!(typical_delay(&[Some(40), Some(40), Some(100)]), 60, "floored at 60");
        assert_eq!(typical_delay(&[Some(100), Some(80), Some(100)]), 100);
        assert_eq!(typical_delay(&[None]), 100);
    }

    #[test]
    fn round_trip_and_slot_record() {
        let tmp = std::env::temp_dir().join(format!("kp-lib-test-{}", std::process::id()));
        let lib = Library::open(&tmp).unwrap();
        let d = lib.create("  Test  ", &[gmk87_render::solid(1, 2, 3), gmk87_render::test_pattern()], 120).unwrap();
        assert_eq!(d.name, "Test");
        assert_eq!(lib.list().unwrap(), vec![d.clone()]);
        assert_eq!(lib.frames(&d.id).unwrap().len(), 2);
        assert_eq!(lib.slots(), SlotRecord::default());
        lib.set_slots(&SlotRecord { known: true, slot1: Some(d.id.clone()), slot2: None }).unwrap();
        assert_eq!(lib.slots().slot1.as_deref(), Some(d.id.as_str()));
        assert!(lib.get("../escape").is_err());
        lib.delete(&d.id).unwrap();
        assert!(lib.list().unwrap().is_empty());
        fs::remove_dir_all(tmp).unwrap();
    }
}
