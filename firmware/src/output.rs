//! Where the sound goes: the speaker amp's power switch (GP27) and the headphone sense (GP29).
//! PLAN.MD sections 4 and 5.
//!
//! - The amp draws a few mA even when silent, so it is only on while playing to the speaker.
//! - Headphones: GP29 has its pull-up and goes to the jack's tip through about 10 kΩ. With no plug
//!   the tip floats up to 3.3 V; an earbud (16-32 Ω to the sleeve) pulls it near GND. The music
//!   on the tip is tens of mV, far below the input threshold, and the reading has to hold for
//!   300 ms before it counts.

// Plan B builds have no headphone sense.
#![cfg_attr(feature = "volume-cycles-output", allow(dead_code))]

use embassy_rp::gpio::{Input, Output};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer};

/// Whether headphones are plugged in: sent once at start-up and then on every change.
pub static HEADPHONES: Signal<CriticalSectionRawMutex, bool> = Signal::new();

const POLL: Duration = Duration::from_millis(50);
/// Readings in a row that must agree: 300 ms.
const STEADY: u32 = 6;

#[embassy_executor::task]
pub async fn headphone_task(pin: Input<'static>) {
    let mut reported = None;
    let mut candidate = pin.is_low();
    let mut count = 0;
    loop {
        let now = pin.is_low();
        if now == candidate {
            count += 1;
        } else {
            candidate = now;
            count = 1;
        }
        if count >= STEADY && reported != Some(candidate) {
            reported = Some(candidate);
            crate::log!("headphones: {}", if candidate { "in" } else { "out" });
            HEADPHONES.signal(candidate);
        }
        Timer::after(POLL).await;
    }
}

/// The TDA2822M's power, through the SS8550 high-side switch driven by a 2N3904 from GP27.
/// High turns the amp on.
pub struct Amp(Output<'static>);

impl Amp {
    /// `pin` must start low (off).
    pub fn new(pin: Output<'static>) -> Amp {
        Amp(pin)
    }

    pub fn set(&mut self, on: bool) {
        if self.0.is_set_high() != on {
            crate::log!("amp: {}", if on { "on" } else { "off" });
            self.0.set_level(on.into());
        }
    }
}
