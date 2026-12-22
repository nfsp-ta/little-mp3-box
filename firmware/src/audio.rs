//! The song's samples out of GP14 as PWM (slice 7, channel A), into the RC filter (PLAN.MD
//! section 3). Runs on core 1.
//!
//! - The PWM carrier is about 88.2 kHz (TOP 1416 at the 125 MHz system clock, about 10.5 bits),
//!   far above what the filter lets through.
//! - One DMA channel copies compare values from a ring buffer into the PWM, paced by the DMA's own
//!   timer at the song's sample rate, so any rate works. The channel wraps its read address
//!   round the ring by itself; this side only has to stay ahead of it. 8192 samples is 370 ms at
//!   22,050 Hz, far more than a picture read or a FAT lookup takes.
//! - The ring also keeps each sample before the volume is applied, so a volume change is redone
//!   on everything not yet played and is heard at once.
//! - Pausing never jumps: the output ramps back to the middle level, where it rests (a jump is a
//!   click in the headphones). Resuming fades in.

use embassy_rp::pac;
use embassy_rp::pac::dma::vals::{DataSize, TreqSel};
use embassy_rp::peripherals::{DMA_CH2, PIN_14, PWM_SLICE7};
use embassy_rp::pwm::{self, Pwm};
use embassy_rp::{Peri, clocks};
use embassy_time::{Duration, block_for};

use crate::log;

pub const PWM_TOP: u16 = 1416;
const PERIOD: u32 = PWM_TOP as u32 + 1;
/// The compare value for silence.
const MID: u16 = (PERIOD / 2) as u16;
const PWM_SLICE: usize = 7;
const PWM_PIN: usize = 14;
const DMA_CH: usize = 2;

pub const RING_LEN: usize = 8192;
/// The ring's size in bytes, as a power of two for the DMA's address wrapping.
const RING_BITS: u8 = 14;
/// Samples written ahead of the DMA are only rewritten (for a volume change) from this far ahead,
/// so the DMA never reads one being changed.
const REWRITE_MARGIN: u64 = 64;
/// Fade-in when playing starts, in samples.
const FADE_IN: u32 = 512;
/// Gains are fixed point: 1.0 is this.
pub const UNITY: u16 = 32768 - 1;

/// The DMA reads the ring with its address wrapped to `RING_BITS`, so the ring is aligned to its
/// size.
#[repr(C, align(16384))]
struct Ring([u16; RING_LEN]);

static mut RING: Ring = Ring([0; RING_LEN]);
/// The same samples before the volume was applied.
static mut RAW: [i16; RING_LEN] = [0; RING_LEN];

pub struct Audio {
    _pwm: Pwm<'static>,
    _dma: Peri<'static, DMA_CH2>,
    running: bool,
    /// Samples written into the ring since `start`.
    written: u64,
    /// Samples the DMA has played since `start`.
    played: u64,
    /// Where the DMA was in the ring when last looked at.
    last_index: usize,
    /// `written` when the song's data ran out; silence is written after it.
    end: Option<u64>,
    gain: u16,
    /// Samples left to fade in.
    fade: u32,
    /// The last compare value sent, to ramp from when stopping.
    last_value: u16,
}

impl Audio {
    /// Starts the PWM at 0 and ramps it slowly up to the middle level, so the filter's DC-blocking
    /// capacitor charges without a thump (the amp is still off).
    pub fn new(
        slice: Peri<'static, PWM_SLICE7>,
        pin: Peri<'static, PIN_14>,
        dma: Peri<'static, DMA_CH2>,
    ) -> Audio {
        let mut config = pwm::Config::default();
        config.top = PWM_TOP;
        config.compare_a = 0;
        let pwm = Pwm::new_output_a(slice, pin, config);
        // The filter's first stage is 470 Ω: full drive keeps the edges sharp.
        pac::PADS_BANK0
            .gpio(PWM_PIN)
            .modify(|w| w.set_drive(pac::pads::vals::Drive::_12M_A));
        let mut audio = Audio {
            _pwm: pwm,
            _dma: dma,
            running: false,
            written: 0,
            played: 0,
            last_index: 0,
            end: None,
            gain: UNITY,
            fade: 0,
            last_value: 0,
        };
        audio.ramp_to(MID, Duration::from_millis(300));
        audio
    }

    /// Empties the ring for a new start. Fill it with `push`, then `start`.
    pub fn reset(&mut self) {
        self.stop();
        self.written = 0;
        self.played = 0;
        self.last_index = 0;
        self.end = None;
        self.fade = FADE_IN;
    }

