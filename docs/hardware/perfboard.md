# Perfboard layout

Hand-wired layout for the music box's main board, drawn and checked by the scripts in
[`perfboard/`](perfboard/). The design follows [`PLAN.MD`](../../PLAN.MD), with the pin changes listed
below so every part sits next to its Zero pin and most connections are one solder bridge.

![Top view](perfboard/top.png)

![Back view (solder side, mirrored left to right)](perfboard/back.png)

Vector versions: [top.svg](perfboard/top.svg), [back.svg](perfboard/back.svg).

## Board and conventions

- **Board:** Chanzon 5 x 7 cm, pad-per-hole, plated through holes, 18 x 24 holes. (The 4 x 6 is too tight, the 7 x 9
  is bigger than the enclosure needs.)
- **Coordinates:** `col,row`. Columns 1 to 18 run left to right, rows 1 to 24 run top to bottom, as the board lies
  with the Zero's USB-C port at the top. The back view is the same grid mirrored left to right, as you see it
  when you flip the board over to solder.
- **Parts on top, soldered on the back.** Three kinds of back-side connection:
  - **Bridge:** a blob of solder across holes that touch (rows or columns, never diagonal).
  - **Bare wire:** tinned 22 AWG laid straight along a row or column, soldered only at the listed holes.
  - **Jumper:** insulated wire between two holes. There are 9.
- **Checked by script:** `python3 docs/hardware/perfboard/make_doc.py` rebuilds the drawings and this file. The check
  confirms every net in the table below is joined and no two nets touch, no bare wire passes over a lead,
  and no two part bodies overlap (using approximate footprints, so test-fit the big parts).

## Pin map (changed from PLAN.MD's first draft)

All pins are on the Zero's two long edges, so no bottom-edge pads are needed. With USB-C at the top, the left edge
reads 5V, GND, 3V3, GP29, GP28, GP27, GP26, GP15, GP14 and the right edge reads GP0 to GP8. **Check this against the
silkscreen on your board before soldering.** The left pins are at column 11, the right pins at column 17, 6 holes
apart. Measure your Zero against that spacing too.

| Pin | Use | Why it moved |
| --- | --- | --- |
| GP0 | unused | Leave this pin unsoldered, it sits next to the SD VCC pin |
| GP1 | SD CS | CS can be any pin |
| GP2 | SD SCK (SPI0) | |
| GP3 | SD MOSI (SPI0 TX) | |
| GP4 | SD MISO (SPI0 RX) | GP1 to GP4 line up with the module's header, with SCK and MOSI crossed by two short jumpers |
| GP5 | unused | Leave this pin unsoldered, it sits next to the SD GND pin |
| GP6 | OLED key K1: previous | |
| GP7 | OLED key K2: play/pause | |
| GP8 | OLED key K3: next | |
| GP14 | Audio PWM, slice 7 channel A | Next to the filter, DMA pacing becomes `PWM_WRAP7` |
| GP15 | Amp enable, high = on | Next to the transistor switch |
| GP26 | OLED SDA (I2C1) | I2C1 also allows GP26/GP27 |
| GP27 | OLED SCL (I2C1) | |
| GP28 | Headphone sense input | |
| GP29 | OLED key K4: volume | |
| GP16 | Onboard LED | unchanged |

The debug UART from PLAN.MD is gone, because every long-edge pin is now used. Log over USB instead.

