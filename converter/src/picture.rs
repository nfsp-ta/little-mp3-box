//! Pictures to `.pic`: decoded frames are kept as grey levels at a modest size, then on each
//! render scaled (fit or fill) to 128x64 and turned into 1-bit pixels.

use mp3box_format::pic::{self, FRAME_BYTES, HEIGHT, WIDTH};

/// Frames are reduced to at most this many times the screen size when decoded, which keeps
/// memory small and still leaves detail for cropping.
const KEEP_SCALE: usize = 2;
/// GIFs with more frames than this keep only the first ones (4 MB of .pic at most).
pub const MAX_FRAMES: usize = 4000;

/// A grey frame: 0 is black, 255 white. Transparent pixels are black, the OLED's background.
#[derive(Clone)]
struct Grey {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

pub struct Picture {
    frames: Vec<Grey>,
    /// Each frame's delay in ms.
    delays: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// The whole picture, with black bars if its shape differs from the screen's.
    Whole,
    /// Fill the screen, cutting off the edges that don't fit.
    Fill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    /// Each pixel on or off by the threshold. Best for drawings with flat colours.
    None,
    /// Error diffusion (Atkinson). Best for photos; can shimmer in animations.
    Diffuse,
    /// A fixed pattern (Bayer). Steady in animations.
    Pattern,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub fit: Fit,
    pub dither: Dither,
    /// Swap black and white, for pictures with a light background.
    pub invert: bool,
    /// Added to every pixel before the conversion, -100 to 100.
    pub brightness: i32,
}

impl Picture {
    /// One still picture from RGBA pixels (as a browser canvas gives them).
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Result<Picture, String> {
        if width == 0 || height == 0 || rgba.len() < width * height * 4 {
            return Err("The picture is empty.".into());
        }
        Ok(Picture {
            frames: vec![grey_from_rgba(width, height, rgba)],
            delays: vec![0],
        })
    }

