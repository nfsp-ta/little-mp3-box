# little-mp3-box plan

A music box for a 3-year-old: an RP2040-Zero plays songs from a microSD card, shows a picture or
animation for each one on a small OLED, and has four buttons. Songs and pictures are prepared on a
computer by a browser-based converter, so the device only streams ready-to-play data.

Favor simple, robust and repairable over clever. Test each milestone on real hardware before
starting the next.

## 1. Decisions so far

| Topic | Decision |
| --- | --- |
| Board | RP2040-Zero |
| Language | Rust on embassy-rp, reusing code from sloppy-sampler (display, buttons, SD card, settings) |
| Display | Same module as sloppy-sampler: SSD1315 OLED, 128x64, white, I2C, 4 buttons that connect to GND when pressed |
| SD card | Same module as sloppy-sampler, powered from 3V3, on SPI0 |
| Buttons | Top to bottom: previous, play/pause, next, volume. One press, one action. No holds or combos |
| Volume | 3 steps (quiet, medium, loud). "Loud" is capped in hardware by a trim pot |
| Song format | Uncompressed WAV made by the converter. No MP3 decoding on the device in the MVP |
| Picture format | Raw 1-bit frames made by the converter. No GIF or BMP decoding on the device |
| Converter | Browser app (Rust compiled to WebAssembly), like sloppy-sampler's converter |
| Amp | TDA2822M (8-pin DIP), bridged into one small 8 Ω speaker |
| Audio out | RP2040 PWM, through PortaSorta's two-stage RC filter |
| Headphones | 3.5 mm TRS jack (3 contacts, no switch), fed from the RC filter, not from the amp |
| Power | 4x AA alkaline, a power switch, two 1N4148 to the board's 5V pin, battery direct to the amp through a transistor switch |
| Last song | Saved to a settings file on the SD card, not to flash |
| Parts | Ash's inventory is the Google Sheet "Electronic Parts Inventory" in the Drive folder "Claude" |

Stretch goals, not in the MVP:

- MP3 playback in Rust on the device (a no_std decoder crate, or one written from scratch).
- USB drive mode, so songs can be loaded over USB-C with the box closed (sloppy-sampler has this).

## 2. Pin map (RP2040-Zero)

The pin map was reworked for the perfboard layout in [docs/hardware/perfboard.md](docs/hardware/perfboard.md),
so every part sits next to its Zero pin. Everything is on the Zero's long edges. GP9-GP13 (short bottom
edge) are not used. With USB-C at the top, the left edge reads 5V, GND, 3V3, GP29, GP28, GP27, GP26,
GP15, GP14 and the right edge reads GP0 to GP8.

| Pin | Use | Notes |
| --- | --- | --- |
| GP0 | SD MISO (SPI0 RX) | One short jumper to the module's header |
| GP1 | unused | Pin left unsoldered |
| GP2 | SD SCK (SPI0) | |
| GP3 | SD MOSI (SPI0 TX) | |
| GP4 | SD CS | |
| GP5 | unused | Pin left unsoldered, it sits next to the SD header |
| GP6 | OLED key K1: previous | Internal pull-up, pressed reads low |
| GP7 | OLED key K2: play/pause | |
| GP8 | OLED key K3: next | |
| GP14 | Audio PWM out | PWM slice 7, channel A |
| GP15 | Amp power enable | High turns the amp on |
| GP16 | Onboard WS2812 LED | Error and status blinks while developing |
| GP26 | Display SDA (I2C1) | |
| GP27 | Display SCL (I2C1) | |
| GP28 | Headphone sense | Input, see section 4 |
| GP29 | OLED key K4: volume | |

There is no debug UART any more, since every long-edge pin is in use. Log over USB. The first draft of
this map matched sloppy-sampler's PCB, which put the SD card on GP4-GP7 and the display on GP2/GP3.

## 3. Audio

### Songs

- The converter writes each song as a WAV: 16-bit, mono, 22,050 Hz, with the plain 44-byte header
  (same layout sloppy-sampler streams). 22 kHz is plenty through this filter and a small speaker,
  and halves the card reads. The rate is a converter setting, so 44.1 kHz stays possible.
- Space: about 160 MB per hour at 22 kHz (320 MB at 44.1 kHz). An 8 GB card holds over 40 hours.

### PWM output

- PWM on GP14. Carrier about 88.2 kHz (4 PWM periods per sample at 22.05 kHz), which at the default
  125 MHz system clock gives a TOP of about 1417, roughly 10.5 bits.
- DMA feeds the PWM compare value from a ring buffer, paced by the DMA's own timer at the song's
  sample rate (so any rate works). PortaSorta paces by the PWM wrap instead; with the timer the
  ring holds four times as long and the carrier doesn't have to divide the sample rate.
- Volume is applied in software by scaling samples (3 steps, or 6 with Plan B in section 4).

### RC filter

PortaSorta's filter, built from parts on hand:

```
GP14 ── 470 Ω ──┬── 1 kΩ ──┬── 10 µF ──> to the trim pot (speaker) and headphone resistor
               47 nF       22 nF
                │          │
               GND        GND
```

