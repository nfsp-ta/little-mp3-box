//! Core 1: the SD card. Carries out core 0's requests in order (`link`).

use crate::card::Card;
use crate::link::{FRAME, REPLIES, REQUESTS, Reply, Request};
use crate::log;

#[embassy_executor::task]
pub async fn player_task(card: &'static mut Card) {
    // The open song, for the replies about its picture.
    let mut song = 0;
    loop {
        let request = REQUESTS.receive().await;
        let reply = handle(card, &mut song, request);
        REPLIES.send(reply).await;
    }
}

fn handle(card: &mut Card, current: &mut u16, request: Request) -> Reply {
    match request {
        Request::Scan => match card.scan() {
            Ok((start, volume)) => Reply::Scanned {
                songs: card.songs.len() as u16,
                start,
                volume,
            },
            Err(e) => {
                log!("card: scan failed: {:?}", e);
                Reply::CardProblem
            }
        },
        Request::Open(song) => match card.open_song(song as usize).inspect(|_| *current = song) {
            Ok((info, frames)) => Reply::Opened {
                song,
                playable: info.is_some(),
                frames,
            },
            Err(e) => {
                log!("card: open failed: {:?}", e);
                Reply::CardProblem
            }
        },
        Request::Frame(frame) => {
            let delay = card.read_frame(frame);
            if delay.is_some() {
                FRAME.lock(|f| f.borrow_mut().0.copy_from_slice(&card.frame));
            }
            Reply::Frame {
                song: *current,
                frame,
                delay_ms: delay.unwrap_or(0),
                ok: delay.is_some(),
            }
        }
    }
}
