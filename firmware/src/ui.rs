//! Core 0: what the buttons do and what the screen shows.
//!
//! The screen shows the current song's picture, or the music-note icon when it has none. Previous
//! and next move through the songs in filename order, wrapping round. A song whose WAV can't be
//! played is skipped. With no card, or no songs on it, the screen shows a card icon, and the next
//! press looks at the card again.

use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Instant, Timer};

use crate::buttons::{Button, PRESSES};
use crate::display::Display;
use crate::frame::Frame;
use crate::icons::{self, Icon};
use crate::led;
use crate::link::{FRAME, REPLIES, REQUESTS, Reply, Request};
use crate::log;

/// How long an icon shows over the picture after a press.
const OVERLAY: Duration = Duration::from_millis(900);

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
    /// The song's picture (or the music-note icon), without any overlay.
    picture: Frame,
    /// What is on the screen.
    screen: Frame,
    overlay: Option<(Icon, Instant)>,
}

impl Ui {
    pub fn new(display: Option<Display>) -> Ui {
        Ui {
            display,
            card: Card::Scanning,
            songs: 0,
            current: 0,
            direction: 1,
            skipped: 0,
            volume: 1,
            picture: Frame::blank(),
            screen: Frame::blank(),
            overlay: None,
        }
    }

    pub async fn run(&mut self) -> ! {
        self.scan().await;
        loop {
            let deadline = self.overlay.map_or(Instant::MAX, |(_, until)| until);
            match select(
                select(PRESSES.receive(), REPLIES.receive()),
                Timer::at(deadline),
            )
            .await
            {
                Either::First(Either::First(button)) => self.press(button).await,
                Either::First(Either::Second(reply)) => self.reply(reply).await,
                Either::Second(()) => {
                    self.overlay = None;
                    self.redraw().await;
                }
            }
        }
    }

    async fn scan(&mut self) {
        self.card = Card::Scanning;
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
            Button::PlayPause => self.show_overlay(Icon::Play).await,
            Button::Volume => {
                self.volume = (self.volume + 1) % 3;
                self.show_overlay(Icon::Volume(self.volume)).await;
            }
        }
    }

    /// Moves to the next song (`by` = 1) or the previous one (-1), wrapping round.
    async fn step(&mut self, by: i8) {
        self.direction = by;
        self.skipped = 0;
        self.current = self.wrap(by);
        self.overlay = None;
        REQUESTS.send(Request::Open(self.current)).await;
    }

    fn wrap(&self, by: i8) -> u16 {
        let n = self.songs as i32;
        ((self.current as i32 + by as i32).rem_euclid(n)) as u16
    }

    async fn reply(&mut self, reply: Reply) {
        match reply {
            Reply::Scanned {
                songs,
                start,
                volume,
            } => {
                self.songs = songs;
                self.volume = volume;
                if songs == 0 {
                    self.card = Card::Empty;
                    self.show_icon(Icon::EmptyCard).await;
                    led::set(led::State::CardProblem);
                } else {
                    self.card = Card::Ready;
                    self.current = start;
                    self.skipped = 0;
                    led::set(led::State::Off);
                    REQUESTS.send(Request::Open(start)).await;
                }
            }
            Reply::CardProblem => {
                self.card = Card::Problem;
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
                        self.show_icon(Icon::EmptyCard).await;
                        return;
                    }
                    self.current = self.wrap(self.direction);
                    REQUESTS.send(Request::Open(self.current)).await;
                    return;
                }
                self.skipped = 0;
                if frames == 0 {
                    self.show_icon(Icon::MusicNote).await;
                } else {
                    REQUESTS.send(Request::Frame(0)).await;
                }
            }
            Reply::Frame { song, ok, .. } => {
                if song != self.current {
                    return;
                }
                if ok {
                    FRAME.lock(|f| self.picture.0.copy_from_slice(&f.borrow().0));
                    self.redraw().await;
                } else {
                    self.show_icon(Icon::MusicNote).await;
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
