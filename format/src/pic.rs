//! The `.pic` format: one or more 128x64 1-bit frames, ready to send to the display as they are.
//! All values little-endian.
//!
//! | Offset | Size | Field |
//! | --- | --- | --- |
//! | 0 | 4 | Magic `LMPB` |
//! | 4 | 1 | Version, 1 |
//! | 5 | 1 | Width in pixels, 128 |
//! | 6 | 1 | Height in pixels, 64 |
//! | 7 | 1 | Reserved, 0 |
//! | 8 | 2 | Frame count (1 for a still picture) |
//! | 10 | 2 | Reserved, 0 |
//! | 12 | 4 x count | Each frame's delay in ms |
//! | then | 1024 x count | Frames, in the SSD1306 page layout (8 pages of 128 bytes, LSB at the top) |

pub const MAGIC: [u8; 4] = *b"LMPB";
pub const VERSION: u8 = 1;
pub const WIDTH: usize = 128;
pub const HEIGHT: usize = 64;
pub const FRAME_BYTES: usize = WIDTH * HEIGHT / 8;
pub const HEADER_LEN: usize = 12;
/// More frames than this is treated as a bad file (it would be over 4 MB).
pub const MAX_FRAMES: u16 = 4000;
/// The display can't show frames faster than about every 30 ms over I2C, so shorter delays are
/// raised to this.
pub const MIN_DELAY_MS: u32 = 30;
/// A delay of 0 (common in GIFs, where browsers show it at 100 ms) plays at this.
pub const ZERO_DELAY_MS: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAPicture,
    UnsupportedVersion,
    WrongSize,
    NoFrames,
    TooShort,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub frames: u16,
}

impl Header {
    /// Where frame `i`'s delay is in the file.
    pub fn delay_offset(&self, i: u16) -> u32 {
        HEADER_LEN as u32 + 4 * i as u32
    }

    /// Where frame `i` is in the file.
    pub fn frame_offset(&self, i: u16) -> u32 {
        HEADER_LEN as u32 + 4 * self.frames as u32 + FRAME_BYTES as u32 * i as u32
    }

    /// The whole file's length.
    pub fn file_len(&self) -> u32 {
        self.frame_offset(self.frames)
    }

    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        let mut h = [0u8; HEADER_LEN];
        h[0..4].copy_from_slice(&MAGIC);
        h[4] = VERSION;
        h[5] = WIDTH as u8;
        h[6] = HEIGHT as u8;
        h[8..10].copy_from_slice(&self.frames.to_le_bytes());
        h
    }

    /// Reads a header, and checks that a file of `file_len` bytes holds every frame.
    pub fn parse(bytes: &[u8], file_len: u32) -> Result<Header, Error> {
        if bytes.len() < HEADER_LEN || bytes[0..4] != MAGIC {
            return Err(Error::NotAPicture);
        }
        if bytes[4] != VERSION {
            return Err(Error::UnsupportedVersion);
        }
        if bytes[5] as usize != WIDTH || bytes[6] as usize != HEIGHT {
            return Err(Error::WrongSize);
        }
        let frames = u16::from_le_bytes([bytes[8], bytes[9]]);
        if frames == 0 || frames > MAX_FRAMES {
            return Err(Error::NoFrames);
        }
        let header = Header { frames };
        if file_len < header.file_len() {
            return Err(Error::TooShort);
        }
        Ok(header)
    }
}

/// A frame's delay as stored, made playable: 0 becomes `ZERO_DELAY_MS`, and nothing is shorter
/// than `MIN_DELAY_MS`.
pub fn playable_delay(stored: u32) -> u32 {
    if stored == 0 {
        ZERO_DELAY_MS
    } else {
        stored.max(MIN_DELAY_MS)
    }
}

/// Sets or clears pixel (x, y) of a frame in the page layout. Out-of-range pixels are ignored.
pub fn set_pixel(frame: &mut [u8; FRAME_BYTES], x: usize, y: usize, on: bool) {
    if x >= WIDTH || y >= HEIGHT {
        return;
    }
    let byte = &mut frame[(y / 8) * WIDTH + x];
    let bit = 1 << (y % 8);
    if on {
        *byte |= bit;
    } else {
        *byte &= !bit;
    }
}

pub fn pixel(frame: &[u8; FRAME_BYTES], x: usize, y: usize) -> bool {
    x < WIDTH && y < HEIGHT && frame[(y / 8) * WIDTH + x] & (1 << (y % 8)) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trip() {
        let h = Header { frames: 3 };
        let bytes = h.to_bytes();
        assert_eq!(&bytes[0..4], b"LMPB");
        assert_eq!(Header::parse(&bytes, h.file_len()), Ok(h));
        assert_eq!(h.file_len(), 12 + 12 + 3 * 1024);
        assert_eq!(h.delay_offset(2), 20);
        assert_eq!(h.frame_offset(1), 24 + 1024);
    }

    #[test]
    fn bad_headers() {
        let good = Header { frames: 1 }.to_bytes();
        let mut b = good;
        b[0] = b'X';
        assert_eq!(Header::parse(&b, 9999), Err(Error::NotAPicture));
        let mut b = good;
        b[4] = 2;
        assert_eq!(Header::parse(&b, 9999), Err(Error::UnsupportedVersion));
        let mut b = good;
        b[5] = 64;
        assert_eq!(Header::parse(&b, 9999), Err(Error::WrongSize));
        let mut b = good;
        b[8] = 0;
        assert_eq!(Header::parse(&b, 9999), Err(Error::NoFrames));
        assert_eq!(Header::parse(&good, 100), Err(Error::TooShort));
        assert_eq!(Header::parse(&good[..8], 9999), Err(Error::NotAPicture));
    }

    #[test]
    fn pixels_use_the_page_layout() {
        let mut f = [0u8; FRAME_BYTES];
        set_pixel(&mut f, 5, 0, true);
        set_pixel(&mut f, 5, 9, true);
        set_pixel(&mut f, 127, 63, true);
        set_pixel(&mut f, 200, 0, true);
        assert_eq!(f[5], 1);
        assert_eq!(f[128 + 5], 2);
        assert_eq!(f[1023], 0x80);
        assert!(pixel(&f, 5, 9));
        set_pixel(&mut f, 5, 9, false);
        assert!(!pixel(&f, 5, 9));
    }

    #[test]
    fn delays() {
        assert_eq!(playable_delay(0), 100);
        assert_eq!(playable_delay(10), 30);
        assert_eq!(playable_delay(500), 500);
    }
}
