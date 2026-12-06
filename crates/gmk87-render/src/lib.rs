//! Turning pictures into Screen Frames: decode, crop and fit to 240×135, encode as RGB565.
//! Pure code, no I/O beyond the bytes it is given, so Live Mode (v2) can reuse it.

use gmk87_protocol::frames::{FRAME_BYTES, HEIGHT, PIXEL_BYTES, WIDTH};
use image::codecs::gif::GifDecoder;
use image::imageops::{self, FilterType};
use image::{AnimationDecoder, ImageFormat, Rgba, RgbaImage};
use std::io::Cursor;

pub const SCREEN_W: u32 = WIDTH as u32;
pub const SCREEN_H: u32 = HEIGHT as u32;
/// Frame delays below this are not honoured by the firmware (protocol §4).
pub const MIN_DELAY_MS: u16 = gmk87_protocol::settings::MIN_FRAME_DELAY_MS;

/// One decoded picture, at its original size.
#[derive(Clone)]
pub struct SourceFrame {
    pub image: RgbaImage,
    /// Delay before the next frame, as stored in the file (GIF); `None` for stills.
    pub delay_ms: Option<u32>,
}

#[derive(Debug)]
pub struct RenderError(pub String);

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RenderError {}

/// Decodes a PNG, JPEG, BMP or (animated) GIF.
pub fn decode(bytes: &[u8]) -> Result<Vec<SourceFrame>, RenderError> {
    let format = image::guess_format(bytes).map_err(|e| RenderError(format!("unrecognised image: {e}")))?;
    if format == ImageFormat::Gif {
        let decoder = GifDecoder::new(Cursor::new(bytes)).map_err(|e| RenderError(e.to_string()))?;
        let frames = decoder.into_frames().collect_frames().map_err(|e| RenderError(e.to_string()))?;
        if frames.is_empty() {
            return Err(RenderError("the GIF has no frames".into()));
        }
        return Ok(frames
            .into_iter()
            .map(|f| {
                let (n, d) = f.delay().numer_denom_ms();
                SourceFrame { delay_ms: Some(n.checked_div(d).unwrap_or(0)), image: f.into_buffer() }
            })
            .collect());
    }
    let img = image::load_from_memory_with_format(bytes, format).map_err(|e| RenderError(e.to_string()))?;
    Ok(vec![SourceFrame { image: img.to_rgba8(), delay_ms: None }])
}

/// A crop rectangle in source pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Crop {
    /// The largest 240:135 rectangle centred in a `w`×`h` picture (fills the Screen).
    pub fn cover(w: u32, h: u32) -> Self {
        // Compare w/h with 240/135 without floats.
        if u64::from(w) * u64::from(SCREEN_H) > u64::from(h) * u64::from(SCREEN_W) {
            let cw = (u64::from(h) * u64::from(SCREEN_W) / u64::from(SCREEN_H)) as u32;
            Self { x: (w - cw) / 2, y: 0, w: cw.max(1), h }
        } else {
            let ch = (u64::from(w) * u64::from(SCREEN_H) / u64::from(SCREEN_W)) as u32;
            Self { x: 0, y: (h - ch) / 2, w, h: ch.max(1) }
        }
    }

    fn clamp_to(self, w: u32, h: u32) -> Self {
        let x = self.x.min(w.saturating_sub(1));
        let y = self.y.min(h.saturating_sub(1));
        Self { x, y, w: self.w.clamp(1, w - x), h: self.h.clamp(1, h - y) }
    }
}

/// Crops and scales one picture to exactly 240×135, compositing transparency over black.
pub fn fit(src: &RgbaImage, crop: Crop) -> RgbaImage {
    let c = crop.clamp_to(src.width(), src.height());
    let cropped = imageops::crop_imm(src, c.x, c.y, c.w, c.h).to_image();
    let mut out = imageops::resize(&cropped, SCREEN_W, SCREEN_H, FilterType::CatmullRom);
    for p in out.pixels_mut() {
        let a = u16::from(p[3]);
        *p = Rgba([(u16::from(p[0]) * a / 255) as u8, (u16::from(p[1]) * a / 255) as u8, (u16::from(p[2]) * a / 255) as u8, 255]);
    }
    out
}

/// RGB565 of one colour, as the Keyboard expects it.
pub fn rgb565(r: u8, g: u8, b: u8) -> u16 {
    (u16::from(r >> 3) << 11) | (u16::from(g >> 2) << 5) | u16::from(b >> 3)
}

/// Encodes a 240×135 picture as one Upload Frame: RGB565, high byte first, row by row,
/// zero-padded to 64 KiB.
pub fn encode(screen: &RgbaImage) -> Vec<u8> {
    assert_eq!((screen.width(), screen.height()), (SCREEN_W, SCREEN_H), "fit() the picture first");
    let mut out = Vec::with_capacity(FRAME_BYTES);
    for p in screen.pixels() {
        out.extend_from_slice(&rgb565(p[0], p[1], p[2]).to_be_bytes());
    }
    debug_assert_eq!(out.len(), PIXEL_BYTES);
    out.resize(FRAME_BYTES, 0);
    out
}

