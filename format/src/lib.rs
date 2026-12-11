//! little-mp3-box's card formats, shared by the firmware and the converter (PLAN.MD section 6):
//!
//! - `pic`: the `.pic` picture and animation files.
//! - `wav`: reading and writing the plain WAV header the device plays.
//! - `settings`: `settings.txt`, written by the device.
//! - `songs`: which files on the card are songs and pictures, and their order.

#![no_std]

pub mod pic;
pub mod settings;
pub mod songs;
pub mod wav;
