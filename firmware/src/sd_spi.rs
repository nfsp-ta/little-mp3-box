//! The SD card's SPI bus (SPI0): embassy's blocking SPI, except that moving a block of data keeps
//! the transmit and receive FIFOs full instead of finishing one byte before starting the next.
//! That is what lets reads run near the speed of the clock; byte by byte, the CPU's waiting for
//! each byte spent more time than the bytes did on the wire.

use embassy_rp::peripherals::SPI0;
use embassy_rp::spi::{Blocking, Error, Spi};
use embedded_hal_1::spi::{ErrorType, SpiBus};

pub struct SdSpi(Spi<'static, SPI0, Blocking>);

impl SdSpi {
    pub fn new(spi: Spi<'static, SPI0, Blocking>) -> SdSpi {
        SdSpi(spi)
    }

    pub fn set_frequency(&mut self, hz: u32) {
        self.0.set_frequency(hz);
    }

    pub fn blocking_write(&mut self, words: &[u8]) -> Result<(), Error> {
        self.0.blocking_write(words)
    }
}

impl ErrorType for SdSpi {
    type Error = Error;
}

impl SpiBus<u8> for SdSpi {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Error> {
        words.fill(0xFF);
        transfer(words);
        Ok(())
    }

    fn write(&mut self, words: &[u8]) -> Result<(), Error> {
        self.0.blocking_write(words)
    }

    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Error> {
        SpiBus::transfer(&mut self.0, read, write)
    }

    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Error> {
        transfer(words);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), Error> {
        SpiBus::flush(&mut self.0)
    }
}

/// Sends `words` and replaces them with what came back. At most 8 bytes are in flight (the
/// receive FIFO's size), so nothing is lost. Runs from RAM: from flash it waits for the
/// instruction cache, which the other core shares.
#[unsafe(link_section = ".data.sd_spi_transfer")]
#[inline(never)]
fn transfer(words: &mut [u8]) {
    // Only the registers that move data; the bus itself is set up by embassy's `Spi`.
    let spi = unsafe { rp2040_pac::SPI0::steal() };
    let len = words.len();
    let (mut sent, mut received) = (0, 0);
    while received < len {
        while sent < len && sent - received < 8 && spi.sspsr().read().tnf().bit_is_set() {
            spi.sspdr()
                .write(|w| unsafe { w.data().bits(words[sent] as u16) });
            sent += 1;
        }
        while received < sent && spi.sspsr().read().rne().bit_is_set() {
            words[received] = spi.sspdr().read().data().bits() as u8;
            received += 1;
        }
    }
}
