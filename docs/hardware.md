# Hardware: parts ID and pin plan

Build order step 1. Nothing here is final until every part in the
"Identify" section is filled in. The pin map below is a draft that works
on either board choice, so it should survive most answers.

## 1. Identify the parts

Fill in the "Found" column. Photos of both sides of each board are the
fastest way to answer most of these.

### RP2040 board

| Question | How to tell | Found |
|---|---|---|
| Pico or RP2040-Zero? | Pico: long green board, 40 pins, micro-USB. Zero: about 23 x 18 mm, USB-C, 23 pins. | |
| Pico variant | Pico W / Pico 2 have different chips. Read the silkscreen. | |

Decision hint: the Pico has a VSYS input with a diode from USB already
on board, which makes the battery plan simpler. The Zero is smaller, but its
5V pin may connect straight to USB 5V. Check its schematic before
running USB and batteries together.

### OLED module with 4 buttons

| Question | How to tell | Found |
|---|---|---|
| Controller | Seller listing, or the label on the flex cable: SSD1306, SH1106, SSD1309, SSD1315... | |
| Resolution | 128x64 or 128x32 are most common. Count pixels in a seller photo, or listing. | |
| Colour | White, blue, or yellow/blue split (top rows yellow). | |
| Bus | Header pin names. I2C: VCC GND SCL SDA. SPI: VCC GND D0/SCK D1/MOSI RES DC CS. | |
| I2C address | Solder jumper on the back, usually 0x3C or 0x3D. Confirm with an I2C scan. | |
| Supply voltage | Is there a small regulator (3-pin, often "662K") on the back? Does it say 3.3-5 V? | |
| Buttons: pins | Which header pins go to the buttons (K1-K4 or similar)? | |
| Buttons: active level | With a multimeter: does a pressed button connect its pin to GND or to VCC? Are there pull-up resistors on the board? | |

### microSD module

| Question | How to tell | Found |
|---|---|---|
| Regulator | 3-pin or SOT-223 part marked AMS1117-3.3 (or similar) near the VCC pin. | |
| Level shifter | A 14-pin chip such as 74LVC125 / 74HC125, or none. | |
| Pin names | Usually GND VCC MISO MOSI SCK CS. | |

If it has an AMS1117 regulator, it wants about 5 V in, which the diode
drop from 4xAA won't hold. Options: feed 3.3 V to the regulator output
side, or use a plain module without a regulator. Decide before wiring.

### TDA2822 amp

| Question | How to tell | Found |
|---|---|---|
| Package | Count the pins: 8 = TDA2822M (DIP-8), 16 = TDA2822 (DIP-16). | |
| Full marking | Copy every line printed on the chip. | |
| Bare chip or module? | A small board with pots and terminals is a module. Note its inputs and outputs. | |

### Speaker

| Question | How to tell | Found |
|---|---|---|
| Impedance | Printed on the magnet or back, e.g. "8Ω". Or measure DC resistance (an 8 Ω speaker reads about 6-7 Ω). | |
| Power | Printed, e.g. "0.5W" or "1W". | |
| Size | Diameter in mm, for the enclosure. | |

## 2. Draft pin map

Chosen so every pin is on the long edges of the RP2040-Zero and also
exists on the Pico. GP numbers are the same on both boards.

| Function | GPIO | Notes |
|---|---|---|
| SD SCK | GP2 | SPI0 |
| SD MOSI | GP3 | SPI0 |
| SD MISO | GP4 | SPI0 |
| SD CS | GP5 | |
| OLED (if I2C) SDA | GP6 | I2C1 |
| OLED (if I2C) SCL | GP7 | I2C1 |
| OLED (if SPI) SCK | GP14 | SPI1, own bus so the SD card and display don't share |
| OLED (if SPI) MOSI | GP15 | SPI1 |
| OLED (if SPI) CS | GP8 | |
| OLED (if SPI) DC | GP7 | |
| OLED (if SPI) RST | GP6 | |
| Button: previous | GP0 | |
| Button: play/pause | GP1 | |
| Button: next | GP26 | |
| Button: volume | GP27 | |
| Audio PWM out | GP28 | To RC filter, then amp. PWM slice 6 channel A |
| Spare | GP29 (Zero only) | On the Pico, GP29 is used to measure VSYS (battery) |

Pins to avoid:

- RP2040-Zero: GP16 drives the onboard RGB LED. GP9-GP13 are on the short
  bottom edge and awkward to reach.
- Pico: GP23, GP24, GP25 and GP29 are used on the board itself.

Buttons are planned as pressed = connected to GND, using the RP2040's
internal pull-ups. If the OLED module's buttons pull to VCC instead, this
changes, so check that first.

The SD card and OLED are on separate buses so the audio core's SD reads
never wait on the display, and vice versa. The audio PWM pin is kept away
from the SPI pins to keep digital noise out of the audio. Keep the
audio wire short in the build too.

## 3. Open questions

- Which board: Pico or RP2040-Zero?
- OLED: controller, resolution, bus, and which way the buttons switch.
- SD module: regulator and level shifter, yes or no.
- TDA2822 package, and whether it's a bare chip or a module.
- Speaker impedance and power rating.

Once these are answered, update the Hardware table in `CLAUDE.md` and turn
this pin map into a `pins.h`.
