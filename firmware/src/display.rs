//! The SSD1315 OLED, 128x64, on I2C1 (SDA GP2, SCL GP3). It speaks the SSD1306 command set. The
//! whole screen is sent as one frame each time: 1 KB, about 25 ms at 400 kHz.

use embassy_rp::i2c::{Async, I2c};
use embassy_rp::peripherals::I2C1;
use ssd1306::command::AddrMode;
use ssd1306::mode::BasicMode;
use ssd1306::prelude::*;
use ssd1306::{I2CDisplayInterface, Ssd1306Async};

use crate::frame::Frame;

pub struct Display {
    oled: Ssd1306Async<I2CInterface<I2c<'static, I2C1, Async>>, DisplaySize128x64, BasicMode>,
}

impl Display {
    /// Returns `None` when the display does not answer, so the music still plays.
    pub async fn new(i2c: I2c<'static, I2C1, Async>) -> Option<Display> {
        let mut oled = Ssd1306Async::new(
            I2CDisplayInterface::new(i2c),
            DisplaySize128x64,
            DisplayRotation::Rotate0,
        );
        oled.init_with_addr_mode(AddrMode::Horizontal).await.ok()?;
        Some(Display { oled })
    }

    pub async fn show(&mut self, frame: &Frame) {
        // The draw area is set every time, so a glitch on the bus can't leave the picture shifted.
        let ok = self.oled.set_draw_area((0, 0), (128, 64)).await.is_ok()
            && self.oled.draw(&frame.0).await.is_ok();
        if !ok {
            crate::log!("display: write failed");
        }
    }

    pub async fn set_on(&mut self, on: bool) {
        let _ = self.oled.set_display_on(on).await;
    }
}
