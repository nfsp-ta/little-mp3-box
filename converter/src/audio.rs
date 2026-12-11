//! Finishing a song: the browser hands over mono samples at the output rate (it decodes the file
//! and resamples it with its own audio engine); this evens out the loudness, trims silence at
//! the ends, and writes a 16-bit WAV.

use mp3box_format::wav;

/// The device's default rate (PLAN.MD section 3).
pub const DEFAULT_RATE: u32 = 22_050;
/// Loudness that every song is brought to, as the RMS level of its loud parts, in dBFS.
const TARGET_DB: f32 = -15.0;
/// A very quiet song is raised by at most this much, so hiss isn't turned into music.
const MAX_GAIN_DB: f32 = 18.0;
/// Peaks above this are rounded off smoothly instead of clipping.
const KNEE: f32 = 0.7;
/// Silence at the start and end below this level is trimmed.
const SILENCE: f32 = 0.001;
/// Silence kept before and after the music, in seconds.
const KEEP_SILENCE_S: f32 = 0.05;
/// Fade at the very start and end, in seconds, so a song never starts or ends with a click.
const FADE_S: f32 = 0.005;

pub struct Options {
    /// Even out the loudness between songs.
    pub even_loudness: bool,
}

/// Mono samples (-1 to 1) at `rate` to a WAV file.
pub fn to_wav(samples: &[f32], rate: u32, options: &Options) -> Vec<u8> {
    let mut samples = trim(samples, rate).to_vec();
    if options.even_loudness {
        let gain = loudness_gain(&samples, rate);
        for s in samples.iter_mut() {
            *s = soft_limit(*s * gain);
        }
    }
    fade(&mut samples, rate);

    let mut out = Vec::with_capacity(wav::HEADER_LEN + samples.len() * 2);
    out.extend_from_slice(&wav::header(1, rate, samples.len() as u32));
    let mut noise = Noise(0x1234_5678);
    for &s in &samples {
        // Triangular dither of one 16-bit step, so quiet fades don't turn into buzz.
        let d = (noise.next() - noise.next()) * 0.5;
        let v = (s * 32767.0 + d).round().clamp(-32768.0, 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// The samples without the silence at both ends, keeping a little of it.
fn trim(samples: &[f32], rate: u32) -> &[f32] {
    let keep = (KEEP_SILENCE_S * rate as f32) as usize;
    let Some(first) = samples.iter().position(|s| s.abs() > SILENCE) else {
        return &samples[..0];
    };
    let last = samples
        .iter()
        .rposition(|s| s.abs() > SILENCE)
        .unwrap_or(first);
    &samples[first.saturating_sub(keep)..(last + 1 + keep).min(samples.len())]
}

/// The gain that brings the song's loud parts to `TARGET_DB`. Loudness is the RMS of 400 ms
/// blocks, leaving out near-silent blocks and blocks far quieter than the rest (as loudness
/// meters do), so a quiet intro or a long fade doesn't count.
fn loudness_gain(samples: &[f32], rate: u32) -> f32 {
    let block = (rate as usize * 2 / 5).max(1);
    let powers: Vec<f32> = samples
        .chunks(block)
        .map(|c| c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32)
        .filter(|&p| p > 1e-6)
        .collect();
    if powers.is_empty() {
        return 1.0;
    }
    let mean = powers.iter().sum::<f32>() / powers.len() as f32;
    // Blocks within 10 dB of the average.
    let gate = mean * 0.1;
    let loud: Vec<f32> = powers.into_iter().filter(|&p| p >= gate).collect();
    let power = loud.iter().sum::<f32>() / loud.len() as f32;
    let db = 10.0 * power.log10();
    let gain_db = (TARGET_DB - db).min(MAX_GAIN_DB);
    10f32.powf(gain_db / 20.0)
}

/// Leaves samples below `KNEE` alone and bends louder ones smoothly towards 1.0.
fn soft_limit(s: f32) -> f32 {
    let a = s.abs();
    if a <= KNEE {
        return s;
    }
    let room = 1.0 - KNEE;
    let bent = KNEE + room * ((a - KNEE) / room).tanh();
    bent.copysign(s)
}

fn fade(samples: &mut [f32], rate: u32) {
    let n = ((FADE_S * rate as f32) as usize).min(samples.len() / 2);
    let len = samples.len();
    for i in 0..n {
        let g = i as f32 / n as f32;
        samples[i] *= g;
        samples[len - 1 - i] *= g;
    }
}

/// A small, fast random number generator for the dither, from 0 to 1.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        // xorshift32
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(amplitude: f32, seconds: f32, rate: u32) -> Vec<f32> {
        (0..(seconds * rate as f32) as usize)
            .map(|i| amplitude * (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin())
            .collect()
    }

    fn decode(bytes: &[u8]) -> (wav::Info, Vec<i16>) {
        let info = wav::parse(bytes, bytes.len() as u32).unwrap();
        let data = &bytes[info.data_offset as usize..];
        let samples = data
            .chunks(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        (info, samples)
    }

    fn rms(samples: &[i16]) -> f32 {
        let p: f32 = samples.iter().map(|&s| (s as f32 / 32768.0).powi(2)).sum();
        (p / samples.len() as f32).sqrt()
    }

    #[test]
    fn writes_a_wav_the_device_reads() {
        let bytes = to_wav(
            &sine(0.5, 1.0, 22_050),
            22_050,
            &Options {
                even_loudness: false,
            },
        );
        let (info, samples) = decode(&bytes);
        assert_eq!(info.channels, 1);
        assert_eq!(info.rate, 22_050);
        assert_eq!(info.data_offset, 44);
        assert_eq!(samples.len(), 22_050);
        // Faded in.
        assert!(samples[0].abs() < 50);
        assert!(samples.iter().any(|&s| s > 16_000));
    }

    #[test]
    fn evens_out_loudness() {
        let options = Options {
            even_loudness: true,
        };
        let quiet = decode(&to_wav(&sine(0.05, 2.0, 22_050), 22_050, &options)).1;
        let loud = decode(&to_wav(&sine(0.9, 2.0, 22_050), 22_050, &options)).1;
        let (q, l) = (rms(&quiet), rms(&loud));
        assert!((q / l - 1.0).abs() < 0.1, "quiet {q} loud {l}");
        assert!(loud.iter().all(|&s| s.abs() < 32_767));
    }

    #[test]
    fn trims_silence() {
        let mut s = vec![0.0; 22_050];
        s.extend(sine(0.5, 1.0, 22_050));
        s.extend(vec![0.0; 22_050]);
        let (_, samples) = decode(&to_wav(
            &s,
            22_050,
            &Options {
                even_loudness: false,
            },
        ));
        let keep = (KEEP_SILENCE_S * 22_050.0) as usize;
        assert!(samples.len() <= 22_050 + 2 * keep + 1);
        assert!(samples.len() >= 22_050 - 2);
    }

    #[test]
    fn silence_makes_an_empty_song() {
        let (info, _) = {
            let bytes = to_wav(
                &[0.0; 1000],
                22_050,
                &Options {
                    even_loudness: true,
                },
            );
            (bytes.len(), ())
        };
        assert_eq!(info, 44);
    }

    #[test]
    fn soft_limit_is_smooth_and_bounded() {
        assert_eq!(soft_limit(0.5), 0.5);
        assert!(soft_limit(3.0) < 1.0);
        assert!(soft_limit(-3.0) > -1.0);
        assert!(soft_limit(0.8) > soft_limit(0.75));
    }
}