Calculated (unloaded): -3 dB at about 3.5 kHz, -11 dB at 10 kHz, carrier down about 44 dB. It was
tuned to match an old keyboard's dull output, so it may sound muffled for songs.

Brighter variant, swapping the two caps: 470 Ω / 22 nF then 1 kΩ / 10 nF. About -3 dB at 7.5 kHz,
-4.5 dB at 10 kHz, carrier down about 31 dB. Try both on the breadboard and keep the one that
sounds better.

### Speaker path

From the TDA2822M datasheet (ST, Figure 2, bridge test circuit). Pin 1 OUT1, 2 Vs, 3 OUT2,
4 GND, 5 IN2-, 6 IN2+, 7 IN1+, 8 IN1-.

```
filter out ── 220 kΩ (47 kΩ for a 2 kΩ trimmer) ──┬──> pin 7 (IN1+)
                     trimmer, as a variable resistor (replaces the datasheet's 10 kΩ R1)
                      │
                     GND

pin 6 (IN2+) ── GND
pin 8 (IN1-) ── 10 µF (+ toward pin 8) ── pin 5 (IN2-)
pin 5 (IN2-) ── 10 nF ── GND
pin 1 (OUT1) ── speaker ── pin 3 (OUT2)
pin 1 ── 4.7 Ω ── 100 nF ── GND        (Zobel)
pin 3 ── 4.7 Ω ── 100 nF ── GND        (Zobel)
pin 2 (Vs) ── 10 µF and 220 µF (two 100 µF in parallel on hand) ── GND, close to the chip
pin 4 ── GND
```

- The amp's gain is fixed at about 39 dB (x89) in bridge mode. Full output into 8 Ω at 6 V
  (about 1.35 W) needs only about 37 mV rms at pin 7, while the filter gives up to about 1.1 V rms.
  So the input divider must cut the signal by about 30 times at most.
- The 47 kΩ and the trimmer form that divider. With a 2 kΩ trimmer, the maximum is about 1/25.
  Scale the 47 kΩ to the trimmer value on hand so the trimmer at its top gives about 1/25.
- Set the trimmer once with the software volume at "loud", at a child's listening distance, then
  don't touch it. This is the hardware cap on loudness.
- The datasheet lists 6 mA typical (9 mA max) quiescent current at 6 V, which is why the amp is
  switched off while paused.

## 4. Headphones

Ash found that PortaSorta's PWM through a two-stage RC filter drove earbuds loud enough, so the
headphones come off the filter, not the amp.

```
filter out ── series resistor R_hp ──┬── jack tip
                                    └── jack ring
jack sleeve ── GND
```

- Tip and ring are both fed (mono to both ears). R_hp sets a hard maximum level for little ears.
  Start around 220 Ω and pick the final value by listening at "loud".
- If PWM alone is too quiet, Ash has an LM386. It would need a divider in front, since its
  minimum gain of 20 is a lot for earbuds.

### Detecting a plug (Plan A)

The jacks have only 3 contacts, so there is no switch to tell when a plug is in. Plan A senses it
electrically:

- GP28, with its internal pull-up, connects to the tip through about 10 kΩ.
- No plug: the tip sits at 3.3 V, so GP28 reads high.
- Earbuds in: the earbud (16-32 Ω) to the sleeve pulls the tip near GND, so GP28 reads low.
- The audio on the tip is tens of mV, far below the input threshold. The firmware also debounces
  the reading over a few hundred ms.
- The headphone branch needs its own series DC-blocking capacitor (10 µF, after R_hp, on the tip
  side): without it, the DC path from the tip through R_hp and the amp's input divider to ground
  holds the tip near 1.5 V with no plug in, and the sense reading is ambiguous. With the cap the tip
  floats to 3.3 V with no plug. With 220 Ω in series the cap's corner is about 63 Hz.
- The DC through the earbuds is about 3.3 V / 50 kΩ, under 0.1 mA, which they won't notice.
- Plugging in may give a small click as the DC-blocking cap settles. Check it at milestone 6.

When headphones are in, the firmware turns the amp off (GP15) and switches to headphone volume.

### Plan B, if sensing is unreliable

No sensing. The volume button cycles through six settings: speaker loud, medium, quiet, then
headphones loud, medium, quiet (amp off for the headphone ones). The picture shows which by an
icon, not text.

## 5. Power

```
4x AA ── power switch ──┬── 1N4148 ── 1N4148 ──> RP2040-Zero 5V pin
                        └── SS8550 (PNP) ──> TDA2822M supply (+ 10 µF and about 200 µF)
GND everywhere is common.
```

- **Amp switch**: an SS8550 PNP (1.5 A) on the battery side of the amp, switched by a 2N3904 (or
  BC547) NPN from GP15. GPIO high turns the amp on. All from the transistor kit. Base resistors are
  sized at milestone 6, once the amp's peak current is measured.
- The amp is off while paused, as well as when headphones are in. That saves battery, since it
  draws current when idle.
