#!/usr/bin/env python3
"""The little-mp3-box perfboard layout. Run: python3 design.py"""
import sys
from engine import Board

b = Board()
P, N = b.part, b.net

# ------------------------------------------------------------------ Zero
ZL = ["5V", "GND", "3V3", "GP29", "GP28", "GP27", "GP26", "GP15", "GP14"]
ZR = ["GP0", "GP1", "GP2", "GP3", "GP4", "GP5", "GP6", "GP7", "GP8"]
P("U1", "zero", "RP2040-Zero", {**{p: (11, i + 1) for i, p in enumerate(ZL)},
                                **{p: (17, i + 1) for i, p in enumerate(ZR)}})
def pad(name, hole, what, dy=0): P(name, "pad", what, {"w": hole}, dy=dy)

# ------------------------------------------------------------------ power in (top left)
P("D1", "diode", "1N4148", {"A": (3, 1), "K": (6, 1)})
P("D2", "diode", "1N4148", {"A": (7, 1), "K": (10, 1)})
pad("W_VB1", (2, 1), "VB+ wire 1")
b.bridge((2, 1), (3, 1), why="VB pad")
b.bridge((6, 1), (7, 1), why="D1 to D2")
b.bridge((10, 1), (11, 1), why="D2 to 5V")
N("MID", "D1.K", "D2.A")
N("V5", "D2.K", "U1.5V")

# GND pad next to the Zero's GND pin, tied to the GND spine by a jumper
pad("W_GND0", (10, 2), "GND tie")
b.bridge((10, 2), (11, 2), why="GND pad")
b.jumper((10, 2), (10, 13), why="GND tie")
# 3V3 pad: OLED VCC wire at (10,3), SD VCC jumper from (9,3)
pad("W_OLED_VCC", (10, 3), "OLED 3V3 wire")
pad("W_SD_VCC", (9, 3), "jumper to SD VCC", dy=-12)
b.bridge((10, 3), (11, 3), why="3V3 pad")
b.bridge((9, 3), (10, 3), why="3V3 pad 2")
N("3V3", "U1.3V3", "W_OLED_VCC.w", "W_SD_VCC.w", "SD.VCC")

# ------------------------------------------------------------------ left pins, rows 4..9
pad("W_K4", (10, 4), "OLED K4 (volume)");  b.bridge((10, 4), (11, 4), why="K4")
N("K4", "U1.GP29", "W_K4.w")
# GP28: headphone sense, 10k to jack tip
P("Rs", "res", "10k", {"a": (10, 5), "b": (6, 5)})
b.bridge((10, 5), (11, 5), why="HPS")
N("HPS", "U1.GP28", "Rs.a")
pad("W_TIP", (6, 4), "jack tip+ring"); b.bridge((6, 4), (6, 5), why="tip pad")
P("Chp", "cap", "10uF", {"a": (5, 5), "b": (3, 5)})
b.bridge((5, 5), (6, 5), why="tip to Chp")
P("Rhp", "res", "220", {"a": (3, 6), "b": (2, 6)})
b.bridge((3, 5), (3, 6), why="Chp to Rhp")
N("TIP", "Rs.b", "W_TIP.w", "Chp.a")
N("HPC", "Chp.b", "Rhp.a")
pad("W_SCL", (10, 6), "OLED SCL");  b.bridge((10, 6), (11, 6), why="SCL")
pad("W_SDA", (10, 7), "OLED SDA");  b.bridge((10, 7), (11, 7), why="SDA")
N("SCL", "U1.GP27", "W_SCL.w"); N("SDA", "U1.GP26", "W_SDA.w")
pad("W_AMPEN", (10, 8), "amp enable jumper"); b.bridge((10, 8), (11, 8), why="AMPEN pad")
# GP14: PWM -> RC filter
P("R1", "res", "470", {"a": (10, 9), "b": (7, 9)}); b.bridge((10, 9), (11, 9), why="PWM")
N("PWM", "U1.GP14", "R1.a")
P("R2", "res", "1k", {"a": (6, 10), "b": (3, 10)})
P("Ca", "cap", "47nF", {"a": (7, 11), "b": (7, 13)})
b.bridge((7, 9), (7, 10), (7, 11), why="A node"); b.bridge((7, 10), (6, 10), why="A to R2")
N("A", "R1.b", "R2.a", "Ca.a")
P("Cb", "cap", "22nF", {"a": (3, 11), "b": (3, 13)})
P("Cc", "cap", "10uF", {"a": (2, 10), "b": (2, 8)})
b.bridge((3, 10), (3, 11), why="B node"); b.bridge((3, 10), (2, 10), why="B to Cc")
N("B", "R2.b", "Cb.a", "Cc.a")
b.bare((2, 8), (2, 6), why="AUD up col 2")
b.bare((1, 8), (1, 18), why="AUD bus col 1"); b.bridge((2, 8), (1, 8), why="AUD")
P("Rin", "res", "220k", {"a": (2, 18), "b": (5, 18)}); b.bridge((1, 18), (2, 18), why="AUD to Rin")
N("AUD", "Cc.b", "Rhp.b", "Rin.a")

