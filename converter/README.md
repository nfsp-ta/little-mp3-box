# Converter

Turns songs and pictures into the files the music box plays: a 16-bit mono WAV for each song and
a `.pic` for its picture (formats in [PLAN.MD](../PLAN.MD), section 6). It runs in a web browser;
everything happens on your own device, nothing is uploaded, and once the page has been opened it
also works offline.

## Using it

1. Open the converter page and choose songs and pictures, or drop them onto the page. Any song the
   browser can play works (MP3, M4A, OGG, FLAC, WAV). Pictures can be GIF (animated or still), PNG,
   JPEG, BMP or WebP. A picture with the same name as a song goes with it; any other can be picked
   from the list.
2. Put the songs in order and check each picture's preview: it shows the picture exactly as the
   box will, animations included. Pick whether the whole picture shows (with black bars) or it
   fills the screen, the shading, and the brightness. Pictures with a light background usually
   look better with black and white swapped.
3. Press **Save for the SD card**. Unzip the file, delete the old songs and pictures from the card
   (keep `settings.txt`), and copy the new files to the top level of the card.

Files are named `01_name.wav`, `01_name.pic` and so on, so the box plays them in the list's order.

## What it does

- Songs: the browser decodes the file and resamples it to 22,050 Hz (or 44,100 Hz). The converter
  mixes to mono, trims silence at both ends, brings every song to about the same loudness (with a
  soft limit on peaks), fades the first and last 5 ms, and writes 16-bit PCM with dither.
- Pictures: GIF frames are decoded here (with their delays and disposal); other pictures are
  decoded by the browser. Each frame is scaled to 128x64 by averaging, then turned into 1-bit
  pixels by a threshold, error diffusion (Atkinson, for photos) or a fixed pattern (Bayer, steady
  in animations). "Automatic" picks diffusion for still pictures and the pattern for animations.

## Building

The converter is a Rust library (`src/`) compiled to WebAssembly for the page in `web/`.

```sh
# tests
cargo test -p mp3box-format -p mp3box-converter

# web app
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
converter/build-web.sh
python3 -m http.server -d converter/web     # then open http://localhost:8000
```
