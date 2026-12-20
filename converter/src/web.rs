//! What the web page calls. Everything crosses as numbers, strings and byte arrays.

use wasm_bindgen::prelude::*;

use crate::audio;
use crate::picture::{self, Dither, Fit};

/// Mono samples (-1 to 1) at `rate` to a WAV file for the card.
#[wasm_bindgen]
pub fn song_wav(samples: &[f32], rate: u32, even_loudness: bool) -> Vec<u8> {
    audio::to_wav(samples, rate, &audio::Options { even_loudness })
}

/// The card's base name for the song at `position` (from 0) of `count`.
#[wasm_bindgen]
pub fn base_name(position: usize, count: usize, name: &str) -> String {
    crate::names::base_name(position, count, name)
}

#[wasm_bindgen]
pub struct Picture(picture::Picture);

#[wasm_bindgen]
impl Picture {
    /// A still picture from a canvas's RGBA pixels.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Result<Picture, String> {
        picture::Picture::from_rgba(width, height, rgba).map(Picture)
    }

    /// A GIF, still or animated.
    pub fn from_gif(bytes: &[u8]) -> Result<Picture, String> {
        picture::Picture::from_gif(bytes).map(Picture)
    }

    pub fn frame_count(&self) -> usize {
        self.0.frame_count()
    }

    /// The `.pic` file. `fit` is "whole" or "fill"; `dither` is "none", "diffuse" or "pattern".
    pub fn render(&self, fit: &str, dither: &str, invert: bool, brightness: i32) -> Vec<u8> {
        let options = picture::Options {
            fit: if fit == "fill" { Fit::Fill } else { Fit::Whole },
            dither: match dither {
                "diffuse" => Dither::Diffuse,
                "pattern" => Dither::Pattern,
                _ => Dither::None,
            },
            invert,
            brightness: brightness.clamp(-100, 100),
        };
        self.0.render(&options)
    }
}

#[wasm_bindgen]
pub struct Zip(crate::zip::Zip);

#[wasm_bindgen]
impl Zip {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Zip {
        Zip(crate::zip::Zip::new())
    }

    pub fn add(&mut self, name: &str, data: &[u8]) {
        self.0.add(name, data);
    }

    pub fn finish(self) -> Vec<u8> {
        self.0.finish()
    }
}

impl Default for Zip {
    fn default() -> Self {
        Self::new()
    }
}
