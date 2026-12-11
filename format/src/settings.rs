//! `settings.txt`, written by the device: the last song and the volume. Plain `key=value` lines,
//! so it can be read and fixed by hand:
//!
//! ```text
//! song=02_duck
//! volume=2
//! output=speaker
//! ```
//!
//! `output` (speaker or headphones) is only used when the volume button also picks the output
//! (PLAN.MD section 4, Plan B); otherwise plugging in headphones decides.
//!
//! Unknown keys and bad lines are ignored, so a damaged file only loses what it lost.

use core::fmt::{self, Write};

pub const FILE_NAME: &str = "settings.txt";
/// Volume steps: 0 quiet, 1 medium, 2 loud.
pub const VOLUME_STEPS: u8 = 3;
/// Medium, until settings.txt says otherwise.
pub const DEFAULT_VOLUME: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings<'a> {
    /// The song's base name, without `.wav`. Empty for none.
    pub song: &'a str,
    pub volume: u8,
    pub headphones: bool,
}

impl Default for Settings<'_> {
    fn default() -> Self {
        Settings {
            song: "",
            volume: DEFAULT_VOLUME,
            headphones: false,
        }
    }
}

pub fn read(text: &str) -> Settings<'_> {
    let mut settings = Settings::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "song" => settings.song = value,
            "volume" => {
                if let Ok(v) = value.parse::<u8>() {
                    settings.volume = v.min(VOLUME_STEPS - 1);
                }
            }
            "output" => settings.headphones = value == "headphones",
            _ => {}
        }
    }
    settings
}

pub fn write(out: &mut impl Write, settings: &Settings) -> fmt::Result {
    let output = if settings.headphones {
        "headphones"
    } else {
        "speaker"
    };
    write!(
        out,
        "song={}\r\nvolume={}\r\noutput={}\r\n",
        settings.song, settings.volume, output
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Buf {
        bytes: [u8; 96],
        len: usize,
    }

    impl Write for Buf {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let end = self.len + s.len();
            self.bytes
                .get_mut(self.len..end)
                .ok_or(fmt::Error)?
                .copy_from_slice(s.as_bytes());
            self.len = end;
            Ok(())
        }
    }

    #[test]
    fn round_trip() {
        let s = Settings {
            song: "02_duck",
            volume: 2,
            headphones: true,
        };
        let mut buf = Buf {
            bytes: [0; 96],
            len: 0,
        };
        write(&mut buf, &s).unwrap();
        let text = core::str::from_utf8(&buf.bytes[..buf.len]).unwrap();
        assert_eq!(read(text), s);
    }

    #[test]
    fn tolerant() {
        assert_eq!(read(""), Settings::default());
        let s = read("junk\nvolume = 9\n song= 01 wheels \nother=1");
        assert_eq!(s.volume, 2);
        assert_eq!(s.song, "01 wheels");
        assert!(!s.headphones);
        assert_eq!(read("volume=x").volume, DEFAULT_VOLUME);
        assert!(read("output=headphones").headphones);
    }
}
