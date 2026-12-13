//! The display module's 4 buttons (K1 to K4 on GP0, GP7, GP8, GP29), top to bottom: previous,
//! play/pause, next, volume. Internal
//! pull-ups; pressed reads low. A press is reported as soon as it is debounced, not on release, so
//! something happens right away. There are no holds or combinations.

use embassy_rp::gpio::Input;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_time::{Duration, Timer};

const DEBOUNCE: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
    Volume,
}

/// Presses, oldest first. A few can queue if the UI is busy drawing.
pub static PRESSES: Channel<CriticalSectionRawMutex, Button, 8> = Channel::new();

#[embassy_executor::task(pool_size = 4)]
pub async fn button_task(button: Button, mut pin: Input<'static>) {
    // A button held at power-on is not a press.
    pin.wait_for_high().await;
    Timer::after(DEBOUNCE).await;
    loop {
        pin.wait_for_low().await;
        Timer::after(DEBOUNCE).await;
        if pin.is_high() {
            // A glitch, not a press.
            continue;
        }
        // Drop the press rather than wait if the queue is full: a small child mashing buttons
        // must not stall anything.
        let _ = PRESSES.try_send(button);
        pin.wait_for_high().await;
        // Let the release bounce settle before looking for the next press.
        Timer::after(DEBOUNCE).await;
    }
}
