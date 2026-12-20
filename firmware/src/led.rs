//! The onboard WS2812 LED (GP16), for development: it shows the state at a glance without the
//! display or the debug log. Kept dim, since it shines through a 3D-printed case.

use embassy_rp::peripherals::PIO0;
use embassy_rp::pio_programs::ws2812::{Grb, PioWs2812};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use smart_leds::RGB8;

pub type Led = PioWs2812<'static, PIO0, 0, 1, Grb>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Off,
    /// Starting up, or reading the card.
    Busy,
    Playing,
    /// No card, no songs, or the card failed.
    CardProblem,
}

static STATE: Signal<CriticalSectionRawMutex, State> = Signal::new();

pub fn set(state: State) {
    STATE.signal(state);
}

fn color(state: State) -> RGB8 {
    match state {
        State::Off => RGB8::new(0, 0, 0),
        State::Busy => RGB8::new(0, 0, 8),
        State::Playing => RGB8::new(0, 6, 0),
        State::CardProblem => RGB8::new(10, 0, 0),
    }
}

#[embassy_executor::task]
pub async fn led_task(mut led: Led) {
    loop {
        let state = STATE.wait().await;
        led.write(&[color(state)]).await;
    }
}
