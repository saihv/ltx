//! Images: how big they are, and how they go into a PDF.

use crate::pdf::Image;
use crate::reader::Reader;
use crate::write::{squeeze, Body};

pub struct Measured {
    /// Left, bottom, right and top, in scaled points.
    pub bounds: [i32; 4],
    pub pages: i32,
}

const BP: f64 = 65781.76;

pub fn measure(file: &[u8], page: i32, resolution: i32) -> Result<Measured, String> {
    let dots = |n: u32, per_inch: f64| (f64::from(n) / per_inch * 72.0 * BP).round() as i32;
    let default = f64::from(if resolution > 0 { resolution } else { 72 });
    let one = |w: i32, h: i32| Ok(Measured { bounds: [0, 0, w, h], pages: 1 });
    if let Some(png) = Png::read(file) {
        let (x, y) = png.density.unwrap_or((default, default));
        return one(dots(png.width, x), dots(png.height, y));
    }
    if let Some(jpeg) = Jpeg::read(file) {
        let (x, y) = jpeg.density.unwrap_or((default, default));
        return one(dots(jpeg.width, x), dots(jpeg.height, y));
    }
    if is_pdf(file) {
        let found = Reader::new(file)?.page(page).ok_or(format!("it has no page {page}"))?;
        let [x0, y0, x1, y1] = found.bounds.map(|b| (b * BP).round() as i32);
        let bounds = if found.rotate % 180 == 90 { [y0, x0, y1, x1] } else { [x0, y0, x1, y1] };
        return Ok(Measured { bounds, pages: found.pages });
    }
    Err("it is not a PDF, PNG or JPEG image".into())
}

pub fn is_pdf(file: &[u8]) -> bool {
    file[..file.len().min(1024)].windows(5).any(|w| w == b"%PDF-")
}

fn big(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

pub struct Png {
    pub width: u32,
    pub height: u32,
    pub depth: u8,
    pub colour: u8,
    pub interlaced: bool,
    density: Option<(f64, f64)>,
}

impl Png {
    pub fn read(file: &[u8]) -> Option<Png> {
        if !file.starts_with(b"\x89PNG\r\n\x1a\n") {
            return None;
        }
        let mut png = Png {
            width: big(file, 16)?,
            height: big(file, 20)?,
            depth: *file.get(24)?,
            colour: *file.get(25)?,
            interlaced: *file.get(28)? != 0,
            density: None,
        };
        for (kind, data) in Png::chunks(file) {
            if kind == b"pHYs" && data.len() >= 9 && data[8] == 1 {
                let per_inch = |n: u32| f64::from(n) * 0.0254;
                png.density = Some((per_inch(big(data, 0)?).round(), per_inch(big(data, 4)?).round()))
                    .filter(|d| d.0 > 0.0 && d.1 > 0.0);
            }
        }
        Some(png)
    }

    pub fn chunks(file: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
        let mut at = 8;
        std::iter::from_fn(move || {
            let length = big(file, at)? as usize;
            let kind = file.get(at + 4..at + 8)?;
            let data = file.get(at + 8..at + 8 + length)?;
            at += length + 12;
            Some((kind, data))
        })
    }
}

pub struct Jpeg {
    pub width: u32,
    pub height: u32,
    pub parts: u8,
    pub adobe: bool,
    density: Option<(f64, f64)>,
}

impl Jpeg {
    pub fn read(file: &[u8]) -> Option<Jpeg> {
        if !file.starts_with(&[0xFF, 0xD8]) {
            return None;
        }
        let (mut at, mut density, mut adobe) = (2, None, false);
        loop {
            while *file.get(at)? == 0xFF && *file.get(at + 1)? == 0xFF {
                at += 1;
            }
            let marker = *file.get(at + 1)?;
            let two = |i: usize| Some(u32::from(*file.get(i)?) << 8 | u32::from(*file.get(i + 1)?));
            let length = two(at + 2)? as usize;
            match marker {
                0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                    let (height, width) = (two(at + 5)?, two(at + 7)?);
                    return Some(Jpeg { width, height, parts: *file.get(at + 9)?, adobe, density });
                }
                0xE0 if file.get(at + 4..at + 8) == Some(b"JFIF") => {
                    let per_inch = match *file.get(at + 11)? {
                        1 => 1.0,
                        2 => 2.54,
                        _ => 0.0,
                    };
                    let d = (f64::from(two(at + 12)?) * per_inch, f64::from(two(at + 14)?) * per_inch);
                    density = Some(d).filter(|d| d.0 > 1.0 && d.1 > 1.0);
                }
                0xEE if file.get(at + 4..at + 9) == Some(b"Adobe") => adobe = true,
                _ => {}
            }
            at += length + 2;
        }
    }
}

/// The image as an object, and after it any others it needs. It refers to the first of
/// those as object 1, between two bytes of 2, and so on.
pub fn bodies(image: &Image, level: u32, preview: bool) -> Result<Vec<Body>, String> {
    if is_pdf(&image.file) {
        let reader = Reader::new(&image.file)?;
        let page = reader.page(image.page).ok_or("a page of a PDF has gone")?;
        return reader.form(&page, &String::from_utf8_lossy(&image.attr));
    }
    let mut others = Vec::new();
    let mut more = |body| {
        others.push(body);
        format!("\x02{}\x02", others.len())
    };
    let body = body(image, level, preview, &mut more)?;
    Ok(std::iter::once(body).chain(others).collect())
}

