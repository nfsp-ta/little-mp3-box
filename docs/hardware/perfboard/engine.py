#!/usr/bin/env python3
"""Tiny perfboard model: parts, back-side links, connectivity checker, SVG drawings.

Board: 5 x 7 cm, 18 columns (x, 1..18, left to right) by 24 rows (y, 1..24, top to bottom),
2.54 mm pitch, plated through holes. Parts on top, solder side on the back.
A hole is written (col, row).

Links are the conductive connections made on the back:
  bridge: solder blob across orthogonally adjacent holes (a path of adjacent holes)
  bare:   bare wire laid straight along a row or column, soldered at the listed holes
  jumper: insulated wire between holes
"""
import collections, math

COLS, ROWS = 18, 24
PITCH = 24  # px per hole in the SVG


class Board:
    def __init__(self):
        self.parts = collections.OrderedDict()
        self.links = []
        self.nets = collections.OrderedDict()

    # ---- building
    def part(self, name, kind, value, leads, **kw):
        assert name not in self.parts, name
        self.parts[name] = dict(kind=kind, value=value, leads=leads, **kw)

    def net(self, name, *pins):
        assert name not in self.nets, name
        self.nets[name] = list(pins)

    def bridge(self, *holes, why=""):
        self.links.append(dict(kind="bridge", holes=list(holes), why=why))

    def bare(self, *holes, why=""):
        self.links.append(dict(kind="bare", holes=list(holes), why=why))

    def jumper(self, a, b, why=""):
        self.links.append(dict(kind="jumper", holes=[a, b], why=why))

    # ---- checking
    def lead_holes(self):
        d = {}
        for pn, p in self.parts.items():
            for pin, h in p["leads"].items():
                d.setdefault(h, []).append(f"{pn}.{pin}")
        return d

    def check(self):
        errs, warns = [], []
        lh = self.lead_holes()
        for h, who in lh.items():
            if len(who) > 1:
                errs.append(f"hole {h} used by {who}")
            if not (1 <= h[0] <= COLS and 1 <= h[1] <= ROWS):
                errs.append(f"hole {h} is off the board ({who})")
        # link validity
        for L in self.links:
            hs = L["holes"]
            for h in hs:
                if not (1 <= h[0] <= COLS and 1 <= h[1] <= ROWS):
                    errs.append(f"link hole {h} off board: {L['why']}")
            if L["kind"] == "bridge":
                for a, b in zip(hs, hs[1:]):
                    if abs(a[0] - b[0]) + abs(a[1] - b[1]) != 1:
                        # allow bridge paths that are listed as a star: check adjacency to any earlier hole
                        if not any(abs(a2[0] - b[0]) + abs(a2[1] - b[1]) == 1 for a2 in hs[:hs.index(b)]):
                            errs.append(f"bridge {a}->{b} not adjacent: {L['why']}")
            if L["kind"] == "bare":
                cs = {h[0] for h in hs}; rs = {h[1] for h in hs}
                if len(cs) > 1 and len(rs) > 1:
                    errs.append(f"bare wire not straight: {hs} {L['why']}")
                else:
                    c0, c1 = min(cs), max(cs); r0, r1 = min(rs), max(rs)
                    for c in range(c0, c1 + 1):
                        for r in range(r0, r1 + 1):
                            if (c, r) not in hs and (c, r) in lh:
                                errs.append(f"bare wire {hs[0]}..{hs[-1]} passes over lead {lh[(c, r)]} at {(c, r)}")
        # union-find
        parent = {}
        def find(x):
            parent.setdefault(x, x)
            while parent[x] != x:
                parent[x] = parent[parent[x]]; x = parent[x]
            return x
        def union(a, b):
            parent[find(a)] = find(b)
        for h in lh: find(h)
        for L in self.links:
            for h in L["holes"]: find(h)
            for a, b in zip(L["holes"], L["holes"][1:]) if L["kind"] != "bridge" else []:
                union(a, b)
            if L["kind"] == "bridge":
                for h in L["holes"][1:]:
                    union(L["holes"][0], h)
        comp_nets = collections.defaultdict(set)
        net_of_pin = {}
        for nn, pins in self.nets.items():
            for pin in pins:
                if pin in net_of_pin:
                    errs.append(f"{pin} is in two nets: {net_of_pin[pin]} and {nn}")
                net_of_pin[pin] = nn
                pn, pk = pin.split(".")
                if pn not in self.parts or pk not in self.parts[pn]["leads"]:
                    errs.append(f"net {nn}: unknown pin {pin}")
                    continue
                h = self.parts[pn]["leads"][pk]
                comp_nets[find(h)].add(nn)
        for pn, p in self.parts.items():
            for pk in p["leads"]:
                pin = f"{pn}.{pk}"
                if pin not in net_of_pin and p["kind"] not in ("zero_nc",):
                    if not p.get("nc", set()) or pk not in p["nc"]:
                        warns.append(f"{pin} is in no net (unused pin)")
        for c, ns in comp_nets.items():
            if len(ns) > 1:
                errs.append(f"SHORT: nets {sorted(ns)} are joined")
        seen = collections.defaultdict(set)
        for c, ns in comp_nets.items():
            for n in ns: seen[n].add(c)
        for n, cs in seen.items():
            if len(cs) > 1:
                errs.append(f"OPEN: net {n} is split in {len(cs)} pieces")
        # adjacency risk: neighbouring used holes of different nets
        used = set(lh) | {h for L in self.links for h in L["holes"]}
        comp_of = {h: find(h) for h in used}
        for (c, r) in used:
            for dc, dr in ((1, 0), (0, 1)):
                o = (c + dc, r + dr)
                zp = {h for h in self.parts["U1"]["leads"].values()}
                if o in used and comp_of[(c, r)] != comp_of[o] and not ((c, r) in zp and o in zp):
                    warns.append(f"adjacent holes {(c, r)} {o} are different nets: keep solder apart")
        # body collisions
        rects = []
        for pn, p in self.parts.items():
            for r in self.body_rects(pn):
                rects.append((pn, r))
        for (a, ra), (b, rb) in ((x, y) for x, y in itertools.combinations(rects, 2)):
            if a == b: continue
            if ra[0] < rb[2] - .1 and rb[0] < ra[2] - .1 and ra[1] < rb[3] - .1 and rb[1] < ra[3] - .1:
                errs.append(f"BODY overlap: {a} and {b}")
        return errs, sorted(set(warns))

    # ---- footprints (in hole units, centre of hole (c,r) is at c,r)
    def body_rects(self, pn):
        p = self.parts[pn]; k = p["kind"]; L = p["leads"]
        if k in ("res", "diode", "cap"):
            (a, b) = list(L.values())[:2]
            cx, cy = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
            span = math.hypot(a[0] - b[0], a[1] - b[1])
            length = {"res": 2.5, "diode": 1.6, "cap": 1.9}[k]
            thick = {"res": .9, "diode": .8, "cap": 1.2}[k]
            if span <= 1.05:     # standing upright
                length, thick = 0.9, 0.9
            else:
                length = min(length, span - .3)
            if abs(a[1] - b[1]) < 1e-9:
                return [(cx - length / 2, cy - thick / 2, cx + length / 2, cy + thick / 2)]
            return [(cx - thick / 2, cy - length / 2, cx + thick / 2, cy + length / 2)]
        if k == "elec":
            (a, b) = list(L.values())[:2]
            d = p.get("dia", 2.0)
            cx, cy = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
            return [(cx - d / 2, cy - d / 2, cx + d / 2, cy + d / 2)]
        if k == "dip8":
            cs = sorted({h[0] for h in L.values()}); rs = sorted({h[1] for h in L.values()})
            return [(cs[0] + .5, rs[0] - .4, cs[1] - .5, rs[-1] + .4)]
        if k == "to92":
            hs = list(L.values())
            c0 = min(h[0] for h in hs); c1 = max(h[0] for h in hs); r = hs[0][1]
            d = p.get("up", True)
            if len(set(h[0] for h in hs)) == 1:   # leads in a column
                r0 = min(h[1] for h in hs); r1 = max(h[1] for h in hs)
                return [(c0 - (1.7 if d else 0), r0 - .4, c0 + (0 if d else 1.7), r1 + .4)]
            return [(c0 - .4, r - (1.7 if d else 0), c1 + .4, r + (0 if d else 1.7))]
        if k == "trim":
            hs = list(L.values())
            c0 = min(h[0] for h in hs); c1 = max(h[0] for h in hs)
            r0 = min(h[1] for h in hs); r1 = max(h[1] for h in hs)
            if c0 == c1:
                return [(c0 - .9, r0 - .3, c0 + 1.0, r1 + .3)]
            return [(c0 - .3, r0 - .9, c1 + .3, r0 + 1.0)]
        if k == "zero":
            return [(10.46, 0.37, 17.54, 9.62)]
        if k == "sd":
            hs = list(L.values()); r0 = min(h[1] for h in hs); r1 = max(h[1] for h in hs)
            return [(17.5, (r0 + r1) / 2 - 4.7, 18 + 17, (r0 + r1) / 2 + 4.7)]
        return []   # pads, wires

    # ---- drawing
    def svg(self, back=False):
        W = (COLS + 1) * PITCH; H = (ROWS + 1) * PITCH
        def X(c): return (COLS + 1 - c if back else c) * PITCH
        def Y(r): return r * PITCH
        XW = W + (0 if back else 14 * PITCH)
        o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{XW*1.6}" height="{H*1.6}" viewBox="0 0 {XW} {H}" font-family="Arial,sans-serif">']
        o.append(f'<rect x="{0.4 * PITCH}" y="{0.4 * PITCH}" width="{W - 0.8 * PITCH}" height="{H - 0.8 * PITCH}" rx="6" fill="#2d6a4f" stroke="#1b4332"/>')
        for c in range(1, COLS + 1):
            o.append(f'<text x="{X(c)}" y="{0.35 * PITCH + 4}" font-size="9" fill="#ddd" text-anchor="middle">{c:02d}</text>')
        for r in range(1, ROWS + 1):
            o.append(f'<text x="4" y="{Y(r) + 3}" font-size="10" fill="#ddd">{chr(64 + r)}</text>')
        for c in range(1, COLS + 1):
            for r in range(1, ROWS + 1):
                o.append(f'<circle cx="{X(c)}" cy="{Y(r)}" r="4" fill="#d4af37" stroke="#7a5c00" stroke-width="0.8"/><circle cx="{X(c)}" cy="{Y(r)}" r="1.7" fill="#0b2518"/>')
        lh = self.lead_holes()
        if not back:
            for pn in self.parts:
                p = self.parts[pn]
                for (x0, y0, x1, y1) in self.body_rects(pn):
                    fill = {"res": "#c9a66b", "diode": "#333", "cap": "#e9c46a", "elec": "#264653", "dip8": "#222",
                            "to92": "#555", "trim": "#2a6fdb", "zero": "#5e548e", "sd": "#1d3557"}.get(p["kind"], "none")
                    o.append(f'<rect x="{X(x0) if not back else X(x1)}" y="{Y(y0)}" width="{(x1 - x0) * PITCH}" height="{(y1 - y0) * PITCH}" rx="4" fill="{fill}" fill-opacity="0.82" stroke="#000" stroke-width="0.6"/>')
                if p["kind"] in ("res", "diode", "cap", "elec", "to92", "dip8", "trim", "sd"):
                    (x0, y0, x1, y1) = self.body_rects(pn)[0]
                    o.append(f'<text x="{(X(x0) + X(x1)) / 2}" y="{(Y(y0) + Y(y1)) / 2 + 3}" font-size="8" fill="#fff" text-anchor="middle">{pn}</text><text x="{(X(x0) + X(x1)) / 2}" y="{(Y(y0) + Y(y1)) / 2 + 12}" font-size="6.5" fill="#fff" text-anchor="middle">{p["value"] if p["kind"] != "dip8" else ""}</text>')
                if p["kind"] == "zero":
                    o.append(f'<text x="{X(14)}" y="{Y(4.5)}" font-size="11" fill="#fff" text-anchor="middle">RP2040-Zero (USB-C up)</text>')
                for pin, (c, r) in p["leads"].items():
                    o.append(f'<circle cx="{X(c)}" cy="{Y(r)}" r="4.2" fill="#c0c0c0" stroke="#000" stroke-width="0.7"/>')
                    if p["kind"] == "pad":
                        left = (c < 12 or c == 18) and c > 3
                        o.append(f'<text x="{X(c) + (-7 if left else 7)}" y="{Y(r) - 5 + p.get("dy", 0)}" font-size="7" font-weight="bold" fill="#ffe66d" text-anchor="{"end" if left else "start"}">{p["value"]}</text>')
                    if p["kind"] in ("zero", "dip8", "to92", "trim", "sd") or pn.startswith("W"):
                        dx = -8 if (p["kind"] == "zero" and c < 14) else 8 if p["kind"] == "zero" else 0
                        anchor = "end" if (p["kind"] == "zero" and c < 14) else "start" if p["kind"] == "zero" else "middle"
                        if p["kind"] in ("zero",):
                            o.append(f'<text x="{X(c) + dx}" y="{Y(r) + 3}" font-size="7" fill="#fff" text-anchor="{anchor}">{pin}</text>')
                        elif p["kind"] != "zero":
                            o.append(f'<text x="{X(c)}" y="{Y(r) - 6}" font-size="6.5" fill="#fff" text-anchor="middle">{pin}</text>')
        else:
            for L in self.links:
                hs = L["holes"]
                if L["kind"] == "bridge":
                    for a, b in zip(hs, hs[1:]) if all(abs(a[0]-b[0])+abs(a[1]-b[1]) == 1 for a, b in zip(hs, hs[1:])) else [(hs[0], h) for h in hs[1:]]:
                        o.append(f'<line x1="{X(a[0])}" y1="{Y(a[1])}" x2="{X(b[0])}" y2="{Y(b[1])}" stroke="#e5e5e5" stroke-width="7" stroke-linecap="round"/>')
                elif L["kind"] == "bare":
                    o.append(f'<line x1="{X(hs[0][0])}" y1="{Y(hs[0][1])}" x2="{X(hs[-1][0])}" y2="{Y(hs[-1][1])}" stroke="#f4a261" stroke-width="3.5" stroke-linecap="round"/>')
                else:
                    cols = ["#e63946", "#4cc9f0", "#9b5de5", "#00f5d4", "#ff9f1c", "#f15bb5"]
                    col = cols[(hash(L["why"]) % len(cols))]
                    a, b = hs[0], hs[-1]
                    mx, my = (X(a[0]) + X(b[0])) / 2, (Y(a[1]) + Y(b[1])) / 2
                    o.append(f'<path d="M{X(a[0])} {Y(a[1])} Q{mx + 10} {my - 10} {X(b[0])} {Y(b[1])}" fill="none" stroke="{col}" stroke-width="2.5" stroke-dasharray="1 0"/>')
                    o.append(f'<text x="{mx + 12}" y="{my - 8}" font-size="8" fill="{col}">{L["why"]}</text>')
            for h, who in lh.items():
                o.append(f'<circle cx="{X(h[0])}" cy="{Y(h[1])}" r="3.4" fill="#888" stroke="#000" stroke-width="0.6"/>')
                lab = who[0] if who[0].split(".")[0].startswith("W") else ""
        o.append(f'<text x="{W / 2}" y="{H - 4}" font-size="11" fill="#222" text-anchor="middle">{"BACK (solder side, mirrored left-right)" if back else "TOP (component side)"}</text>')
        o.append("</svg>")
        return "\n".join(o)
import itertools
