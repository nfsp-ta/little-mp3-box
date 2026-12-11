//! little-mp3-box firmware.
//!
//! - Core 0: the UI. Buttons and the display (`ui`).
//! - Core 1: the SD card and the audio (`player`, `audio`). Core 0 asks it for songs and
//!   pictures (`link`).
//!
//! Milestone 1: the display and the 4 buttons, with built-in icons.
//! Milestone 2: songs listed from the SD card, each shown by its picture.
//! Milestone 4: songs play as PWM on GP28, with 3 volume steps.
//! Milestone 5: animated pictures play while the song plays.
//! Milestone 6: headphone sense (GP29) and the speaker amp's power switch (GP27).
//! Milestone 8: the last song and the volume are saved to settings.txt on the card.
//!
//! Pins are listed in PLAN.MD, section 2.

#![no_std]
#![no_main]

mod audio;
mod buttons;
mod card;
mod display;
mod frame;
mod icons;
mod led;
mod link;
mod log;
mod output;
mod player;
mod sd_spi;
mod ui;

use core::ptr::addr_of_mut;

use embassy_executor::{Executor, Spawner};
use embassy_rp::bind_interrupts;
use embassy_rp::dma;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::i2c::{self, I2c};
use embassy_rp::multicore::{Stack, spawn_core1};
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, I2C1, PIO0};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::spi::{self, Spi};
use embassy_rp::uart::{self, UartTx};
use panic_halt as _;
use static_cell::StaticCell;

use buttons::Button;
use card::Card;
use display::Display;
use ui::Ui;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>, dma::InterruptHandler<DMA_CH1>;
    I2C1_IRQ => i2c::InterruptHandler<I2C1>;
});

/// Core 1 makes blocking SD card calls (embedded-sdmmc keeps 512-byte blocks on the stack), so it
/// gets a generous stack.
const CORE1_STACK_SIZE: usize = 16 * 1024;
static mut CORE1_STACK: Stack<CORE1_STACK_SIZE> = Stack::new();
static CORE1_EXECUTOR: StaticCell<Executor> = StaticCell::new();
/// Static, so it never moves through core 1's stack.
static CARD: StaticCell<Card> = StaticCell::new();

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

    // SD card on SPI0: SCK GP6, MOSI GP7, MISO GP4, CS GP5. Only core 1 uses it.
    let mut sd_config = spi::Config::default();
    sd_config.frequency = 400_000;
    let sd_spi = Spi::new_blocking(p.SPI0, p.PIN_6, p.PIN_7, p.PIN_4, sd_config);
    let card = CARD.init(Card::new(
        sd_spi::SdSpi::new(sd_spi),
        Output::new(p.PIN_5, Level::High),
    ));

    let (pwm_slice, pwm_pin, audio_dma) = (p.PWM_SLICE6, p.PIN_28, p.DMA_CH2);
    spawn_core1(
        p.CORE1,
        unsafe { &mut *addr_of_mut!(CORE1_STACK) },
        move || {
            // Audio PWM on GP28 (slice 6 A), fed by DMA channel 2.
            let audio = audio::Audio::new(pwm_slice, pwm_pin, audio_dma);
            let executor = CORE1_EXECUTOR.init(Executor::new());
            executor.run(|spawner| spawner.spawn(player::player_task(card, audio).unwrap()))
        },
    );

    spawner.spawn(buttons::button_task(Button::Previous, Input::new(p.PIN_8, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::PlayPause, Input::new(p.PIN_15, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::Next, Input::new(p.PIN_26, Pull::Up)).unwrap());
    spawner.spawn(buttons::button_task(Button::Volume, Input::new(p.PIN_14, Pull::Up)).unwrap());

    // Display on I2C1: SDA GP2, SCL GP3.
    let mut i2c_config = i2c::Config::default();
    i2c_config.frequency = 400_000;
    let i2c = I2c::new_async(p.I2C1, p.PIN_3, p.PIN_2, Irqs, i2c_config);
    let display = Display::new(i2c).await;
    if display.is_none() {
        log!("display: not found");
    }

    // Amp power: off until something plays.
    let amp = output::Amp::new(Output::new(p.PIN_27, Level::Low));
    // Headphone sense on GP29 (Plan A). Plan B leaves the pin alone.
    #[cfg(not(feature = "volume-cycles-output"))]
    spawner.spawn(output::headphone_task(Input::new(p.PIN_29, Pull::Up)).unwrap());

    Ui::new(display, amp).run().await
}
