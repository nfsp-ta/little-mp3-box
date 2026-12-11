//! How the two cores talk. Core 0 (the UI) sends requests; core 1 (the card and the audio) carries
//! them out in order and replies. Core 1 is the only one that touches the SD card, so a picture
//! read is just another request between audio reads (PLAN.MD section 7).

use core::cell::RefCell;

use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;

use crate::frame::Frame;

#[derive(Clone, Copy, Debug)]
pub enum Request {
    /// (Re)start the card and list its songs. Replies `Scanned`, or `CardProblem`.
    Scan,
    /// Stop playing and open song `i` and its picture. Replies `Opened`.
    Open(u16),
    /// Read frame `i` of the open song's picture into `FRAME`. Replies `Frame`.
    Frame(u16),
    /// Play the open song from where it was paused (or its start). Replies `Ended` when it ends.
    Play,
    /// Pause, keeping the place in the song.
    Pause,
    /// Set the output level: `audio::UNITY` is full scale.
    SetGain(u16),
    /// Write settings.txt. Only sent while paused or between songs: a write can keep the card
    /// busy for longer than the audio ring lasts.
    Save {
        song: u16,
        volume: u8,
        headphones: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum Reply {
    Scanned {
        /// 0 if the card has no songs.
        songs: u16,
        /// The song to start with: the last one played, from settings.txt.
        start: u16,
        volume: u8,
        /// The output last picked with the volume button (Plan B only).
        headphones: bool,
    },
    Opened {
        song: u16,
        /// The WAV can be played. A bad song is skipped.
        playable: bool,
        /// Frames in its picture; 0 if it has none or it can't be read.
        frames: u16,
    },
    Frame {
        song: u16,
        frame: u16,
        /// How long to show it, in ms.
        delay_ms: u32,
        /// It is in `FRAME`. If not, show the music-note icon.
        ok: bool,
    },
    /// The song played to its end (or its file failed part way).
    Ended { song: u16 },
    /// No card, or it stopped answering. The next button press scans again.
    CardProblem,
}

pub static REQUESTS: Channel<CriticalSectionRawMutex, Request, 8> = Channel::new();
pub static REPLIES: Channel<CriticalSectionRawMutex, Reply, 8> = Channel::new();

/// The last picture frame read. Core 1 fills it before replying `Frame`; core 0 copies it out.
/// Each side holds the lock only to copy 1 KB.
pub static FRAME: Mutex<CriticalSectionRawMutex, RefCell<Frame>> =
    Mutex::new(RefCell::new(Frame::blank()));
