//! Which files in the card's root are songs and pictures, matched by base name and played in
//! filename order (PLAN.MD section 6).

use core::cmp::Ordering;

pub const SONG_EXT: &str = "wav";
pub const PICTURE_EXT: &str = "pic";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Song,
    Picture,
}

/// Whether a root-folder file name is a song or a picture, and its base name. Hidden files
/// (starting with `.`, such as the `._name` files macOS leaves) are ignored.
pub fn classify(name: &str) -> Option<(Kind, &str)> {
    if name.starts_with('.') {
        return None;
    }
    let (base, ext) = name.rsplit_once('.')?;
    if base.is_empty() {
        return None;
    }
    if ext.eq_ignore_ascii_case(SONG_EXT) {
        Some((Kind::Song, base))
    } else if ext.eq_ignore_ascii_case(PICTURE_EXT) {
        Some((Kind::Picture, base))
    } else {
        None
    }
}

/// Filename order, ignoring case, so `02_Duck` comes before `10_bus` and after `01_wheels`.
pub fn compare(a: &str, b: &str) -> Ordering {
    let a = a.bytes().map(|c| c.to_ascii_lowercase());
    let b = b.bytes().map(|c| c.to_ascii_lowercase());
    a.cmp(b)
}

/// Base names match ignoring case, as FAT does.
pub fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        assert_eq!(classify("01_wheels.wav"), Some((Kind::Song, "01_wheels")));
        assert_eq!(classify("01_WHEELS.WAV"), Some((Kind::Song, "01_WHEELS")));
        assert_eq!(
            classify("01_wheels.pic"),
            Some((Kind::Picture, "01_wheels"))
        );
        assert_eq!(classify("a.b.wav"), Some((Kind::Song, "a.b")));
        assert_eq!(classify("._01_wheels.wav"), None);
        assert_eq!(classify(".wav"), None);
        assert_eq!(classify("settings.txt"), None);
        assert_eq!(classify("noext"), None);
    }

    #[test]
    fn orders() {
        assert_eq!(compare("01_wheels", "02_Duck"), Ordering::Less);
        assert_eq!(compare("02_Duck", "10_bus"), Ordering::Less);
        assert_eq!(compare("abc", "ABC"), Ordering::Equal);
        assert!(same("Duck", "DUCK"));
    }
}