- **Diodes**: two 1N4148 in series drop the fresh 6.4 V to about 5 V for the Zero's 5V pin. As the
  cells run down, the voltage after the diodes falls too, and the Zero's 3.3 V regulator needs a
  little headroom. Measure at what battery voltage the board starts to misbehave: the box may stop
  working before the cells are fully used. If that's too early, revisit (for example one diode,
  or a different regulator), after checking the regulator's maximum input.
- The 1N4148 is a small diode (about 200 mA). Measure board + SD + OLED current, including SD
  read peaks, at milestone 7.
- Don't connect USB and batteries at the same time until backfeed through the Zero's 5V pin has
  been checked.
- Alkaline AAs only. No lithium cells in this build.

## 6. SD card layout

FAT32, everything in the root, matched by base name, played in filename order and looping:

```
01_wheels.wav
01_wheels.pic
02_duck.wav
02_duck.pic
settings.txt     written by the device: last song, volume
```

- A missing or bad `.pic` shows a built-in music-note icon. A bad `.wav` is skipped. Errors show an
  icon, never text.
- Hidden files such as `._*` are ignored.

### `.pic` format

All values little-endian.

| Offset | Size | Field |
| --- | --- | --- |
| 0 | 4 | Magic `LMPB` |
| 4 | 1 | Version, 1 |
| 5 | 1 | Width in pixels, 128 |
| 6 | 1 | Height in pixels, 64 |
| 7 | 1 | Reserved, 0 |
| 8 | 2 | Frame count (1 for a still picture) |
| 10 | 2 | Reserved, 0 |
| 12 | 4 x count | Each frame's delay in ms |
| then | 1024 x count | Frames, in the SSD1306 page layout (8 pages of 128 bytes, LSB at the top) |

The page layout means a frame goes straight to the display with no conversion. At 1 KB per frame,
even a 200-frame animation is only 200 KB.

## 7. Firmware

- **Core 1: audio.** Reads the current WAV from the card in large blocks into a ring buffer and
  feeds the PWM DMA. Nothing else may block it.
- **Core 0: UI.** Buttons, headphone sense, amp enable, and the display. Reads `.pic` frames.
- **SD sharing.** One owner of the card at a time, as in sloppy-sampler: core 1 holds the card and
  core 0 asks it for picture data, so a picture read is just another request between audio reads.
  Audio reads always come first.
- **Power-on.** Read `settings.txt`, show that song's picture, don't play.
- **Last song.** Written to `settings.txt` on the SD card when the song or volume changes, after a
  few seconds without another press, and only while paused or between songs. No flash writes.
- **Reused from sloppy-sampler:** the SSD1315 driver setup, button handling, the fast SPI0 SD
  access, the embedded-sdmmc setup, and the settings file handling.

## 8. Converter

A browser app (Rust compiled to WebAssembly), modelled on sloppy-sampler's converter: works
offline, nothing uploaded.

1. Drop in songs (MP3 or anything the browser can decode) and pictures (GIF, PNG, BMP, JPEG).
2. Pair each song with a picture by name, and set the order.
3. Preview each picture as it will look in 1-bit at 128x64.
4. Download a zip, and unzip it onto the card.

- Audio: the browser decodes it. The converter mixes to mono, resamples to 22,050 Hz, evens out the
  loudness between songs, and writes WAV.
- Pictures: scale and crop to 128x64, then convert to 1-bit (a threshold or a dither setting), and
  keep a GIF's frames and delays.

## 9. Milestones

Each one is tested on real hardware before the next.

1. **Display and buttons.** Port sloppy-sampler's display and button code. Each press shows an
   icon.
2. **SD card.** List the songs in filename order. Show each song's first `.pic` frame with
   previous/next, and the music-note icon when one is missing. Needs a first converter (or a
   script) that makes still `.pic` files.
3. **Converter MVP.** Songs to WAV, pictures (still and animated) to `.pic`, zip download.
4. **Audio.** PWM + RC filter into earbuds first. Then the TDA2822M and speaker, and set the trim
   pot. Compare the two filters.
5. **Animations while playing.** Play GIF-derived frames while audio streams, and check for
   stutter with the longest songs and biggest animations.
6. **Headphones and amp switch.** Plan A sensing, the SS8550 amp switch, plug-in clicks. Fall back
   to Plan B if sensing isn't reliable.
7. **Battery power.** Measure current (idle, playing, SD peaks), battery life, and the voltage
   where it stops working. Check USB backfeed.
8. **Settings.** Last song and volume survive power-off.
9. **Enclosure.** 3D-printed, battery door and SD slot screwed shut, no exposed wires or small
   parts.

Then the stretch goals: MP3 in Rust, and USB drive mode.

## 10. Open questions

- Perfboard layout: see [docs/hardware/perfboard.md](docs/hardware/perfboard.md). Pending: and the transistor pinouts on the real parts.
- Speaker: not found yet. Plan for a small 8 Ω, and check its power rating against the TDA2822M at
  6 V bridged.
- Trimmer values on hand, to size the 47 kΩ divider resistor.
- Battery voltage at which the Zero stops working with two diodes (milestone 7).
- Whether the Zero's 5V pin backfeeds USB (milestone 7).