fn body(image: &Image, level: u32, preview: bool, more: &mut dyn FnMut(Body) -> String) -> Result<Body, String> {
    let file = &image.file[..];
    let attr = String::from_utf8_lossy(&image.attr);
    if let Some(jpeg) = Jpeg::read(file) {
        let (space, decode) = match jpeg.parts {
            1 => ("/DeviceGray", ""),
            4 if jpeg.adobe => ("/DeviceCMYK", "/Decode [1 0 1 0 1 0 1 0] "),
            4 => ("/DeviceCMYK", ""),
            _ => ("/DeviceRGB", ""),
        };
        let (w, h) = (jpeg.width, jpeg.height);
        let dict = format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace {space} /BitsPerComponent 8 {decode}/Filter /DCTDecode {attr}");
        return Ok(Body::Stream(dict.into(), file.to_vec().into()));
    }
    let png = Png::read(file).ok_or("an image is damaged")?;
    let (w, h) = (png.width, png.height);
    let transparent = Png::chunks(file).any(|c| c.0 == b"tRNS");
    if png.colour < 4 && !png.interlaced && !transparent && png.depth <= 8 {
        // A PNG's own data is just what a PDF wants.
        let data: Vec<u8> = Png::chunks(file).filter(|c| c.0 == b"IDAT").flat_map(|c| c.1).copied().collect();
        let (space, parts) = match png.colour {
            0 => ("/DeviceGray".to_string(), 1),
            2 => ("/DeviceRGB".to_string(), 3),
            _ => {
                let palette = Png::chunks(file).find(|c| c.0 == b"PLTE").ok_or("a PNG has no palette")?.1;
                let n = more(Body::Stream(b"/Filter /FlateDecode ".to_vec(), squeeze(palette, level.max(1)).into()));
                (format!("[/Indexed /DeviceRGB {} {n} 0 R]", palette.len() / 3 - 1), 1)
            }
        };
        let bits = png.depth;
        let dict = format!(
            "/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace {space} /BitsPerComponent {bits} /Filter /FlateDecode \
             /DecodeParms << /Predictor 15 /Colors {parts} /BitsPerComponent {bits} /Columns {w} >> {attr}"
        );
        return Ok(Body::Stream(dict.into(), data.into()));
    }
    // Only PNGs requiring a decode reach here. Leave native JPEG, PNG
    // passthrough, imported PDF (including EPS conversions) and export alone.
    let level = if preview { 1 } else { level };
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("a PNG is too large")?];
    let info = reader.next_frame(&mut pixels).map_err(|e| e.to_string())?;
    pixels.truncate(info.buffer_size());
    let (parts, alpha) = match info.color_type {
        png::ColorType::Grayscale => (1, false),
        png::ColorType::GrayscaleAlpha => (1, true),
        png::ColorType::Rgba => (3, true),
        _ => (3, false),
    };
    let mut mask = String::new();
    if alpha {
        let clear: Vec<u8> = pixels.chunks_exact(parts + 1).map(|p| p[parts]).collect();
        pixels = pixels.chunks_exact(parts + 1).flat_map(|p| p[..parts].iter().copied()).collect();
        if clear.iter().any(|&a| a != 255) {
            let dict = format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode ");
            mask = format!("/SMask {} 0 R ", more(Body::Stream(dict.into(), squeeze(&clear, level.max(1)).into())));
        }
    }
    let space = if parts == 1 { "/DeviceGray" } else { "/DeviceRGB" };
    let dict = format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace {space} /BitsPerComponent 8 {mask}/Filter /FlateDecode {attr}");
    Ok(Body::Stream(dict.into(), squeeze(&pixels, level.max(1)).into()))
}

#[test]
fn preview_preserves_rgb_and_opacity() {
    use std::io::Read;
    let mut file = Vec::new();
    let rgba: Vec<u8> = (0..=255u8).flat_map(|i| [i, 255 - i, 16, i]).collect();
    {
        let mut encoder = png::Encoder::new(&mut file, 16, 16);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&rgba).unwrap();
    }
    let image = Image { file: file.into(), size: [0; 3], attr: vec![], page: 1, pages: 1, bounds: [0; 4] };
    let rgb: Vec<_> = rgba.chunks_exact(4).flat_map(|p| p[..3].iter().copied()).collect();
    let alpha: Vec<_> = (0..=255u8).collect();
    for preview in [false, true] {
        let streams = bodies(&image, 9, preview).unwrap();
        assert_eq!(streams.len(), 2);
        for (body, expected) in streams.iter().zip([&rgb, &alpha]) {
            let Body::Stream(_, bytes) = body else { panic!("missing image stream") };
            let mut pixels = vec![];
            flate2::read::ZlibDecoder::new(&bytes[..]).read_to_end(&mut pixels).unwrap();
            assert_eq!(&pixels, expected);
        }
    }
}