# ------------------------------------------------------------------ amp, rotated (inputs left)
P("U2", "dip8", "TDA2822M", {"5": (6, 16), "6": (6, 17), "7": (6, 18), "8": (6, 19),
                              "4": (9, 16), "3": (9, 17), "2": (9, 18), "1": (9, 19)})
P("Cg", "cap", "10nF", {"a": (6, 15), "b": (6, 13)}); b.bridge((6, 15), (6, 16), why="N5")
b.bridge((6, 15), (7, 15), (8, 15), why="N5 to Cf")
P("Cf", "elec", "10uF", {"-": (8, 15), "+": (8, 14)})
b.bridge((6, 19), (6, 20), why="N8")
b.jumper((6, 20), (8, 14), why="N8 to Cf+")
N("N5", "U2.5", "Cg.a", "Cf.-"); N("N8", "U2.8", "Cf.+")
b.bridge((6, 17), (5, 17), (4, 17), why="pin6 GND")
b.bridge((6, 18), (5, 18), why="P7")
P("RV", "trim", "trimmer", {"1": (3, 20), "W": (4, 20), "3": (5, 20)}, nc={"1"})
b.bridge((5, 18), (5, 19), (5, 20), why="P7 to trimmer")
N("P7", "U2.7", "Rin.b", "RV.3")
# speaker outputs + Zobel
pad("W_SPKm", (10, 17), "speaker -"); P("Rz2", "res", "4.7", {"a": (11, 17), "b": (14, 17)})
b.bridge((9, 17), (10, 17), (11, 17), why="OUT2"); b.bridge((14, 17), (15, 17), why="Z2")
P("Cz2", "cap", "100nF", {"a": (15, 17), "b": (17, 17)})
N("OUT2", "U2.3", "W_SPKm.w", "Rz2.a"); N("Z2", "Rz2.b", "Cz2.a")
pad("W_SPKp", (10, 19), "speaker +"); P("Rz1", "res", "4.7", {"a": (11, 19), "b": (14, 19)})
b.bridge((9, 19), (10, 19), (11, 19), why="OUT1"); b.bridge((14, 19), (15, 19), why="Z1")
P("Cz1", "cap", "100nF", {"a": (15, 19), "b": (17, 19)})
N("OUT1", "U2.1", "W_SPKp.w", "Rz1.a"); N("Z1", "Rz1.b", "Cz1.a")

# ------------------------------------------------------------------ amp power switch (top right of the lower zone)
P("Q1", "to92", "SS8550 PNP", {"E": (11, 12), "B": (12, 12), "C": (13, 12)}, up=False)   # flat face toward the bottom edge: E B C left to right
P("Q2", "to92", "2N3904 NPN", {"E": (15, 12), "B": (16, 12), "C": (17, 12)}, up=False)
pad("W_VB2", (10, 11), "VB+ wire 2")
P("Rpu", "res", "10k", {"a": (11, 11), "b": (12, 11)})
b.bridge((10, 11), (11, 11), (11, 12), why="VB at Q1")
b.bridge((12, 11), (12, 12), why="QB")
P("Rb1", "res", "1k", {"a": (12, 10), "b": (17, 10)})
b.bridge((12, 10), (12, 11), why="Rb1 to QB")
b.bridge((17, 10), (17, 11), (17, 12), why="QC")
P("Rb2", "res", "4.7k", {"a": (13, 11), "b": (16, 11)})
b.bridge((16, 11), (16, 12), why="QBB")
b.jumper((10, 8), (13, 11), why="AMP_EN")
N("QB", "Q1.B", "Rpu.b", "Rb1.a")
N("QC", "Q2.C", "Rb1.b")
N("QBB", "Q2.B", "Rb2.b"); N("AMPEN", "U1.GP15", "W_AMPEN.w", "Rb2.a")
b.bridge((13, 12), (13, 13), why="AMPV at Q1")
# AMPV: Q1 collector + amp pin 2 + supply caps
b.bridge((9, 18), (10, 18), (11, 18), why="VS")
P("Cs1", "elec", "10uF", {"+": (11, 21), "-": (11, 22)}, dia=2.0)
P("Cs2", "elec", "100uF", {"+": (8, 21), "-": (8, 22)}, dia=3.2)
P("Cs3", "elec", "100uF", {"+": (14, 21), "-": (14, 22)}, dia=3.2)
b.jumper((11, 18), (9, 21), why="VS to AMPV row")
b.jumper((13, 13), (12, 21), why="Q1 collector to AMPV row")
b.bare((8, 21), (9, 21), (11, 21), (12, 21), (14, 21), why="AMPV row 21")
N("AMPV", "Q1.C", "U2.2", "Cs1.+", "Cs2.+", "Cs3.+")
for c in (8, 11, 14): b.bridge((c, 22), (c, 23), why="cap - to spine")
N("VB_top", "D1.A", "W_VB1.w")
N("VB_amp", "W_VB2.w", "Q1.E", "Rpu.a")

