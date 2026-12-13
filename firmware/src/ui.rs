//! Core 0: what the buttons do and what the screen shows.
//!
//! The screen shows the current song's picture, or the music-note icon when it has none; an
//! animated picture plays while the song plays. Previous and next move through the songs in
//! filename order, wrapping round, and keep playing if it was playing. Play/pause shows its icon
//! briefly over the picture, and so does volume, which cycles quiet, medium, loud. At the end of a
//! song the next one plays. A song whose WAV can't be played is skipped. With no card, or no
//! songs on it, the screen shows a card icon, and the next press looks at the card again.
//!
//! Headphones (PLAN.MD section 4): plugging them in turns the speaker amp off and switches to the
//! headphone volume levels. Built with the `volume-cycles-output` feature (Plan B), nothing is
//! sensed and the volume button cycles speaker loud, medium, quiet, then headphones loud, medium,
//! quiet. The amp is on only while playing to the speaker, and goes off a moment after a pause.
//!
//! The song, volume and output are saved to settings.txt a few seconds after they change, but only
//! while paused or between songs (PLAN.MD section 7).

use embassy_futures::select::{Either4, select4};
use embassy_time::{Duration, Instant, Timer};

use crate::audio::UNITY;
use crate::buttons::{Button, PRESSES};
use crate::display::Display;
use crate::frame::Frame;
use crate::icons::{self, Icon};
use crate::led;
use crate::link::{FRAME, REPLIES, REQUESTS, Reply, Request};
use crate::log;
use crate::output::{Amp, HEADPHONES};

/// How long an icon shows over the picture after a press.
const OVERLAY: Duration = Duration::from_millis(900);
/// Speaker gains for quiet, medium and loud. "Loud" is full scale; the trim pot in front of the
/// amp sets how loud that really is (PLAN.MD section 3).
const SPEAKER_GAINS: [u16; 3] = [UNITY / 4, UNITY / 2, UNITY];
/// Headphone gains. "Loud" is capped in hardware by the series resistor to the jack.
const HEADPHONE_GAINS: [u16; 3] = [UNITY / 4, UNITY / 2, UNITY];
/// The amp stays on this long after a pause, so a quick pause and play doesn't pop twice.
const AMP_HOLD: Duration = Duration::from_millis(1500);
/// Settings are saved this long after the last change.
const SAVE_AFTER: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Card {
    /// Being read.
    Scanning,
    /// No card, or it failed.
    Problem,
    /// A card with no songs.
    Empty,
    Ready,
}

pub struct Ui {
    display: Option<Display>,
    card: Card,
    songs: u16,
    current: u16,
    /// Which way to go past a song that can't be played: +1 or -1.
    direction: i8,
    /// Songs skipped in a row, so a card of only bad songs doesn't loop forever.
    skipped: u16,
    volume: u8,
    headphones: bool,
    playing: bool,
    amp: Amp,
    amp_off_at: Option<Instant>,
    /// The song, volume or output changed since settings.txt was written; save it then.
    save_at: Option<Instant>,
    dirty: bool,
    /// Frames in the current song's picture.
    frames: u16,
    /// The frame on screen, and when to ask for the next one (while playing an animation).
    frame: u16,
    next_frame: Option<Instant>,
    /// A frame has been asked for and not arrived yet.
    frame_pending: bool,
    /// The song's picture (or the music-note icon), without any overlay.
    picture: Frame,
    /// What is on the screen.
    screen: Frame,
    overlay: Option<(Icon, Instant)>,
}

impl Ui {
    pub fn new(display: Option<Display>, amp: Amp) -> Ui {
        Ui {
            display,
            card: Card::Scanning,
            songs: 0,
            current: 0,
            direction: 1,
            skipped: 0,
            volume: 1,
            headphones: false,
            playing: false,
            amp,
            amp_off_at: None,
            save_at: None,
            dirty: false,
            frames: 0,
            frame: 0,
            next_frame: None,
            frame_pending: false,
            picture: Frame::blank(),
            screen: Frame::blank(),
            overlay: None,
        }
    }

    pub async fn run(&mut self) -> ! {
        self.scan().await;
        loop {
            match select4(
                PRESSES.receive(),
                REPLIES.receive(),
                HEADPHONES.wait(),
                Timer::at(self.deadline()),
            )
            .await
            {
                Either4::First(button) => self.press(button).await,
                Either4::Second(reply) => self.reply(reply).await,
                Either4::Third(plugged) => self.headphones_changed(plugged).await,
                Either4::Fourth(()) => self.timers().await,
            }
        }
    }

