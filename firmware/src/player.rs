//! Core 1: the SD card and the audio. Carries out core 0's requests in order (`link`), and in
//! between keeps the audio ring topped up from the open song.
//!
//! Audio comes first: the ring is topped up before every request, and requests are small (a
//! picture frame is 1 KB). Saving settings.txt, which can keep the card busy for a while, only
//! happens while paused or between songs.

use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Timer};
use mp3box_format::wav;

use crate::audio::{Audio, UNITY};
use crate::card::Card;
use crate::link::{FRAME, REPLIES, REQUESTS, Reply, Request};
use crate::log;

/// How often the ring is topped up while playing. The ring holds 370 ms at 22,050 Hz.
const SERVICE: Duration = Duration::from_millis(10);
/// Read from the card in pieces of this many bytes.
const CHUNK: usize = 1024;

struct Player {
    card: &'static mut Card,
    audio: Audio,
    /// The open song, and its format if it can be played.
    song: u16,
    info: Option<wav::Info>,
    /// Frames played of the open song: where to resume.
    position: u32,
    playing: bool,
    buf: [u8; CHUNK],
}

#[embassy_executor::task]
pub async fn player_task(card: &'static mut Card, audio: Audio) {
    let mut p = Player {
        card,
        audio,
        song: 0,
        info: None,
        position: 0,
        playing: false,
        buf: [0; CHUNK],
    };
    p.audio.set_gain(UNITY);
    loop {
        let request = if p.playing {
            match select(REQUESTS.receive(), Timer::after(SERVICE)).await {
                Either::First(r) => Some(r),
                Either::Second(()) => None,
            }
        } else {
            Some(REQUESTS.receive().await)
        };
        if p.playing {
            p.service().await;
        }
        if let Some(request) = request
            && let Some(reply) = p.handle(request)
        {
            REPLIES.send(reply).await;
        }
    }
}

impl Player {
    fn handle(&mut self, request: Request) -> Option<Reply> {
        Some(match request {
            Request::Scan => {
                self.stop();
                self.info = None;
                match self.card.scan() {
                    Ok((start, volume, headphones)) => Reply::Scanned {
                        songs: self.card.songs.len() as u16,
                        start,
                        volume,
                        headphones,
                    },
                    Err(e) => {
                        log!("card: scan failed: {:?}", e);
                        Reply::CardProblem
                    }
                }
            }
            Request::Open(song) => {
                self.stop();
                self.song = song;
                self.position = 0;
                match self.card.open_song(song as usize) {
                    Ok((info, frames)) => {
                        self.info = info;
                        Reply::Opened {
                            song,
                            playable: info.is_some(),
                            frames,
                        }
                    }
                    Err(e) => {
                        log!("card: open failed: {:?}", e);
                        self.info = None;
                        Reply::CardProblem
                    }
                }
            }
            Request::Frame(frame) => {
                let delay = self.card.read_frame(frame);
                if delay.is_some() {
                    FRAME.lock(|f| f.borrow_mut().0.copy_from_slice(&self.card.frame));
                }
                Reply::Frame {
                    song: self.song,
                    frame,
                    delay_ms: delay.unwrap_or(0),
                    ok: delay.is_some(),
                }
            }
            Request::Play => return self.play(),
            Request::Pause => {
                self.stop();
                return None;
            }
            Request::SetGain(gain) => {
                self.audio.set_gain(gain);
                return None;
            }
            Request::Save {
                song,
                volume,
                headphones,
            } => {
                if self.playing {
                    log!("settings: not saved while playing");
                } else if let Err(e) = self.card.save_settings(song as usize, volume, headphones) {
                    log!("settings: save failed: {:?}", e);
                } else {
                    log!("settings: saved");
                }
                return None;
            }
        })
    }

    /// Starts playing from `position`: fills the ring, then starts the output.
    fn play(&mut self) -> Option<Reply> {
        let info = self.info?;
        if self.playing {
            return None;
        }
        if self.position >= info.frames() {
            self.position = 0;
        }
        if let Err(e) = self.card.seek_samples(self.position * info.frame_bytes()) {
            log!("audio: seek failed: {:?}", e);
            return Some(Reply::Ended { song: self.song });
        }
        self.audio.reset();
        if let Err(e) = self.fill(info) {
            log!("audio: read failed: {:?}", e);
            return Some(Reply::Ended { song: self.song });
        }
        self.audio.start(info.rate);
        self.playing = true;
        None
    }

    /// Stops the output and remembers where it got to.
    fn stop(&mut self) {
        if !self.playing {
            return;
        }
        let played = self.audio.stop() as u32;
        self.playing = false;
        if let Some(info) = self.info {
            self.position = (self.position + played).min(info.frames());
        }
    }

    /// Tops up the ring, and reports the song's end.
    async fn service(&mut self) {
        let Some(info) = self.info else {
            return;
        };
        if let Err(e) = self.fill(info) {
            log!("audio: read failed: {:?}", e);
            self.audio.mark_end();
        }
        if self.audio.finish() {
            self.stop();
            self.position = 0;
            REPLIES.send(Reply::Ended { song: self.song }).await;
        }
    }

    /// Reads samples from the card while the ring has room, and marks the end of the song when
    /// they run out.
    fn fill(&mut self, info: wav::Info) -> Result<(), crate::card::Error> {
        if self.audio.ended() {
            return Ok(());
        }
        let frame_bytes = info.frame_bytes() as usize;
        loop {
            let room = self.audio.free() * frame_bytes;
            if room < CHUNK {
                return Ok(());
            }
            let n = self.card.read_samples(&mut self.buf)?;
            let n = n / frame_bytes * frame_bytes;
            if n == 0 {
                self.audio.mark_end();
                return Ok(());
            }
            let bytes = &self.buf[..n];
            if info.channels == 1 {
                self.audio.push(
                    bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|&b| i16::from_le_bytes(b)),
                );
            } else {
                self.audio.push(bytes.as_chunks::<4>().0.iter().map(|b| {
                    let l = i16::from_le_bytes([b[0], b[1]]) as i32;
                    let r = i16::from_le_bytes([b[2], b[3]]) as i32;
                    ((l + r) / 2) as i16
                }));
            }
        }
    }
}