**Firmware to change** (firmware PR #4 uses the old map): the button pins, the SD SPI pins and CS, the I2C1 pins,
the PWM pin and slice (GP14, slice 7) with its DMA request, the amp enable pin, and the headphone sense pin. The
OLED keys K1 to K4 are labelled on the module, assumed top to bottom as previous, play/pause, next, volume.

## Parts

| Ref | Part | Holes | Notes |
| --- | --- | --- | --- |
| U1 | RP2040-Zero | left pins at col 11, rows 1 to 9. Right pins at col 17, rows 1 to 9 | Soldered on its header pins, USB-C at the top. Do not solder pins GP0 and GP5 (17,1 and 17,6) |
| D1 | 1N4148 | A: 3,1, K: 6,1 | Stripe (cathode K) toward the Zero |
| D2 | 1N4148 | A: 7,1, K: 10,1 | Stripe (cathode K) toward the Zero |
| Rs | 10k | a: 10,5, b: 6,5 | Headphone sense resistor |
| Chp | 10uF | a: 5,5, b: 3,5 | DC block in the headphone branch, see PLAN section 4 |
| Rhp | 220 | a: 3,6, b: 2,6 | Headphone level resistor (stands upright, leads in adjacent holes) |
| R1 | 470 | a: 10,9, b: 7,9 |  |
| R2 | 1k | a: 6,10, b: 3,10 |  |
| Ca | 47nF | a: 7,11, b: 7,13 |  |
| Cb | 22nF | a: 3,11, b: 3,13 |  |
| Cc | 10uF | a: 2,10, b: 2,8 | Ceramic 10 uF from the kit is fine (about 1.6 V DC) |
| Rin | 220k | a: 2,18, b: 5,18 | 220k for Ash's 10k trimmer (top of the trimmer gives about 1/23) |
| RV | trimmer | 1: 3,20, W: 4,20, 3: 5,20 | 3296-style multi-turn, 3 pins in a row, middle pin = wiper. Pin 1 unused |
| U2 | TDA2822M | 5: 6,16, 6: 6,17, 7: 6,18, 8: 6,19, 4: 9,16, 3: 9,17, 2: 9,18, 1: 9,19 | Pin 1 (notch end) at the bottom right: 9,19. Notch faces the bottom edge |
| Cg | 10nF | a: 6,15, b: 6,13 |  |
| Cf | 10uF | -: 8,15, +: 8,14 | Electrolytic, + at 8,14 (toward pin 8's side) |
| Rz1 | 4.7 | a: 11,19, b: 14,19 | Zobel resistor |
| Cz1 | 100nF | a: 15,19, b: 17,19 |  |
| Rz2 | 4.7 | a: 11,17, b: 14,17 | Zobel resistor |
| Cz2 | 100nF | a: 15,17, b: 17,17 |  |
| Q1 | SS8550 PNP | E: 11,12, B: 12,12, C: 13,12 | Flat face toward the bottom edge: E, B, C left to right |
| Q2 | 2N3904 NPN | E: 15,12, B: 16,12, C: 17,12 | Flat face toward the bottom edge: E, B, C left to right |
| Rpu | 10k | a: 11,11, b: 12,11 | Stands upright, leads in adjacent holes |
| Rb1 | 1k | a: 12,10, b: 17,10 | Base resistor for the PNP |
| Rb2 | 4.7k | a: 13,11, b: 16,11 | Base resistor for the NPN (from the amp-enable pin) |
| Cs1 | 10uF | +: 11,21, -: 11,22 | Electrolytic, + at the row 21 side |
| Cs2 | 100uF | +: 8,21, -: 8,22 | Electrolytic, + at the row 21 side |
| Cs3 | 100uF | +: 14,21, -: 14,22 | Electrolytic, + at the row 21 side |
| SD | microSD module header | VCC: 18,1, CS: 18,2, MOSI: 18,3, SCK: 18,4, MISO: 18,5, GND: 18,6 | Module's own 6-pin header; slot points off the right edge. Order confirmed by Ash: 3V3, CS, MOSI, SCK, MISO, GND top to bottom |

Wire pads (a wire from off the board soldered in a hole, with the hole bridged to the neighbouring part or pin):

| Pad | Hole | Goes to |
| --- | --- | --- |
| VB+ wire 1 | 2,1 | power switch output (battery +) for the Zero |
| GND tie | 10,2 | GND tie jumper end (see jumpers) |
| OLED 3V3 wire | 10,3 | OLED VCC |
| jumper to SD VCC | 9,3 | SD VCC jumper end |
| OLED K4 (volume) | 10,4 | OLED K4 |
| jack tip+ring | 6,4 | headphone jack tip and ring, wired together at the jack |
| OLED SCL | 10,6 | OLED SCL |
| OLED SDA | 10,7 | OLED SDA |
| amp enable jumper | 10,8 | amp enable jumper end |
| speaker - | 10,17 | speaker - |
| speaker + | 10,19 | speaker + |
| VB+ wire 2 | 10,11 | same switch output, second wire, for the amp switch |
| OLED K1 (previous) | 18,7 | OLED K1 |
| OLED K2 (play/pause) | 18,8 | OLED K2 |
| OLED K3 (next) | 18,9 | OLED K3 |
| jack sleeve | 2,13 | headphone jack sleeve |
| OLED GND | 5,13 | OLED GND |
| battery - | 6,23 | battery - (and the other side of the power switch is not here: the switch is only in the + line) |

## Back-side connections

### Solder bridges (holes that touch)

- 2,1 - 3,1: VB pad
- 6,1 - 7,1: D1 to D2
- 10,1 - 11,1: D2 to 5V
- 10,2 - 11,2: GND pad
- 10,3 - 11,3: 3V3 pad
- 9,3 - 10,3: 3V3 pad 2
- 10,4 - 11,4: K4
- 10,5 - 11,5: HPS
- 6,4 - 6,5: tip pad
- 5,5 - 6,5: tip to Chp
- 3,5 - 3,6: Chp to Rhp
- 10,6 - 11,6: SCL
- 10,7 - 11,7: SDA
- 10,8 - 11,8: AMPEN pad
- 10,9 - 11,9: PWM
- 7,9 - 7,10 - 7,11: A node
- 7,10 - 6,10: A to R2
- 3,10 - 3,11: B node
- 3,10 - 2,10: B to Cc
- 2,8 - 1,8: AUD
- 1,18 - 2,18: AUD to Rin
- 6,15 - 6,16: N5
- 6,15 - 7,15 - 8,15: N5 to Cf
- 6,19 - 6,20: N8
- 6,17 - 5,17 - 4,17: pin6 GND
- 6,18 - 5,18: P7
- 5,18 - 5,19 - 5,20: P7 to trimmer
- 9,17 - 10,17 - 11,17: OUT2
- 14,17 - 15,17: Z2
- 9,19 - 10,19 - 11,19: OUT1
- 14,19 - 15,19: Z1
- 10,11 - 11,11 - 11,12: VB at Q1
- 12,11 - 12,12: QB
- 12,10 - 12,11: Rb1 to QB
- 17,10 - 17,11 - 17,12: QC
- 16,11 - 16,12: QBB
- 13,12 - 13,13: AMPV at Q1
- 9,18 - 10,18 - 11,18: VS
- 8,22 - 8,23: cap - to spine
- 11,22 - 11,23: cap - to spine
- 14,22 - 14,23: cap - to spine
- 17,7 - 18,7: K1
- 17,2 - 18,2: SD CS
- 17,5 - 18,5: SD MISO
- 17,8 - 18,8: K2
- 17,9 - 18,9: K3
- 15,12 - 15,13 - 15,14: Q2 emitter
- 17,14 - 18,14: SD GND lands

### Bare wire runs (tinned wire, straight, soldered at the listed holes only)

- 2,8 - 2,6: AUD up col 2
- 1,8 - 1,18: AUD bus col 1
- 8,21 - 9,21 - 11,21 - 12,21 - 14,21: AMPV row 21
- 2,13 - 3,13 - 4,13 - 5,13 - 6,13 - 7,13 - 9,13 - 10,13: GND spine row 13
- 9,13 - 9,16: pin4 GND up
- 4,13 - 4,17 - 4,20 - 4,23: GND col 4
- 4,23 - 6,23 - 8,23 - 11,23 - 14,23 - 17,23: GND bottom spine
- 15,14 - 16,14 - 17,14: GND row 14 right
- 17,14 - 17,17 - 17,19 - 17,23: GND col 17

### Insulated jumpers

- 10,2 to 10,13: GND tie
- 6,20 to 8,14: N8 to Cf+
- 10,8 to 13,11: AMP_EN
- 11,18 to 9,21: VS to AMPV row
- 13,13 to 12,21: Q1 collector to AMPV row
- 17,4 to 18,3: MOSI crossover
- 17,3 to 18,4: SCK crossover
- 9,3 to 18,1: 3V3 to SD VCC
- 18,6 to 18,14: SD GND

## Nets

| Net | Joins |
| --- | --- |
| MID | D1.K, D2.A |
| V5 | D2.K, U1.5V |
| 3V3 | U1.3V3, W_OLED_VCC.w, W_SD_VCC.w, SD.VCC |
| K4 | U1.GP29, W_K4.w |
| HPS | U1.GP28, Rs.a |
| TIP | Rs.b, W_TIP.w, Chp.a |
| HPC | Chp.b, Rhp.a |
| SCL | U1.GP27, W_SCL.w |
| SDA | U1.GP26, W_SDA.w |
| PWM | U1.GP14, R1.a |
| A | R1.b, R2.a, Ca.a |
| B | R2.b, Cb.a, Cc.a |
| AUD | Cc.b, Rhp.b, Rin.a |
| N5 | U2.5, Cg.a, Cf.- |
| N8 | U2.8, Cf.+ |
| P7 | U2.7, Rin.b, RV.3 |
| OUT2 | U2.3, W_SPKm.w, Rz2.a |
| Z2 | Rz2.b, Cz2.a |
| OUT1 | U2.1, W_SPKp.w, Rz1.a |
| Z1 | Rz1.b, Cz1.a |
| QB | Q1.B, Rpu.b, Rb1.a |
| QC | Q2.C, Rb1.b |
| QBB | Q2.B, Rb2.b |
| AMPEN | U1.GP15, W_AMPEN.w, Rb2.a |
| AMPV | Q1.C, U2.2, Cs1.+, Cs2.+, Cs3.+ |
| VB_top | D1.A, W_VB1.w |
| VB_amp | W_VB2.w, Q1.E, Rpu.a |
| K1 | U1.GP6, W_K1.w |
| SD_CS | U1.GP1, SD.CS |
| SD_SCK | U1.GP2, SD.SCK |
| SD_MOSI | U1.GP3, SD.MOSI |
| SD_MISO | U1.GP4, SD.MISO |
| K2 | U1.GP7, W_K2.w |
| K3 | U1.GP8, W_K3.w |
| GND | U1.GND, W_GND0.w, Ca.b, Cb.b, Cg.b, U2.6, U2.4, Cz2.b, Cz1.b, RV.W, Q2.E, SD.GND, Cs1.-, Cs2.-, Cs3.-, W_SLEEVE.w, W_OLED_GND.w, W_BATM.w |

`VB_top` and `VB_amp` are the same battery-positive point: run two wires from the power switch's output, one to each pad.

## Things to know before soldering

- **SD module header order** (Ash, 2026-12-20): 3V3, CS, MOSI, SCK, MISO, GND. Mounted with that order running top to bottom, slot pointing right, pins down through the board, module lying above the right edge. CS and MISO bridge straight across. The module has MOSI above SCK, but the Zero's SPI0 pins run SCK (GP2) then MOSI (GP3), so those two cross with short insulated jumpers soldered to the pin joints and the header pins. Mounting the module the other way round gives GND, MISO, SCK, MOSI, CS, 3V3, which does not line up better.
- **Headphone sense needs the 10 uF at Chp (5,5 to 3,5).** PLAN.MD's circuit has a DC path from the tip through the
  amp's input divider to ground, which would hold the tip near 1.5 V with no plug in. The series cap removes that, so the tip
  floats to 3.3 V with no plug and drops near 0 V with earbuds in. It costs nothing at 63 Hz with the 220 ohm.
- **Transistor pinouts vary between makers.** Layout assumes E, B, C left to right with the flat face toward the bottom
  edge for both the SS8550 and the 2N3904. Check the markings on your parts (a BC547 is the other way round).
- **TDA2822M pin 6 (IN2+) goes to ground** and pin 4 to ground. Pin 2 (VS) is the middle pin on the right, enclosed by the
  speaker pads, so its supply leaves by a jumper.
- **Supply decoupling:** the inventory has no 220 uF, so the amp supply uses 10 uF plus two 100 uF in parallel (210 uF). If a 220 uF turns up, use it in place of Cs2 and Cs3 (one part at col 8 or 14, rows 21 to 22, + on row 21).
- **Trimmer:** Ash's is 10k, so Rin is 220k (on hand) instead of PLAN.MD's 47k, which was sized for a 2k trimmer. With the trimmer at its top the divider is about 1/23 against the 1/25 target. For another trimmer value T, use Rin of about 24 x T.
- **Power switch and 4 x AA holder:** Ash has both (just not listed in the inventory). The switch must break battery + only.
- **Rb1 sits just under the Zero's lower edge** (row 10). Mount it flat against the board.
- **Adjacent holes on different nets:** the pin and pad rows next to the Zero (columns 10, 11, 17, 18) and around the amp
  are the usual place for solder bridging by accident. The checker lists 49 such pairs, most of them unavoidable on a 2.54 mm grid. Keep
  those joints small and look for strays with a magnifier before powering up.
- **USB and battery:** D1 and D2 stop USB 5V from pushing current back into the battery wiring, but the battery does drive the
Zero's 5V pin, which is the USB VBUS line. Do not connect both at once until milestone 7 has checked it on the real board.

## Build order

1. Zero, D1, D2 and their bridges. Check 5V at the Zero's 5V pin from a bench supply through the diodes.
2. Left side: the filter and the headphone parts. Check the PWM filter with a test tone into earbuds.
3. Amp, Zobel networks, supply caps and the SS8550/2N3904 switch. Bring up with a current-limited supply.
4. SD header and OLED wires.

