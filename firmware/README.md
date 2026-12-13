# little-mp3-box firmware

Embassy application for the RP2040-Zero. Pins follow the perfboard pin map in
[PLAN.MD](../PLAN.MD), section 2: SD on SPI0 (CS GP1, SCK GP2, MOSI GP3, MISO GP4), display on
I2C1 (SDA GP26, SCL GP27), keys K1 to K4 on GP0, GP7, GP8 and GP29, audio PWM on GP14, amp enable
on GP15, headphone sense on GP28, LED on GP16.

This is its own Cargo project (not part of the workspace) because it builds for the RP2040's
`thumbv6m-none-eabi` target; `.cargo/config.toml` sets that target for everything in this folder.

## Build and flash

```sh
rustup target add thumbv6m-none-eabi     # once; rust-toolchain.toml also asks for it
cd firmware
cargo build --release
python3 ../tools/elf2uf2.py target/thumbv6m-none-eabi/release/little-mp3-box-firmware box.uf2
```

Hold BOOT and tap RESET so the board shows up as a USB drive (`RPI-RP2`), then copy `box.uf2` onto
it. With [picotool](https://github.com/raspberrypi/picotool) installed, `cargo run --release`
builds and flashes in one step. CI builds both UF2 files as the `firmware-uf2` artifact.

Build with `--features volume-cycles-output` for Plan B headphones (PLAN.MD section 4): no plug
sensing, and the volume button cycles speaker loud, medium, quiet, then headphones loud, medium,
quiet.

Don't connect USB while the batteries are in until backfeed has been checked (PLAN.MD section 5).

## Logs

Plain text over USB: the board shows up as a USB serial port (`/dev/ttyACM0` on Linux, a COM
port on Windows), so open it with any terminal program, for example `picocom /dev/ttyACM0`. There
is no debug UART, since the perfboard pin map uses every long-edge pin. Button
presses, card scans, songs that can't be played, the amp and headphones switching, settings saves,
and any audio underrun ("ran dry") are logged.

## How it works

- **Core 0, the UI** (`ui.rs`): buttons, display, headphone sense, amp switch. It owns the state
  (which song, playing or not, volume) and asks core 1 for everything on the card.
- **Core 1, the card and the audio** (`player.rs`, `card.rs`, `audio.rs`): the only user of the
  SD card. It carries out core 0's requests in order (`link.rs`) and keeps the audio ring topped
  up in between, every 10 ms while playing.
- **Audio**: one DMA channel copies compare values from an 8192-sample ring (370 ms at 22 kHz)
  into the PWM on GP14 (slice 7), paced by the DMA timer at the song's rate. The carrier is 88.2 kHz (TOP
  1416, about 10.5 bits). WAVs can be mono or stereo (mixed to mono), 16-bit, 8-48 kHz.
- **Pictures**: core 0 asks for one frame at a time; core 1 reads 1 KB and hands it over in a
  shared buffer. Animations play only while the song plays.
- **Settings**: `settings.txt` in the card's root, read at power-on, written 3 s after the song or
  volume changes, but only while paused or between songs.

## What to check on the hardware, milestone by milestone

1. **Display and buttons**: at power-on the screen shows a card icon (no card) or the first
   song's picture. Each press is logged.
2. **SD card**: songs are listed in filename order (see the log); previous and next show each
   picture, the music note for a song without one, and a card with an X with no card. Pull the
   card and press a button: the X shows; put it back and press again: it reads the card.
3. **Converter**: see [converter/README.md](../converter/README.md).
4. **Audio**: earbuds on the filter first. Listen for clicks at pause and resume, and for
   "ran dry" in the log. Then the amp and speaker: set the trim pot at "loud".
5. **Animations**: the biggest animation with the longest song; watch the log for "ran dry".
6. **Headphones and amp**: plug and unplug while playing; the amp should switch off at once
   with headphones in. If the sense misfires, build Plan B.
7. **Battery**: measure current idle, playing, and during card reads.
8. **Settings**: change song and volume, pause, wait 3 s, power off and on.