# ------------------------------------------------------------------ right side: OLED buttons and the SD header (module flipped, order top to bottom: GND MISO SCK MOSI CS 3V3)
pad("W_K1", (18, 7), "OLED K1 (previous)"); b.bridge((17, 7), (18, 7), why="K1"); N("K1", "U1.GP6", "W_K1.w")
P("SD", "sd", "microSD module header (flipped)", {"GND": (18, 1), "MISO": (18, 2), "SCK": (18, 3), "MOSI": (18, 4), "CS": (18, 5), "VCC": (18, 6)})
b.bridge((17, 3), (18, 3), why="SD SCK"); b.bridge((17, 4), (18, 4), why="SD MOSI"); b.bridge((17, 5), (18, 5), why="SD CS")
b.jumper((17, 1), (18, 2), why="MISO jumper")
N("SD_CS", "U1.GP4", "SD.CS"); N("SD_SCK", "U1.GP2", "SD.SCK"); N("SD_MOSI", "U1.GP3", "SD.MOSI"); N("SD_MISO", "U1.GP0", "SD.MISO")
b.jumper((9, 3), (18, 6), why="3V3 to SD VCC")
b.jumper((18, 1), (18, 14), why="SD GND")
pad("W_K2", (18, 8), "OLED K2 (play/pause)"); b.bridge((17, 8), (18, 8), why="K2"); N("K2", "U1.GP7", "W_K2.w")
pad("W_K3", (18, 9), "OLED K3 (next)"); b.bridge((17, 9), (18, 9), why="K3"); N("K3", "U1.GP8", "W_K3.w")

# ------------------------------------------------------------------ ground: left spine, col 4, bottom spine, col 17, right spine
pad("W_SLEEVE", (2, 13), "jack sleeve", dy=12); pad("W_OLED_GND", (5, 13), "OLED GND", dy=12); pad("W_BATM", (6, 23), "battery -")
gnd = ["U1.GND", "W_GND0.w", "Ca.b", "Cb.b", "Cg.b", "U2.6", "U2.4", "Cz2.b", "Cz1.b", "RV.W", "Q2.E", "SD.GND",
       "Cs1.-", "Cs2.-", "Cs3.-", "W_SLEEVE.w", "W_OLED_GND.w", "W_BATM.w"]
N("GND", *gnd)
b.bare((2, 13), (3, 13), (4, 13), (5, 13), (6, 13), (7, 13), (9, 13), (10, 13), why="GND spine row 13")
b.bare((9, 13), (9, 16), why="pin4 GND up")
b.bare((4, 13), (4, 17), (4, 20), (4, 23), why="GND col 4")
b.bare((4, 23), (6, 23), (8, 23), (11, 23), (14, 23), (17, 23), why="GND bottom spine")
b.bridge((15, 12), (15, 13), (15, 14), why="Q2 emitter")
b.bare((15, 14), (16, 14), (17, 14), why="GND row 14 right")
b.bare((17, 14), (17, 17), (17, 19), (17, 23), why="GND col 17")
b.bridge((17, 14), (18, 14), why="SD GND lands")

if __name__ == "__main__":
    errs, warns = b.check()
    print("ERRORS:"); [print("  ", e) for e in errs]
    print("WARNINGS:", len(warns)); [print("  ", w) for w in warns if "no net" not in w]
    open("top.svg", "w").write(b.svg(False)); open("back.svg", "w").write(b.svg(True))
