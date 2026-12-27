//! Images: how big they are, and how they go into a PDF.

pub struct Measured {
    /// Left, bottom, right and top, in scaled points.
    pub bounds: [i32; 4],
    pub pages: i32,
}

const BP: f64 = 65781.76;

pub fn measure(file: &[u8], _page: i32, resolution: i32) -> Result<Measured, String> {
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
    Err("it is not a PNG or JPEG image".into())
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
                png.density = Some((per_inch(big(data, 0)?).round(), per_inch(big(data, 4)?).round())).filter(|d| d.0 > 0.0 && d.1 > 0.0);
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
