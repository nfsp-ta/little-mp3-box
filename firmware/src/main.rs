//! little-mp3-box firmware.
//!
//! Milestone 1: the display and the 4 buttons. Each press shows that button's icon.
//!
//! Pins are listed in PLAN.MD, section 2.

#![no_std]
#![no_main]

mod buttons;
mod display;
mod frame;
mod icons;
mod led;
mod log;

use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::dma;
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::i2c::{self, I2c};
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, I2C1, PIO0};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::uart::{self, UartTx};
use panic_halt as _;

use buttons::{Button, PRESSES};
use display::Display;
use frame::Frame;
use icons::Icon;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>;
    I2C1_IRQ => i2c::InterruptHandler<I2C1>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Debug log on UART0 TX (GP0), 115200 baud.
    let uart = UartTx::new(p.UART0, p.PIN_0, p.DMA_CH1, Irqs, uart::Config::default());
    spawner.spawn(log::uart_task(uart).unwrap());
    log!("little-mp3-box starting");

    let Pio {
        mut common, sm0, ..
    } = Pio::new(p.PIO0, Irqs);
    let program = PioWs2812Program::new(&mut common);
    let led = PioWs2812::new(&mut common, sm0, p.DMA_CH0, Irqs, p.PIN_16, &program);
    spawner.spawn(led::led_task(led).unwrap());
    led::set(led::State::Busy);

    spawner.spawn(buttons::button_task(Button::Previous, Input::new(p.PIN_8, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::PlayPause, Input::new(p.PIN_15, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::Next, Input::new(p.PIN_26, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::Volume, Input::new(p.PIN_14, Pull::Up)).unwrap());

    // Display on I2C1: SDA GP2, SCL GP3.
    let mut i2c_config = i2c::Config::default();
    i2c_config.frequency = 400_000;
    let i2c = I2c::new_async(p.I2C1, p.PIN_3, p.PIN_2, Irqs, i2c_config);
    let mut display = Display::new(i2c).await;
    if display.is_none() {
        log!("display: not found");
    }

    let mut frame = Frame::blank();
    icons::full_screen(&mut frame, Icon::MusicNote);
    if let Some(d) = display.as_mut() {
        d.show(&frame).await;
    }
    led::set(led::State::Off);

    let mut volume = 1u8;
    loop {
        let button = PRESSES.receive().await;
        log!("button: {:?}", button);
        let icon = match button {
            Button::Previous => Icon::Previous,
            Button::PlayPause => Icon::Play,
            Button::Next => Icon::Next,
            Button::Volume => {
                volume = (volume + 1) % 3;
                Icon::Volume(volume)
            }
        };
        icons::full_screen(&mut frame, icon);
        if let Some(d) = display.as_mut() {
            d.show(&frame).await;
        }
    }
}
