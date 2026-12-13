//! Text logging over USB: the board shows up as a USB serial port (CDC ACM) on a computer, so
//! plain `picocom /dev/ttyACM0` (or any serial terminal) shows the log. There is no debug UART:
//! every long-edge pin is in use (PLAN.MD section 2).
//!
//! `log!` never blocks: it drops text when the buffer is full, as it is while no computer is
//! listening. A task sends the buffer out.

use core::fmt;

use embassy_futures::join::join;
use embassy_rp::Peri;
use embassy_rp::peripherals::USB;
use embassy_rp::usb::{Driver, InterruptHandler};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pipe::Pipe;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::{Builder, Config};
use static_cell::{ConstStaticCell, StaticCell};

pub static PIPE: Pipe<CriticalSectionRawMutex, 1024> = Pipe::new();

pub struct Writer;

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let _ = PIPE.try_write(s.as_bytes());
        Ok(())
    }
}

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {{
        use core::fmt::Write as _;
        let _ = write!($crate::log::Writer, "{}: ", embassy_time::Instant::now().as_millis());
        let _ = write!($crate::log::Writer, $($arg)*);
        let _ = $crate::log::Writer.write_str("\r\n");
    }};
}

embassy_rp::bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => InterruptHandler<USB>;
});

/// pid.codes test IDs, as sloppy-sampler uses.
const VID: u16 = 0x1209;
const PID: u16 = 0x0001;

static CONFIG_DESCRIPTOR: ConstStaticCell<[u8; 128]> = ConstStaticCell::new([0; 128]);
static BOS_DESCRIPTOR: ConstStaticCell<[u8; 32]> = ConstStaticCell::new([0; 32]);
static CONTROL_BUF: ConstStaticCell<[u8; 64]> = ConstStaticCell::new([0; 64]);
static STATE: StaticCell<State> = StaticCell::new();

#[embassy_executor::task]
pub async fn usb_task(usb: Peri<'static, USB>) {
    let driver = Driver::new(usb, Irqs);
    let mut config = Config::new(VID, PID);
    config.manufacturer = Some("little-mp3-box");
    config.product = Some("little-mp3-box log");
    config.max_power = 100;
    config.max_packet_size_0 = 64;

    let mut builder = Builder::new(
        driver,
        config,
        CONFIG_DESCRIPTOR.take(),
        BOS_DESCRIPTOR.take(),
        &mut [],
        CONTROL_BUF.take(),
    );
    let mut class = CdcAcmClass::new(&mut builder, STATE.init(State::new()), 64);
    let mut device = builder.build();

    let send = async {
        let mut buf = [0u8; 64];
        loop {
            class.wait_connection().await;
            loop {
                let n = PIPE.read(&mut buf).await;
                if class.write_packet(&buf[..n]).await.is_err() {
                    // Unplugged or the port was closed: the text is dropped.
                    break;
                }
            }
        }
    };
    join(device.run(), send).await;
}