    /// Starts the DMA from the start of the ring at `rate` samples per second.
    pub fn start(&mut self, rate: u32) {
        let dma = pac::DMA;
        // The DMA timer runs at clk_sys * X / Y.
        let y = (clocks::clk_sys_freq() + rate / 2) / rate;
        dma.timer(0).write(|w| {
            w.set_x(1);
            w.set_y(y.min(u16::MAX as u32) as u16);
        });
        let ch = dma.ch(DMA_CH);
        let mut ctrl = pac::dma::regs::CtrlTrig(0);
        ctrl.set_en(true);
        ctrl.set_data_size(DataSize::SIZE_HALFWORD);
        ctrl.set_incr_read(true);
        ctrl.set_incr_write(false);
        ctrl.set_ring_sel(false);
        ctrl.set_ring_size(RING_BITS);
        ctrl.set_treq_sel(TreqSel::TIMER0);
        // Chained to itself means not chained.
        ctrl.set_chain_to(DMA_CH as u8);
        ctrl.set_irq_quiet(true);
        ch.read_addr().write_value(ring_address());
        // A halfword written to the compare register lands in both halves; channel B (GP15) is
        // not a PWM pin here, so only A matters.
        ch.write_addr()
            .write_value(pac::PWM.ch(PWM_SLICE).cc().as_ptr() as u32);
        // About 54 hours at 22,050 Hz. Every song starts it again.
        ch.trans_count().write_value(u32::MAX);
        ch.ctrl_trig().write_value(ctrl);
        self.running = true;
    }

    /// Stops the DMA and ramps the output to the middle level. Returns how many samples were
    /// played since `start`.
    pub fn stop(&mut self) -> u64 {
        if self.running {
            self.update_played();
            let dma = pac::DMA;
            dma.chan_abort().write(|w| w.set_chan_abort(1 << DMA_CH));
            while dma.chan_abort().read().chan_abort() != 0 {}
            dma.ch(DMA_CH).ctrl_trig().modify(|w| w.set_en(false));
            self.running = false;
            let now = pac::PWM.ch(PWM_SLICE).cc().read().a();
            self.last_value = now;
            self.ramp_to(MID, Duration::from_millis(15));
        }
        self.played
    }

    /// Moves the output smoothly to `target`.
    fn ramp_to(&mut self, target: u16, time: Duration) {
        const STEPS: u64 = 64;
        let from = self.last_value as i32;
        for i in 1..=STEPS as i32 {
            let v = from + (target as i32 - from) * i / STEPS as i32;
            pac::PWM.ch(PWM_SLICE).cc().modify(|w| w.set_a(v as u16));
            block_for(time / STEPS as u32);
        }
        self.last_value = target;
    }

    fn update_played(&mut self) {
        if !self.running {
            return;
        }
        let index = self.dma_index();
        let moved = (index + RING_LEN - self.last_index) % RING_LEN;
        self.last_index = index;
        self.played += moved as u64;
        if self.played > self.written {
            log!("audio: ran dry by {} samples", self.played - self.written);
            // Played old samples; carry on from here.
            self.written = self.played;
        }
    }

    fn dma_index(&self) -> usize {
        let addr = pac::DMA.ch(DMA_CH).read_addr().read();
        ((addr - ring_address()) / 2) as usize % RING_LEN
    }

    /// Room in the ring for more samples.
    pub fn free(&mut self) -> usize {
        self.update_played();
        RING_LEN - 1 - (self.written - self.played) as usize
    }

    /// Adds samples after the ones already written. Call only with `free()` room.
    pub fn push(&mut self, samples: impl Iterator<Item = i16>) {
        for s in samples {
            let i = (self.written % RING_LEN as u64) as usize;
            let mut v = s;
            if self.fade > 0 {
                v = (v as i32 * (FADE_IN - self.fade) as i32 / FADE_IN as i32) as i16;
                self.fade -= 1;
            }
            // SAFETY: only core 1 writes the ring, and never where the DMA is reading (`free`).
            unsafe {
                (*core::ptr::addr_of_mut!(RAW))[i] = v;
                (*core::ptr::addr_of_mut!(RING)).0[i] = level(v, self.gain);
            }
            self.written += 1;
        }
    }

    /// The song's data has all been written: what follows is silence.
    pub fn mark_end(&mut self) {
        if self.end.is_none() {
            self.end = Some(self.written);
        }
    }

    pub fn ended(&self) -> bool {
        self.end.is_some()
    }

    /// Keeps silence ahead of the DMA once the song has ended. Returns true once the last of
    /// the song has been played.
    pub fn finish(&mut self) -> bool {
        let Some(end) = self.end else {
            return false;
        };
        let free = self.free();
        self.push(core::iter::repeat_n(0, free));
        self.played >= end
    }

    /// Changes the volume, for everything not yet played too.
    pub fn set_gain(&mut self, gain: u16) {
        self.gain = gain;
        self.update_played();
        let from = if self.running {
            self.played + REWRITE_MARGIN
        } else {
            self.played
        };
        for n in from..self.written {
            let i = (n % RING_LEN as u64) as usize;
            // SAFETY: as in `push`; these samples are ahead of the DMA.
            unsafe {
                let raw = (*core::ptr::addr_of!(RAW))[i];
                (*core::ptr::addr_of_mut!(RING)).0[i] = level(raw, gain);
            }
        }
    }
}

fn ring_address() -> u32 {
    core::ptr::addr_of!(RING) as u32
}

/// A sample at `gain` to a PWM compare value.
fn level(sample: i16, gain: u16) -> u16 {
    let s = (sample as i32 * gain as i32) >> 15;
    (((s + 32768) as u32 * PERIOD) >> 16) as u16
}