    /// The next time something is due.
    fn deadline(&self) -> Instant {
        [
            self.overlay.map(|(_, until)| until),
            self.next_frame,
            self.amp_off_at,
            self.save_at,
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(Instant::MAX)
    }

    async fn timers(&mut self) {
        let now = Instant::now();
        if self.amp_off_at.is_some_and(|at| at <= now) {
            self.amp_off_at = None;
            self.amp.set(false);
        }
        if self.save_at.is_some_and(|at| at <= now) {
            self.save_at = None;
            // While playing, it waits for a pause or the end of the song.
            if !self.playing {
                self.save().await;
            }
        }
        if self.overlay.is_some_and(|(_, until)| until <= now) {
            self.overlay = None;
            self.redraw().await;
        }
        if self.next_frame.is_some_and(|at| at <= now) {
            self.next_frame = None;
            if self.playing && !self.frame_pending {
                self.frame_pending = true;
                REQUESTS
                    .send(Request::Frame((self.frame + 1) % self.frames))
                    .await;
            }
        }
    }

    async fn scan(&mut self) {
        self.card = Card::Scanning;
        self.playing = false;
        self.update_amp();
        led::set(led::State::Busy);
        REQUESTS.send(Request::Scan).await;
    }

    async fn press(&mut self, button: Button) {
        log!("button: {:?}", button);
        if self.card != Card::Ready {
            // Every button looks at the card again, so a card put in after power-on works.
            if self.card != Card::Scanning {
                self.scan().await;
            }
            return;
        }
        match button {
            Button::Previous => self.step(-1).await,
            Button::Next => self.step(1).await,
            Button::PlayPause => {
                if self.playing {
                    self.pause().await;
                    self.show_overlay(Icon::Pause).await;
                } else {
                    self.play().await;
                    self.show_overlay(Icon::Play).await;
                }
            }
            Button::Volume => {
                if cfg!(feature = "volume-cycles-output") {
                    // Speaker loud, medium, quiet, then headphones loud, medium, quiet.
                    if self.volume == 0 {
                        self.headphones = !self.headphones;
                        self.volume = 2;
                    } else {
                        self.volume -= 1;
                    }
                    self.update_amp();
                } else {
                    self.volume = (self.volume + 1) % 3;
                }
                self.send_gain().await;
                self.changed();
                self.show_overlay(self.volume_icon()).await;
            }
        }
    }

    fn volume_icon(&self) -> Icon {
        if self.headphones {
            Icon::HeadphoneVolume(self.volume)
        } else {
            Icon::Volume(self.volume)
        }
    }

    async fn headphones_changed(&mut self, plugged: bool) {
        if cfg!(feature = "volume-cycles-output") || plugged == self.headphones {
            return;
        }
        self.headphones = plugged;
        self.update_amp();
        self.send_gain().await;
        if self.card == Card::Ready {
            let icon = if plugged {
                Icon::Headphones
            } else {
                self.volume_icon()
            };
            self.show_overlay(icon).await;
        }
    }

    /// The amp is on while playing to the speaker. After a pause it stays on for a moment;
    /// with headphones in it goes off at once.
    fn update_amp(&mut self) {
        if self.playing && !self.headphones {
            self.amp_off_at = None;
            self.amp.set(true);
        } else if self.headphones {
            self.amp_off_at = None;
            self.amp.set(false);
        } else if self.amp_off_at.is_none() {
            self.amp_off_at = Some(Instant::now() + AMP_HOLD);
        }
    }

    /// The song, volume or output changed: save them once things are quiet.
    fn changed(&mut self) {
        self.dirty = true;
        self.save_at = Some(Instant::now() + SAVE_AFTER);
    }

    async fn save(&mut self) {
        if !self.dirty || self.card != Card::Ready {
            return;
        }
        self.dirty = false;
        REQUESTS
            .send(Request::Save {
                song: self.current,
                volume: self.volume,
                headphones: self.headphones,
            })
            .await;
    }

    async fn play(&mut self) {
        self.playing = true;
        self.update_amp();
        led::set(led::State::Playing);
        REQUESTS.send(Request::Play).await;
        self.schedule_frame(0);
    }

    async fn pause(&mut self) {
        self.playing = false;
        self.next_frame = None;
        self.update_amp();
        led::set(led::State::Off);
        REQUESTS.send(Request::Pause).await;
        if self.dirty {
            self.save_at = Some(Instant::now() + SAVE_AFTER);
        }
    }

    async fn send_gain(&mut self) {
        let gains = if self.headphones {
            HEADPHONE_GAINS
        } else {
            SPEAKER_GAINS
        };
        REQUESTS
            .send(Request::SetGain(gains[self.volume as usize % 3]))
            .await;
    }

    /// Moves to the next song (`by` = 1) or the previous one (-1), wrapping round. Playing
    /// carries on with the new song.
    async fn step(&mut self, by: i8) {
        self.direction = by;
        self.skipped = 0;
        self.open(self.wrap(by)).await;
    }

    async fn open(&mut self, song: u16) {
        if song != self.current {
            self.changed();
        }
        self.current = song;
        self.frames = 0;
        self.next_frame = None;
        REQUESTS.send(Request::Open(song)).await;
    }

    fn wrap(&self, by: i8) -> u16 {
        let n = self.songs as i32;
        ((self.current as i32 + by as i32).rem_euclid(n)) as u16
    }

    /// Asks for the next animation frame after `delay_ms`, if the picture is animated and the
    /// song is playing.
    fn schedule_frame(&mut self, delay_ms: u32) {
        if self.playing && self.frames > 1 {
            self.next_frame = Some(Instant::now() + Duration::from_millis(delay_ms as u64));
        }
    }

    async fn reply(&mut self, reply: Reply) {
        match reply {
            Reply::Scanned {
                songs,
                start,
                volume,
                headphones,
            } => {
                self.songs = songs;
                self.volume = volume;
                if cfg!(feature = "volume-cycles-output") {
                    self.headphones = headphones;
                }
                self.current = start;
                self.dirty = false;
                self.send_gain().await;
                if songs == 0 {
                    self.card = Card::Empty;
                    self.show_icon(Icon::EmptyCard).await;
                    led::set(led::State::CardProblem);
                } else {
                    self.card = Card::Ready;
                    self.skipped = 0;
                    led::set(led::State::Off);
                    self.open(start).await;
                }
            }
            Reply::CardProblem => {
                self.card = Card::Problem;
                self.playing = false;
                self.next_frame = None;
                self.update_amp();
                self.show_icon(Icon::CardProblem).await;
                led::set(led::State::CardProblem);
            }
            Reply::Opened {
                song,
                playable,
                frames,
            } => {
                if song != self.current {
                    // The user has already moved on.
                    return;
                }
                if !playable {
                    self.skipped += 1;
                    if self.skipped >= self.songs {
                        log!("ui: no song on the card can be played");
                        self.card = Card::Empty;
                        self.playing = false;
                        self.update_amp();
                        self.show_icon(Icon::EmptyCard).await;
                        led::set(led::State::CardProblem);
                        return;
                    }
                    self.open(self.wrap(self.direction)).await;
                    return;
                }
                self.skipped = 0;
                self.frames = frames;
                self.frame = 0;
                if frames == 0 {
                    self.show_icon(Icon::MusicNote).await;
                } else {
                    self.frame_pending = true;
                    REQUESTS.send(Request::Frame(0)).await;
                }
                if self.playing {
                    REQUESTS.send(Request::Play).await;
                }
            }
            Reply::Frame {
                song,
                frame,
                delay_ms,
                ok,
            } => {
                self.frame_pending = false;
                if song != self.current {
                    return;
                }
                if ok {
                    self.frame = frame;
                    FRAME.lock(|f| self.picture.0.copy_from_slice(&f.borrow().0));
                    self.redraw().await;
                    self.schedule_frame(delay_ms);
                } else {
                    self.frames = 0;
                    self.show_icon(Icon::MusicNote).await;
                }
            }
            Reply::Ended { song } => {
                if song == self.current && self.playing {
                    self.direction = 1;
                    self.skipped = 0;
                    self.open(self.wrap(1)).await;
                    // Between songs is a safe moment to write the card.
                    self.save().await;
                    self.save_at = None;
                }
            }
        }
    }

    /// Shows `icon` full-screen as the picture.
    async fn show_icon(&mut self, icon: Icon) {
        icons::full_screen(&mut self.picture, icon);
        self.redraw().await;
    }

    async fn show_overlay(&mut self, icon: Icon) {
        self.overlay = Some((icon, Instant::now() + OVERLAY));
        self.redraw().await;
    }

    async fn redraw(&mut self) {
        self.screen.0.copy_from_slice(&self.picture.0);
        if let Some((icon, _)) = self.overlay {
            icons::overlay(&mut self.screen, icon);
        }
        if let Some(d) = self.display.as_mut() {
            d.show(&self.screen).await;
        }
    }
}
