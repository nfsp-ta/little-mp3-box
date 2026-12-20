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
- **Hole names match the numbers printed on Ash's board:** a letter for the row (A to X, 24 rows) and a two-digit
  number for the column (01 to 18). `E10` is row E, column 10. Hold the board with the 18-hole side across the top,
  A at the top, 01 at the left, and the Zero's USB-C port at the top. If your printed letters or numbers run the
  other way round, rotate or flip the board until A is at the top and 01 at the left before you start, and tell me
  if that needs a mirror, since the back view is a mirror image. The back view is the same grid flipped left to
  right, as you see it when you turn the board over to solder.
- **Parts on top, soldered on the back.** Three kinds of back-side connection:
  - **Bridge:** a blob of solder across holes that touch (rows or columns, never diagonal).
  - **Bare wire:** tinned 22 AWG laid straight along a row or column, soldered only at the listed holes.
  - **Jumper:** insulated wire between two holes. There are 8.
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
| GP0 | SD MISO (SPI0 RX) | Reaches the header by one short jumper |
| GP1 | unused | Leave this pin unsoldered, it sits next to the MISO jumper |
| GP2 | SD SCK (SPI0) | |
| GP3 | SD MOSI (SPI0 TX) | |
| GP4 | SD CS | CS can be any pin |
| GP5 | unused | Leave this pin unsoldered, it sits next to the SD 3V3 pin |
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
| U1 | RP2040-Zero | left pins in column 11, rows A to I. Right pins in column 17, rows A to I | Soldered on its header pins, USB-C at the top. Do not solder pins GP1 and GP5 (B17 and F17) |
| D1 | 1N4148 | A: A03, K: A06 | Stripe (cathode K) toward the Zero |
| D2 | 1N4148 | A: A07, K: A10 | Stripe (cathode K) toward the Zero |
| Rs | 10k | a: E10, b: E06 | Headphone sense resistor |
| Chp | 10uF | a: E05, b: E03 | DC block in the headphone branch, see PLAN section 4 |
| Rhp | 220 | a: F03, b: F02 | Headphone level resistor (stands upright, leads in adjacent holes) |
| R1 | 470 | a: I10, b: I07 |  |
| R2 | 1k | a: J06, b: J03 |  |
| Ca | 47nF | a: K07, b: M07 |  |
| Cb | 22nF | a: K03, b: M03 |  |
| Cc | 10uF | a: J02, b: H02 | Ceramic 10 uF from the kit is fine (about 1.6 V DC) |
| Rin | 220k | a: R02, b: R05 | 220k for Ash's 10k trimmer (top of the trimmer gives about 1/23) |
| RV | trimmer | 1: T03, W: T04, 3: T05 | 3296-style multi-turn, 3 pins in a row, middle pin = wiper. Pin 1 unused |
| U2 | TDA2822M | 5: P06, 6: Q06, 7: R06, 8: S06, 4: P09, 3: Q09, 2: R09, 1: S09 | Pin 1 (notch end) at the bottom right: S09. Notch faces the bottom edge |
| Cg | 10nF | a: O06, b: M06 |  |
| Cf | 10uF | -: O08, +: N08 | Electrolytic, + at N08 (toward pin 8's side) |
| Rz1 | 4.7 | a: S11, b: S14 | Zobel resistor |
| Cz1 | 100nF | a: S15, b: S17 |  |
| Rz2 | 4.7 | a: Q11, b: Q14 | Zobel resistor |
| Cz2 | 100nF | a: Q15, b: Q17 |  |
| Q1 | SS8550 PNP | E: L11, B: L12, C: L13 | Flat face toward the bottom edge: E, B, C left to right |
| Q2 | 2N3904 NPN | E: L15, B: L16, C: L17 | Flat face toward the bottom edge: E, B, C left to right |
| Rpu | 10k | a: K11, b: K12 | Stands upright, leads in adjacent holes |
| Rb1 | 1k | a: J12, b: J17 | Base resistor for the PNP |
| Rb2 | 4.7k | a: K13, b: K16 | Base resistor for the NPN (from the amp-enable pin) |
| Cs1 | 10uF | +: U11, -: V11 | Electrolytic, + at the row U side |
| Cs2 | 100uF | +: U08, -: V08 | Electrolytic, + at the row U side |
| Cs3 | 100uF | +: U14, -: V14 | Electrolytic, + at the row U side |
| SD | microSD module header (flipped) | GND: A18, MISO: B18, SCK: C18, MOSI: D18, CS: E18, VCC: F18 | Module's own 6-pin header; slot points off the right edge. Module's own order is 3V3, CS, MOSI, SCK, MISO, GND; header fitted so it reads GND, MISO, SCK, MOSI, CS, 3V3 top to bottom |

Wire pads (a wire from off the board soldered in a hole, with the hole bridged to the neighbouring part or pin):

| Pad | Hole | Goes to |
| --- | --- | --- |
| VB+ wire 1 | A02 | power switch output (battery +) for the Zero |
| GND tie | B10 | GND tie jumper end (see jumpers) |
| OLED 3V3 wire | C10 | OLED VCC |
| jumper to SD VCC | C09 | SD VCC jumper end |
| OLED K4 (volume) | D10 | OLED K4 |
| jack tip+ring | D06 | headphone jack tip and ring, wired together at the jack |
| OLED SCL | F10 | OLED SCL |
| OLED SDA | G10 | OLED SDA |
| amp enable jumper | H10 | amp enable jumper end |
| speaker - | Q10 | speaker - |
| speaker + | S10 | speaker + |
| VB+ wire 2 | K10 | same switch output, second wire, for the amp switch |
| OLED K1 (previous) | G18 | OLED K1 |
| OLED K2 (play/pause) | H18 | OLED K2 |
| OLED K3 (next) | I18 | OLED K3 |
| jack sleeve | M02 | headphone jack sleeve |
| OLED GND | M05 | OLED GND |
| battery - | W06 | battery - (and the other side of the power switch is not here: the switch is only in the + line) |

## Back-side connections

### Solder bridges (holes that touch)

- A02 - A03: VB pad
- A06 - A07: D1 to D2
- A10 - A11: D2 to 5V
- B10 - B11: GND pad
- C10 - C11: 3V3 pad
- C09 - C10: 3V3 pad 2
- D10 - D11: K4
- E10 - E11: HPS
- D06 - E06: tip pad
- E05 - E06: tip to Chp
- E03 - F03: Chp to Rhp
- F10 - F11: SCL
- G10 - G11: SDA
- H10 - H11: AMPEN pad
- I10 - I11: PWM
- I07 - J07 - K07: A node
- J07 - J06: A to R2
- J03 - K03: B node
- J03 - J02: B to Cc
- H02 - H01: AUD
- R01 - R02: AUD to Rin
- O06 - P06: N5
- O06 - O07 - O08: N5 to Cf
- S06 - T06: N8
- Q06 - Q05 - Q04: pin6 GND
- R06 - R05: P7
- R05 - S05 - T05: P7 to trimmer
- Q09 - Q10 - Q11: OUT2
- Q14 - Q15: Z2
- S09 - S10 - S11: OUT1
- S14 - S15: Z1
- K10 - K11 - L11: VB at Q1
- K12 - L12: QB
- J12 - K12: Rb1 to QB
- J17 - K17 - L17: QC
- K16 - L16: QBB
- L13 - M13: AMPV at Q1
- R09 - R10 - R11: VS
- V08 - W08: cap - to spine
- V11 - W11: cap - to spine
- V14 - W14: cap - to spine
- G17 - G18: K1
- C17 - C18: SD SCK
- D17 - D18: SD MOSI
- E17 - E18: SD CS
- H17 - H18: K2
- I17 - I18: K3
- L15 - M15 - N15: Q2 emitter
- N17 - N18: SD GND lands

### Bare wire runs (tinned wire, straight, soldered at the listed holes only)

- H02 - F02: AUD up col 2
- H01 - R01: AUD bus col 1
- U08 - U09 - U11 - U12 - U14: AMPV row U
- M02 - M03 - M04 - M05 - M06 - M07 - M09 - M10: GND spine row M
- M09 - P09: pin4 GND up
- M04 - Q04 - T04 - W04: GND col 4
- W04 - W06 - W08 - W11 - W14 - W17: GND bottom spine
- N15 - N16 - N17: GND row N right
- N17 - Q17 - S17 - W17: GND col 17

### Insulated jumpers

- B10 to M10: GND tie
- T06 to N08: N8 to Cf+
- H10 to K13: AMP_EN
- R11 to U09: VS to row U
- M13 to U12: Q1 collector to row U
- A17 to B18: MISO jumper
- C09 to F18: 3V3 to SD VCC
- A18 to N18: SD GND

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
| SD_CS | U1.GP4, SD.CS |
| SD_SCK | U1.GP2, SD.SCK |
| SD_MOSI | U1.GP3, SD.MOSI |
| SD_MISO | U1.GP0, SD.MISO |
| K2 | U1.GP7, W_K2.w |
| K3 | U1.GP8, W_K3.w |
| GND | U1.GND, W_GND0.w, Ca.b, Cb.b, Cg.b, U2.6, U2.4, Cz2.b, Cz1.b, RV.W, Q2.E, SD.GND, Cs1.-, Cs2.-, Cs3.-, W_SLEEVE.w, W_OLED_GND.w, W_BATM.w |

`VB_top` and `VB_amp` are the same battery-positive point: run two wires from the power switch's output, one to each pad.

## Things to know before soldering

- **SD module header** (Ash, 2026-12-20): the module's pins read 3V3, CS, MOSI, SCK, MISO, GND. Fit the header on the module the other way round, so that with the slot pointing right the pins read top to bottom GND, MISO, SCK, MOSI, CS, 3V3. Pins down through the board, module lying above the right edge. SCK, MOSI and CS then bridge straight across to GP2, GP3 and GP4. Only MISO needs a short jumper, because the Zero's SPI0 receive pin is GP0 (or GP4), not GP1.
- **Headphone sense needs the 10 uF at Chp (E05 to E03).** PLAN.MD's circuit has a DC path from the tip through the
  amp's input divider to ground, which would hold the tip near 1.5 V with no plug in. The series cap removes that, so the tip
  floats to 3.3 V with no plug and drops near 0 V with earbuds in. It costs nothing at 63 Hz with the 220 ohm.
- **Transistor pinouts vary between makers.** Layout assumes E, B, C left to right with the flat face toward the bottom
  edge for both the SS8550 and the 2N3904. Check the markings on your parts (a BC547 is the other way round).
- **TDA2822M pin 6 (IN2+) goes to ground** and pin 4 to ground. Pin 2 (VS) is the middle pin on the right, enclosed by the
  speaker pads, so its supply leaves by a jumper.
- **Supply decoupling:** the inventory has no 220 uF, so the amp supply uses 10 uF plus two 100 uF in parallel (210 uF). If a 220 uF turns up, use it in place of Cs2 and Cs3 (one part in column 08 or 14, rows U and V, + on row U).
- **Trimmer:** Ash's is 10k, so Rin is 220k (on hand) instead of PLAN.MD's 47k, which was sized for a 2k trimmer. With the trimmer at its top the divider is about 1/23 against the 1/25 target. For another trimmer value T, use Rin of about 24 x T.
- **Power switch and 4 x AA holder:** Ash has both (just not listed in the inventory). The switch must break battery + only.
- **Rb1 sits just under the Zero's lower edge** (row J). Mount it flat against the board.
- **Adjacent holes on different nets:** the pin and pad rows next to the Zero (columns 10, 11, 17 and 18) and around the amp
  are the usual place for solder bridging by accident. The checker lists 49 such pairs, most of them unavoidable on a 2.54 mm grid. Keep
  those joints small and look for strays with a magnifier before powering up.
- **USB and battery:** D1 and D2 stop USB 5V from pushing current back into the battery wiring, but the battery does drive the
Zero's 5V pin, which is the USB VBUS line. Do not connect both at once until milestone 7 has checked it on the real board.

## Build order

1. Zero, D1, D2 and their bridges. Check 5V at the Zero's 5V pin from a bench supply through the diodes.
2. Left side: the filter and the headphone parts. Check the PWM filter with a test tone into earbuds.
3. Amp, Zobel networks, supply caps and the SS8550/2N3904 switch. Bring up with a current-limited supply.
4. SD header and OLED wires.