/// What the Screen will actually show for a picture: each pixel rounded through RGB565.
pub fn preview(screen: &RgbaImage) -> RgbaImage {
    let mut out = screen.clone();
    for p in out.pixels_mut() {
        let v = rgb565(p[0], p[1], p[2]);
        let r = ((v >> 11) & 0x1F) as u8;
        let g = ((v >> 5) & 0x3F) as u8;
        let b = (v & 0x1F) as u8;
        *p = Rgba([(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2), 255]);
    }
    out
}

/// A one-colour Screen.
pub fn solid(r: u8, g: u8, b: u8) -> RgbaImage {
    RgbaImage::from_pixel(SCREEN_W, SCREEN_H, Rgba([r, g, b, 255]))
}

/// Colour bars over a grey ramp, with a white border: shows orientation, byte order and edges.
pub fn test_pattern() -> RgbaImage {
    const BARS: [[u8; 3]; 8] = [
        [255, 255, 255], [255, 255, 0], [0, 255, 255], [0, 255, 0],
        [255, 0, 255], [255, 0, 0], [0, 0, 255], [0, 0, 0],
    ];
    RgbaImage::from_fn(SCREEN_W, SCREEN_H, |x, y| {
        if x == 0 || y == 0 || x == SCREEN_W - 1 || y == SCREEN_H - 1 {
            return Rgba([255, 255, 255, 255]);
        }
        if y < 90 {
            let [r, g, b] = BARS[(x * 8 / SCREEN_W) as usize];
            Rgba([r, g, b, 255])
        } else {
            let v = (x * 255 / (SCREEN_W - 1)) as u8;
            Rgba([v, v, v, 255])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb565_is_high_byte_first() {
        let f = encode(&solid(255, 0, 0));
        assert_eq!(f.len(), FRAME_BYTES);
        assert_eq!(&f[..4], &[0xF8, 0x00, 0xF8, 0x00]);
        assert!(f[PIXEL_BYTES..].iter().all(|&b| b == 0), "padding is zero");
        assert_eq!(&encode(&solid(0, 0, 255))[..2], &[0x00, 0x1F]);
        assert_eq!(&encode(&solid(0, 255, 0))[..2], &[0x07, 0xE0]);
    }

    #[test]
    fn pixels_run_row_by_row() {
        let mut img = solid(0, 0, 0);
        img.put_pixel(1, 0, Rgba([255, 255, 255, 255]));
        img.put_pixel(0, 1, Rgba([255, 0, 0, 255]));
        let f = encode(&img);
        assert_eq!(&f[2..4], &[0xFF, 0xFF], "x=1,y=0 is the second pixel");
        assert_eq!(&f[WIDTH * 2..WIDTH * 2 + 2], &[0xF8, 0x00], "x=0,y=1 starts the second row");
    }

    #[test]
    fn cover_crop_keeps_aspect() {
        assert_eq!(Crop::cover(480, 270), Crop { x: 0, y: 0, w: 480, h: 270 });
        assert_eq!(Crop::cover(1000, 270), Crop { x: 260, y: 0, w: 480, h: 270 }, "wide: crop sides");
        assert_eq!(Crop::cover(240, 240), Crop { x: 0, y: 52, w: 240, h: 135 }, "square: crop top and bottom");
    }

    #[test]
    fn fit_is_screen_sized_and_opaque() {
        let mut src = RgbaImage::from_pixel(100, 100, Rgba([255, 255, 255, 0]));
        src.put_pixel(50, 50, Rgba([255, 255, 255, 255]));
        let out = fit(&src, Crop::cover(100, 100));
        assert_eq!(out.dimensions(), (SCREEN_W, SCREEN_H));
        assert!(out.pixels().all(|p| p[3] == 255));
        assert_eq!(out.get_pixel(0, 0), &Rgba([0, 0, 0, 255]), "transparent becomes black");
    }

    #[test]
    fn decodes_stills_and_gifs() {
        let mut png = Vec::new();
        solid(1, 2, 3).write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let frames = decode(&png).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].delay_ms, None);

        let mut gif = Vec::new();
        {
            let mut enc = image::codecs::gif::GifEncoder::new(&mut gif);
            for c in [255u8, 0] {
                let f = image::Frame::from_parts(solid(c, 0, 0), 0, 0, image::Delay::from_numer_denom_ms(120, 1));
                enc.encode_frame(f).unwrap();
            }
        }
        let frames = decode(&gif).unwrap();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].delay_ms, Some(120));
        assert!(decode(b"not an image").is_err());
    }

    #[test]
    fn preview_matches_screen_colour_depth() {
        let p = preview(&solid(255, 128, 7));
        assert_eq!(p.get_pixel(0, 0), &Rgba([255, 130, 0, 255]));
    }
}
