# Kid's MP3 Player

A very simple MP3 player for a 3-year-old to play favorite songs. One-off build, not a product. Favor simple, robust and repairable over clever or feature-rich.

## User experience

- No text in normal use. Each song is shown as a full-screen picture or animation.
- 4 buttons, top to bottom: previous, play/pause, next, volume (cycles through 3 capped levels).
- Press a button, something happens right away. No menus, long-presses or button combos.
- Power on: show the last selected picture, don't auto-play.
- Songs loop through the list in filename order.
- A missing or bad picture shows a generic music-note icon. A bad MP3 is skipped. Errors show an icon, not text.

## Hardware

| Part | Notes |
|---|---|
| RP2040 board | RP2040-Zero |
| OLED with 4 onboard buttons | Same module as sloppy-sampler: SSD1315, 128x64, white, I2C. Buttons connect to GND when pressed |
| microSD module | Same module as sloppy-sampler, powered from 3V3, SPI0 |
| TDA2822M amp | 8-pin DIP, bridged (BTL) |
| Small speaker | TBD: not found yet. Plan for a small 8 ohm |
| 3.5 mm headphone jack | 3 contacts, no switch |
| SS8550 + 2N3904 | Switch the amp's power from a GPIO |
| 4x AA | Alkaline, about 6.4 V fresh |

The pin map, circuits and milestones are in `PLAN.MD`. Do not assume any TBD item. Ask, or read the markings, before writing pin definitions or wiring.

## Power

- Battery + to a physical power switch, then:
  - two 1N4148 in series (stripe toward the board) to VSYS (Pico) or 5V (Zero)
  - TDA2822M through the SS8550 amp switch (not through the diodes)
- Common ground everywhere.
- Prefer powering the SD module from 3V3. If it has an AMS1117-type regulator, it needs about 5 V in, which the diode drop will not hold for long.
- Measure board + SD + OLED current. The 1N4148 is a small diode (about 200 mA continuous), and its drop rises with current. If peaks are high or the rail sags, revisit the power design.
- Don't connect USB and batteries at once until backfeed has been checked for the chosen board.
- The amp draws current when idle, so the switch must cut battery power. The firmware also turns the amp off while paused and while headphones are in.

## Audio

- RP2040 PWM out, through an RC low-pass filter, a DC-blocking cap and a level divider/trim pot, into the amp.
- Cap maximum loudness in hardware (divider/trim pot), not only in software. Check it at a child's listening distance.
- Decoupling cap (220 uF or more) at the amp supply. Include the output Zobel network from the datasheet.
- Headphones are fed from the RC filter, not the amp, through a series resistor that caps their level in hardware.

## Software

- Rust on embassy-rp, reusing sloppy-sampler's display, button, SD card and settings code where it fits.
- The device plays uncompressed WAV and shows raw 1-bit frames. A browser-based converter (Rust to WebAssembly) makes both, so there is no MP3 or GIF decoding on the device in the MVP. MP3 in Rust is a stretch goal.
- Audio must never stutter because of drawing or SD reads. Audio on core 1, UI on core 0, with SD access shared as in sloppy-sampler.
- Remember the last song in a settings file on the SD card, not in flash.

## SD card layout

FAT32, files in the root, matched by base name:

```
01_wheels.wav
01_wheels.pic   (1-bit frames, may be animated)
02_duck.wav
02_duck.pic
settings.txt    (written by the device)
```

- The converter makes both files. Formats are in `PLAN.MD`.
- Images are made at the OLED's native resolution. No scaling on the device.
- Songs: 16-bit mono WAV, 22,050 Hz by default.
- Ignore hidden files such as `._*`.

## Child safety

- Enclosure is 3D printed, sturdy, with no small parts that can come off.
- Battery door and SD slot are screwed shut.
- No exposed wires, sharp edges or speaker magnet access.
- Alkaline AAs only. No lithium cells in this build.

## Build order

The milestones are in `PLAN.MD`, section 9. Test each one on real hardware before moving on.