    /// Every frame of a GIF, drawn as a browser shows them.
    pub fn from_gif(bytes: &[u8]) -> Result<Picture, String> {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options
            .read_info(bytes)
            .map_err(|e| format!("This GIF can't be read ({e})."))?;
        let (w, h) = (decoder.width() as usize, decoder.height() as usize);
        if w == 0 || h == 0 {
            return Err("The GIF is empty.".into());
        }
        let mut canvas = vec![0u8; w * h * 4];
        let mut frames = Vec::new();
        let mut delays = Vec::new();
        while frames.len() < MAX_FRAMES {
            let frame = match decoder.read_next_frame() {
                Ok(Some(f)) => f,
                Ok(None) => break,
                // A GIF cut short still has its first frames.
                Err(_) if !frames.is_empty() => break,
                Err(e) => return Err(format!("This GIF can't be read ({e}).")),
            };
            let saved = (frame.dispose == gif::DisposalMethod::Previous).then(|| canvas.clone());
            let (fx, fy) = (frame.left as usize, frame.top as usize);
            let (fw, fh) = (frame.width as usize, frame.height as usize);
            for y in 0..fh {
                for x in 0..fw {
                    let (cx, cy) = (fx + x, fy + y);
                    if cx >= w || cy >= h {
                        continue;
                    }
                    let src = &frame.buffer[(y * fw + x) * 4..][..4];
                    if src[3] != 0 {
                        canvas[(cy * w + cx) * 4..][..4].copy_from_slice(src);
                    }
                }
            }
            frames.push(grey_from_rgba(w, h, &canvas));
            delays.push(frame.delay as u32 * 10);
            match frame.dispose {
                gif::DisposalMethod::Background => {
                    for y in fy..(fy + fh).min(h) {
                        for x in fx..(fx + fw).min(w) {
                            canvas[(y * w + x) * 4..][..4].fill(0);
                        }
                    }
                }
                gif::DisposalMethod::Previous => {
                    if let Some(saved) = saved {
                        canvas = saved;
                    }
                }
                _ => {}
            }
        }
        if frames.is_empty() {
            return Err("The GIF has no pictures in it.".into());
        }
        Ok(Picture { frames, delays })
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// The `.pic` file.
    pub fn render(&self, options: &Options) -> Vec<u8> {
        let header = pic::Header {
            frames: self.frames.len() as u16,
        };
        let mut out = Vec::with_capacity(header.file_len() as usize);
        out.extend_from_slice(&header.to_bytes());
        for &d in &self.delays {
            out.extend_from_slice(&d.to_le_bytes());
        }
        for frame in &self.frames {
            out.extend_from_slice(&to_bits(&scale(frame, options.fit), options));
        }
        out
    }
}

fn grey_from_rgba(width: usize, height: usize, rgba: &[u8]) -> Grey {
    let pixels = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .take(width * height)
        .map(|p| {
            let luma = (299 * p[0] as u32 + 587 * p[1] as u32 + 114 * p[2] as u32) / 1000;
            (luma * p[3] as u32 / 255) as u8
        })
        .collect();
    let grey = Grey {
        width,
        height,
        pixels,
    };
    // Shrink big pictures now: never below KEEP_SCALE times what filling the screen needs.
    let f = (WIDTH * KEEP_SCALE) as f32 / width as f32;
    let f = f.max((HEIGHT * KEEP_SCALE) as f32 / height as f32);
    if f < 1.0 {
        let (w, h) = (
            ((width as f32 * f).round() as usize).max(1),
            ((height as f32 * f).round() as usize).max(1),
        );
        resample(&grey, 0.0, 0.0, width as f32, height as f32, w, h)
    } else {
        grey
    }
}

/// The frame scaled to the screen, as grey levels.
fn scale(frame: &Grey, fit: Fit) -> Grey {
    let (w, h) = (frame.width as f32, frame.height as f32);
    let sx = WIDTH as f32 / w;
    let sy = HEIGHT as f32 / h;
    let s = match fit {
        Fit::Whole => sx.min(sy),
        Fit::Fill => sx.max(sy),
    };
    // The part of the source that lands on the screen, and where.
    let (out_w, out_h) = (
        ((w * s).round() as usize).clamp(1, WIDTH),
        ((h * s).round() as usize).clamp(1, HEIGHT),
    );
    let (src_w, src_h) = (out_w as f32 / s, out_h as f32 / s);
    let (src_x, src_y) = ((w - src_w) / 2.0, (h - src_h) / 2.0);
    let part = resample(frame, src_x, src_y, src_w, src_h, out_w, out_h);
    let mut screen = Grey {
        width: WIDTH,
        height: HEIGHT,
        pixels: vec![0; WIDTH * HEIGHT],
    };
    let (ox, oy) = ((WIDTH - out_w) / 2, (HEIGHT - out_h) / 2);
    for y in 0..out_h {
        let row = &part.pixels[y * out_w..][..out_w];
        screen.pixels[(oy + y) * WIDTH + ox..][..out_w].copy_from_slice(row);
    }
    screen
}

/// The rectangle (x, y, w, h) of `src`, resampled to `out_w` x `out_h` by averaging the area
/// each output pixel covers.
fn resample(src: &Grey, x: f32, y: f32, w: f32, h: f32, out_w: usize, out_h: usize) -> Grey {
    let xs = weights(x, w, out_w, src.width);
    let ys = weights(y, h, out_h, src.height);
    let mut pixels = Vec::with_capacity(out_w * out_h);
    for row in &ys {
        for col in &xs {
            let mut sum = 0.0;
            let mut total = 0.0;
            for &(sy, wy) in row {
                for &(sx, wx) in col {
                    sum += src.pixels[sy * src.width + sx] as f32 * wx * wy;
                    total += wx * wy;
                }
            }
            pixels.push(if total > 0.0 {
                (sum / total).round() as u8
            } else {
                0
            });
        }
    }
    Grey {
        width: out_w,
        height: out_h,
        pixels,
    }
}

/// For each of `n` output pixels along one axis, the source pixels it covers and how much.
fn weights(start: f32, len: f32, n: usize, src_len: usize) -> Vec<Vec<(usize, f32)>> {
    let step = len / n as f32;
    (0..n)
        .map(|i| {
            let a = start + i as f32 * step;
            let b = a + step;
            let mut list = Vec::new();
            let first = a.floor().max(0.0) as usize;
            let last = (b.ceil() as usize).min(src_len);
            for s in first..last.max(first + 1).min(src_len) {
                let cover = (b.min(s as f32 + 1.0) - a.max(s as f32)).max(0.0);
                // An output pixel smaller than a source pixel still takes that pixel.
                list.push((s, cover.max(1e-3)));
            }
            list
        })
        .collect()
}

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// A screen-sized grey frame to the display's 1-bit page layout.
fn to_bits(grey: &Grey, options: &Options) -> [u8; FRAME_BYTES] {
    let mut level: Vec<f32> = grey
        .pixels
        .iter()
        .map(|&p| {
            let v = p as f32 / 255.0 + options.brightness as f32 / 200.0;
            let v = v.clamp(0.0, 1.0);
            if options.invert { 1.0 - v } else { v }
        })
        .collect();
    let mut out = [0u8; FRAME_BYTES];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let v = level[y * WIDTH + x];
            let on = match options.dither {
                Dither::None => v >= 0.5,
                Dither::Pattern => v * 16.0 > BAYER[y % 4][x % 4] as f32 + 0.5,
                Dither::Diffuse => {
                    let on = v >= 0.5;
                    // Atkinson: 6/8 of the error, to 6 neighbours. Keeps contrast high on a
                    // small screen.
                    let err = (v - if on { 1.0 } else { 0.0 }) / 8.0;
                    for (dx, dy) in [(1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, 2)] {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if (0..WIDTH as i32).contains(&nx) && (0..HEIGHT as i32).contains(&ny) {
                            level[ny as usize * WIDTH + nx as usize] += err;
                        }
                    }
                    on
                }
            };
            pic::set_pixel(&mut out, x, y, on);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Options = Options {
        fit: Fit::Whole,
        dither: Dither::None,
        invert: false,
        brightness: 0,
    };

    fn rgba(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
        let mut v = Vec::new();
        for y in 0..h {
            for x in 0..w {
                v.extend_from_slice(&f(x, y));
            }
        }
        v
    }

    fn frame(file: &[u8], i: usize) -> [u8; FRAME_BYTES] {
        let h = pic::Header::parse(file, file.len() as u32).unwrap();
        let at = h.frame_offset(i as u16) as usize;
        file[at..at + FRAME_BYTES].try_into().unwrap()
    }

    #[test]
    fn white_square_fills_the_middle() {
        let img = rgba(64, 64, |_, _| [255, 255, 255, 255]);
        let p = Picture::from_rgba(64, 64, &img).unwrap();
        let file = p.render(&PLAIN);
        let f = frame(&file, 0);
        // Fit: a 64x64 square in the middle, black bars either side.
        assert!(pic::pixel(&f, 64, 32));
        assert!(pic::pixel(&f, 32, 0));
        assert!(pic::pixel(&f, 95, 63));
        assert!(!pic::pixel(&f, 31, 32));
        assert!(!pic::pixel(&f, 96, 32));
        // Fill: the whole screen.
        let f = frame(
            &p.render(&Options {
                fit: Fit::Fill,
                ..PLAIN
            }),
            0,
        );
        assert!(f.iter().all(|&b| b == 0xFF));
        // Inverted: all black.
        let f = frame(
            &p.render(&Options {
                fit: Fit::Fill,
                invert: true,
                ..PLAIN
            }),
            0,
        );
        assert!(f.iter().all(|&b| b == 0));
    }

    #[test]
    fn transparent_is_black() {
        let img = rgba(128, 64, |_, _| [255, 255, 255, 0]);
        let f = frame(
            &Picture::from_rgba(128, 64, &img).unwrap().render(&PLAIN),
            0,
        );
        assert!(f.iter().all(|&b| b == 0));
    }

    #[test]
    fn grey_dithers_to_about_half() {
        let img = rgba(256, 128, |_, _| [128, 128, 128, 255]);
        let p = Picture::from_rgba(256, 128, &img).unwrap();
        for dither in [Dither::Diffuse, Dither::Pattern] {
            let f = frame(&p.render(&Options { dither, ..PLAIN }), 0);
            let on: u32 = f.iter().map(|b| b.count_ones()).sum();
            assert!((3500..4700).contains(&on), "{dither:?}: {on}");
        }
    }

    #[test]
    fn big_pictures_are_kept_small() {
        let img = rgba(
            2000,
            1000,
            |x, _| if x < 1000 { [0, 0, 0, 255] } else { [255; 4] },
        );
        let p = Picture::from_rgba(2000, 1000, &img).unwrap();
        assert_eq!(p.frames[0].width, 256);
        let f = frame(&p.render(&PLAIN), 0);
        assert!(!pic::pixel(&f, 10, 10));
        assert!(pic::pixel(&f, 120, 10));
    }

    #[test]
    fn decodes_an_animated_gif() {
        // Two 8x4 frames: all white, then a black frame drawn over the left half only.
        let mut bytes = Vec::new();
        {
            let palette = [0, 0, 0, 255, 255, 255];
            let mut enc = gif::Encoder::new(&mut bytes, 8, 4, &palette).unwrap();
            let mut f = gif::Frame {
                width: 8,
                height: 4,
                buffer: vec![1; 32].into(),
                delay: 20,
                ..Default::default()
            };
            enc.write_frame(&f).unwrap();
            f.width = 4;
            f.buffer = vec![0; 16].into();
            f.delay = 0;
            enc.write_frame(&f).unwrap();
        }
        let p = Picture::from_gif(&bytes).unwrap();
        assert_eq!(p.frame_count(), 2);
        assert_eq!(p.delays, [200, 0]);
        let file = p.render(&Options {
            fit: Fit::Fill,
            ..PLAIN
        });
        let second = frame(&file, 1);
        assert!(!pic::pixel(&second, 10, 10));
        assert!(pic::pixel(&second, 100, 10));
        assert!(frame(&file, 0).iter().all(|&b| b == 0xFF));
    }

    #[test]
    fn rejects_junk() {
        assert!(Picture::from_gif(b"not a gif").is_err());
        assert!(Picture::from_rgba(0, 0, &[]).is_err());
    }
}
