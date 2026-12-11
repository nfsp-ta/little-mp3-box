# Kid's MP3 Player

A very simple MP3 player for a 3-year-old to play favorite songs. One-off build, not a product. Favor simple, robust and repairable over clever or feature-rich.

## User experience

- No text in normal use. Each song is shown as a full-screen picture or animation.
- 4 buttons (proposed, confirm before building): previous, play/pause, next, volume (cycles through a few capped levels).
- Press a button, something happens right away. No menus, long-presses or button combos.
- Power on: show the last selected picture, don't auto-play.
- Songs loop through the list in filename order.
- A missing or bad picture shows a generic music-note icon. A bad MP3 is skipped. Errors show an icon, not text.

## Hardware

| Part | Notes |
|---|---|
| RP2040 board | TBD: Pico or RP2040-Zero |
| OLED with 4 onboard buttons | Already owned. TBD: controller (SSD1306 / SH1106?), resolution, bus, pinout |
| microSD module | Already owned. TBD: onboard regulator and level shifter? |
| TDA2822 amp | TBD: TDA2822M (8-pin) or TDA2822 (16-pin), pinouts differ |
| Small speaker | TBD: impedance and wattage. Plan for 8 ohm, bridged (BTL) |
| 4x AA | Alkaline, about 6.4 V fresh |

Do not assume any TBD item. Ask, or read the markings, before writing pin definitions or wiring. See `docs/hardware.md` for the parts ID checklist and draft pin map.

## Power

- Battery + to a physical power switch, then:
  - two 1N4148 in series (stripe toward the board) to VSYS (Pico) or 5V (Zero)
  - TDA2822 directly (not through the diodes)
- Common ground everywhere.
- Prefer powering the SD module from 3V3. If it has an AMS1117-type regulator, it needs about 5 V in, which the diode drop will not hold for long.
- Measure board + SD + OLED current. The 1N4148 is a small diode (about 200 mA continuous), and its drop rises with current. If peaks are high or the rail sags, revisit the power design.
- Don't connect USB and batteries at once until backfeed has been checked for the chosen board.
- The amp draws current when idle, so the switch must cut battery power.

## Audio

- RP2040 PWM out, through an RC low-pass filter, a DC-blocking cap and a level divider/trim pot, into the amp.
- Cap maximum loudness in hardware (divider/trim pot), not only in software. Check it at a child's listening distance.
- Decoupling cap (220 uF or more) at the amp supply. Include the output Zobel network from the datasheet.

## Software

- Proposed: C++ with the Arduino-Pico core (earlephilhower), built with arduino-cli or PlatformIO on Linux Mint.
- Candidate libraries (verify current versions and APIs): BackgroundAudio for MP3 over PWM, AnimatedGIF for GIFs, SdFat for the card, U8g2 or Adafruit driver for the OLED.
- Audio must never stutter because of drawing or SD reads. Consider audio on one core and UI on the other, with SD access safely shared.
- Remember the last song, and avoid writing flash on every button press.

## SD card layout

FAT32, files in the root, matched by base name:

```
01_wheels.mp3
01_wheels.gif   (monochrome, may be animated)
02_duck.mp3
02_duck.bmp     (1-bit)
```

- If both a .gif and a .bmp exist, use the .gif.
- Images are made at the OLED's native resolution. No scaling on the device.
- MP3s: mono, 44.1 kHz, 96-128 kbps is plenty.
- Ignore hidden files such as `._*`.

## Child safety

- Enclosure is 3D printed, sturdy, with no small parts that can come off.
- Battery door and SD slot are screwed shut.
- No exposed wires, sharp edges or speaker magnet access.
- Alkaline AAs only. No lithium cells in this build.

## Build order

1. Identify the TBD parts and set pin assignments.
2. OLED and buttons.
3. SD card: list songs and show BMPs.
4. MP3 playback over PWM, then the amp.
5. Animated GIFs while audio plays.
6. Battery power and current measurement.
7. Enclosure.

Test each step on real hardware before moving on.
