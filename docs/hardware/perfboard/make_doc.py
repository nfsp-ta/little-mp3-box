#!/usr/bin/env python3
"""Writes ../perfboard.md and the drawings from design.py. Run from this folder: python3 make_doc.py"""
import design, collections
b = design.b
errs, warns = b.check()
assert not errs, errs
open("top.svg", "w").write(b.svg(False)); open("back.svg", "w").write(b.svg(True))

def h(x): return f"{chr(64 + x[1])}{x[0]:02d}"

order = ["U1", "D1", "D2", "Rs", "Chp", "Rhp", "R1", "R2", "Ca", "Cb", "Cc", "Rin", "RV", "U2", "Cg", "Cf", "Rz1", "Cz1", "Rz2", "Cz2",
         "Q1", "Q2", "Rpu", "Rb1", "Rb2", "Cs1", "Cs2", "Cs3", "SD"]
notes = {
 "D1": "Stripe (cathode K) toward the Zero", "D2": "Stripe (cathode K) toward the Zero",
 "Cf": "Electrolytic, + at N08 (toward pin 8's side)", "Cs1": "Electrolytic, + at the row U side", "Cs2": "Electrolytic, + at the row U side",
 "Cs3": "Electrolytic, + at the row U side", "Cc": "Ceramic 10 uF from the kit is fine (about 1.6 V DC)", "Chp": "Ceramic 10 uF from the kit is fine",
 "U2": "Pin 1 (notch end) at the bottom right: S09. Notch faces the bottom edge", "Q1": "Flat face toward the bottom edge: E, B, C left to right",
 "Q2": "Flat face toward the bottom edge: E, B, C left to right", "RV": "3296-style multi-turn, 3 pins in a row, middle pin = wiper. Pin 1 unused",
 "Rin": "220k for Ash's 10k trimmer (top of the trimmer gives about 1/23)", "SD": "Module's own 6-pin header; slot points off the right edge. Module's own order is 3V3, CS, MOSI, SCK, MISO, GND; header fitted so it reads GND, MISO, SCK, MOSI, CS, 3V3 top to bottom",
 "U1": "Soldered on its header pins, USB-C at the top. Do not solder pins GP1 and GP5 (B17 and F17)",
 "Rz1": "Zobel resistor", "Rz2": "Zobel resistor", "Rs": "Headphone sense resistor", "Rhp": "Headphone level resistor (stands upright, leads in adjacent holes)",
 "Rpu": "Stands upright, leads in adjacent holes", "Rb1": "Base resistor for the PNP", "Rb2": "Base resistor for the NPN (from the amp-enable pin)",
 "Chp": "DC block in the headphone branch, see PLAN section 4",
}
L = []
w = L.append
w("""# Perfboard layout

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
| --- | --- | --- | --- |""")
for n in order:
    p = b.parts[n]
    if n == "U1":
        holes = "left pins in column 11, rows A to I. Right pins in column 17, rows A to I"
    else:
        holes = ", ".join(f"{k}: {h(v)}" for k, v in p["leads"].items())
    w(f"| {n} | {p['value']} | {holes} | {notes.get(n, '')} |")
w("""
Wire pads (a wire from off the board soldered in a hole, with the hole bridged to the neighbouring part or pin):

| Pad | Hole | Goes to |
| --- | --- | --- |""")
padgoes = {"W_VB1": "power switch output (battery +) for the Zero", "W_VB2": "same switch output, second wire, for the amp switch",
           "W_GND0": "GND tie jumper end (see jumpers)", "W_OLED_VCC": "OLED VCC", "W_SD_VCC": "SD VCC jumper end", "W_K4": "OLED K4",
           "W_TIP": "headphone jack tip and ring, wired together at the jack", "W_SCL": "OLED SCL", "W_SDA": "OLED SDA",
           "W_AMPEN": "amp enable jumper end", "W_SPKm": "speaker -", "W_SPKp": "speaker +", "W_K1": "OLED K1", "W_K2": "OLED K2", "W_K3": "OLED K3",
           "W_SLEEVE": "headphone jack sleeve", "W_OLED_GND": "OLED GND", "W_BATM": "battery - (and the other side of the power switch is not here: the switch is only in the + line)"}
for n, p in b.parts.items():
    if p["kind"] == "pad":
        w(f"| {p['value']} | {h(p['leads']['w'])} | {padgoes.get(n, '')} |")

w("""
## Back-side connections

### Solder bridges (holes that touch)
""")
for Lk in b.links:
    if Lk["kind"] == "bridge":
        w(f"- {' - '.join(h(x) for x in Lk['holes'])}: {Lk['why']}")
w("""
### Bare wire runs (tinned wire, straight, soldered at the listed holes only)
""")
for Lk in b.links:
    if Lk["kind"] == "bare":
        w(f"- {' - '.join(h(x) for x in Lk['holes'])}: {Lk['why']}")
w("""
### Insulated jumpers
""")
for Lk in b.links:
    if Lk["kind"] == "jumper":
        w(f"- {h(Lk['holes'][0])} to {h(Lk['holes'][1])}: {Lk['why']}")
w("""
## Nets

| Net | Joins |
| --- | --- |""")
for n, pins in b.nets.items():
    w(f"| {n} | {', '.join(pins)} |")
w("""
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
""")
open("../perfboard.md", "w").write("\n".join(L) + "\n")
print("ok", len(warns), "adjacency warnings")
