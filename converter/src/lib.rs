//! The converter behind the web app (PLAN.MD section 8). The browser decodes the songs (mixed to
//! mono and resampled by the browser's own audio engine) and the pictures other than GIFs; this
//! crate does the rest:
//!
//! - `audio`: evens out loudness, trims silence, and writes the 16-bit WAV.
//! - `picture`: decodes GIFs, scales and crops to 128x64, converts to 1-bit and writes `.pic`.
//! - `zip`: packs everything into one zip to unzip onto the card.
//! - `names`: the file names on the card.

pub mod audio;
pub mod names;
pub mod picture;
pub mod zip;

#[cfg(target_arch = "wasm32")]
mod web;
