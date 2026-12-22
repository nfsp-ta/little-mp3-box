//! The WAV files the device plays: uncompressed 16-bit PCM, mono (as the converter writes them)
//! or stereo (mixed to mono on the device), at any common sample rate.

/// The plain header the converter writes: RIFF, `fmt ` and `data`, with no other chunks.
pub const HEADER_LEN: usize = 44;
/// The device reads this much of the start of a file to find the sample data, so the `data`
/// chunk must start within it.
pub const SEARCH_LEN: usize = 512;
/// The rates the device accepts.
pub const MIN_RATE: u32 = 8_000;
pub const MAX_RATE: u32 = 48_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    NotAWav,
    NotPcm16,
    UnsupportedChannels,
    UnsupportedRate,
    NoData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info {
    pub channels: u16,
    pub rate: u32,
    /// Where the samples start in the file.
    pub data_offset: u32,
    /// Bytes of samples, cut to whole frames.
    pub data_len: u32,
}

impl Info {
    /// Bytes per frame (one sample for each channel).
    pub fn frame_bytes(&self) -> u32 {
        2 * self.channels as u32
    }

    pub fn frames(&self) -> u32 {
        self.data_len / self.frame_bytes()
    }
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Reads the header from the start of a file (at least its first `SEARCH_LEN` bytes, or all of
/// it if shorter). `file_len` is the whole file's length; a `data` chunk that claims more than the
/// file holds is cut to the file.
pub fn parse(start: &[u8], file_len: u32) -> Result<Info, Error> {
    if start.len() < 12 || &start[0..4] != b"RIFF" || &start[8..12] != b"WAVE" {
        return Err(Error::NotAWav);
    }
    let mut format = None;
    let mut at = 12;
    while at + 8 <= start.len() {
        let id = &start[at..at + 4];
        let size = u32_at(start, at + 4).ok_or(Error::NotAWav)?;
        let body = at + 8;
        if id == b"fmt " {
            let tag = u16_at(start, body).ok_or(Error::NotAWav)?;
            let channels = u16_at(start, body + 2).ok_or(Error::NotAWav)?;
            let rate = u32_at(start, body + 4).ok_or(Error::NotAWav)?;
            let bits = u16_at(start, body + 14).ok_or(Error::NotAWav)?;
            // 0xFFFE is WAVE_FORMAT_EXTENSIBLE, which some tools use even for plain PCM.
            if !(tag == 1 || tag == 0xFFFE) || bits != 16 {
                return Err(Error::NotPcm16);
            }
            if !(1..=2).contains(&channels) {
                return Err(Error::UnsupportedChannels);
            }
            if !(MIN_RATE..=MAX_RATE).contains(&rate) {
                return Err(Error::UnsupportedRate);
            }
            format = Some((channels, rate));
        } else if id == b"data" {
            let (channels, rate) = format.ok_or(Error::NotAWav)?;
            let data_offset = body as u32;
            let available = file_len.saturating_sub(data_offset);
            let frame = 2 * channels as u32;
            let data_len = size.min(available) / frame * frame;
            if data_len == 0 {
                return Err(Error::NoData);
            }
            return Ok(Info {
                channels,
                rate,
                data_offset,
                data_len,
            });
        }
        // Chunks are padded to an even length.
        at = body + size as usize + (size as usize & 1);
    }
    Err(Error::NoData)
}

/// The 44-byte header for 16-bit PCM.
pub fn header(channels: u16, rate: u32, frames: u32) -> [u8; HEADER_LEN] {
    let block_align = 2 * channels;
    let data_len = frames * block_align as u32;
    let mut h = [0u8; HEADER_LEN];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36 + data_len).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes());
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&rate.to_le_bytes());
    h[28..32].copy_from_slice(&(rate * block_align as u32).to_le_bytes());
    h[32..34].copy_from_slice(&block_align.to_le_bytes());
    h[34..36].copy_from_slice(&16u16.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_len.to_le_bytes());
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_header_round_trip() {
        let h = header(1, 22_050, 1000);
        let info = parse(&h, 44 + 2000).unwrap();
        assert_eq!(
            info,
            Info {
                channels: 1,
                rate: 22_050,
                data_offset: 44,
                data_len: 2000
            }
        );
        assert_eq!(info.frames(), 1000);
    }

    #[test]
    fn data_is_cut_to_the_file() {
        let h = header(2, 44_100, 1000);
        let info = parse(&h, 44 + 1001).unwrap();
        assert_eq!(info.data_len, 1000);
        assert_eq!(info.frames(), 250);
    }

    #[test]
    fn skips_other_chunks() {
        let plain = header(1, 22_050, 10);
        let mut b = [0u8; 64];
        b[..36].copy_from_slice(&plain[..36]);
        b[36..40].copy_from_slice(b"LIST");
        b[40..44].copy_from_slice(&3u32.to_le_bytes());
        // 3 bytes of LIST, padded to 4, then data.
        b[48..52].copy_from_slice(b"data");
        b[52..56].copy_from_slice(&20u32.to_le_bytes());
        let info = parse(&b, 56 + 20).unwrap();
        assert_eq!(info.data_offset, 56);
        assert_eq!(info.data_len, 20);
    }

    #[test]
    fn rejects() {
        assert_eq!(parse(b"hello", 5), Err(Error::NotAWav));
        let mut h = header(1, 22_050, 10);
        h[34] = 8;
        assert_eq!(parse(&h, 100), Err(Error::NotPcm16));
        let mut h = header(1, 22_050, 10);
        h[22] = 6;
        assert_eq!(parse(&h, 100), Err(Error::UnsupportedChannels));
        let h = header(1, 96_000, 10);
        assert_eq!(parse(&h, 100), Err(Error::UnsupportedRate));
        let h = header(1, 22_050, 10);
        assert_eq!(parse(&h, 44), Err(Error::NoData));
        assert_eq!(parse(&h[..36], 100), Err(Error::NoData));
    }
}
