//! Text logging over UART0 (GP0 TX) to the debug bridge, 115200 baud.
//!
//! `log!` never blocks: it drops text when the buffer is full. A task sends the buffer out.

use core::fmt;

use embassy_rp::uart::{Async, UartTx};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pipe::Pipe;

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

#[embassy_executor::task]
pub async fn uart_task(mut tx: UartTx<'static, Async>) {
    let mut buf = [0u8; 64];
    loop {
        let n = PIPE.read(&mut buf).await;
        let _ = tx.write(&buf[..n]).await;
    }
}
