# WS2812B 7-segment display — 100 × 170 mm, 2-layer

24 × WS2812B 5050 forming a 7-segment digit (80 × 150 mm). **Top:** 5 V pour +
data chain + 24 LEDs. **Bottom:** solid GND plane, **3 solder pads per connector**
for your wires, and the **C10 470 µF** pads (customer-installed on the back).
Connectors are both on the bottom edge — J1 in on the right, J2 out on the left.

![Top](out/preview_top.png)
![Bottom](out/preview_bottom.png)

> The bottom image is drawn as seen from the **top** (through the board), so the
> bottom silkscreen appears mirrored; flip the board in your hand and it reads
> normally.

| | |
|---|---|
| Board | **100 × 170 mm, 2 layers**, 1.0 mm FR4, 1 oz, HASL, green |
| Top | 5 V pour + data chain + 24 LEDs |
| Bottom | solid GND plane + 6 wire pads + C10 pads + bottom silk |
| LEDs | 24 × WS2812B: A/G/D = 4 each, B/C/E/F = 3 each |
| Bulk cap | **C10, 470 µF 10 V SMD**, not placed by the fab — 5.0 × 3.0 mm pads on the back |
| Connectors | **J1 right, J2 left, bottom edge**, 1×3 2.54 mm THT **plus 3 back pads each** |
| Holes | **36 PTH** (6 header + 24 LED grounds + 2 C10 + 4 wire-pad vias), 4 NPTH |
| Finish | HASL lead-free |

---

## 1. J1 / J2 — holes *and* surface pads

Each connector now has **two ways to connect**, both on the same three nets:

**a) The through-holes** (for a 1×3 header or wire-through)
1.0 mm drilled, plated, 1.8 mm pad on both sides, mask open on both sides.

**b) Three back-side surface solder pads** (what you asked for)
2.0 × 2.0 mm, at the same 2.54 mm pitch, 3.5 mm inboard of the holes:

| J1 pad (x, y) | Net | Via to top |
|---|---|---|
| (78.00, 8.0) | +5 V | 0.3 mm via into the 5 V pour |
| (80.54, 8.0) | DIN | 0.3 mm via into the data trace |
| (83.08, 8.0) | GND | thermal relief into the bottom GND plane |

| J2 pad (x, y) | Net | Via to top |
|---|---|---|
| (12.00, 8.0) | +5 V | 0.3 mm via into the 5 V pour |
| (14.54, 8.0) | DOUT | 0.3 mm via into the data trace |
| (17.08, 8.0) | GND | thermal relief into the bottom GND plane |

So **+5 V and data each get a dedicated via** from the back pad to the top layer;
GND doesn't need one because the back pad sits directly on the GND plane. The
through-holes remain available if you later decide to fit headers or pass a wire
through the board. You can solder your wires flat on the 2 × 2 mm back pads
(no need to fill the holes).

The through-hole pads are still there and plated — they were simply not visible
in the old preview because the drill holes were not drawn. The new bottom image
shows both the 1.0 mm holes and the 0.3 mm vias as black dots.

**LED grounds** are separate: each LED GND pad is isolated from the top 5 V pour
and tied by a short trace to a 0.3 mm via down to the bottom GND plane (24 of
them).

**C10 on the back:** pads on `B_Cu`; the **+** pad has two 0.3 mm vias into the
top 5 V pour, the **–** pad has a 4-spoke thermal relief into the GND plane.
`B_Silkscreen` marks the body, the `+`, and mirrored `C10 470uF`.

---

## 2. What the fab places, and how it knows where

| File | Content |
|---|---|
| `CPL_JLCPCB.csv` | **24 rows, LEDs only** — designator, X, Y, layer, rotation |
| `BOM_JLCPCB.csv` | **one line: 24 × WS2812B (C2761795)** |
| `F_Paste.gtp` / `F_Mask.gts` | stencil apertures / mask openings |

C10 and J1/J2 are **not in the CPL and not in the assembly BOM** — the fab places
only the 24 LEDs. `BOM_full.csv` lists C10 and the headers as *DNP*.

The pick-and-place machine uses X/Y/rotation from the CPL; it never reads the
silkscreen. The LEDs are at **0 / 90 / 180 / 270°**. Check **B3** (first CPL row)
or **D1** in the fab preview; if the part's zero differs, add the same offset to
all 24.

---

## 3. Layout, names and labels

**Chain** (right → left):

```
J1.2 (DIN) → B3 → B2 → B1 → C3 → C2 → C1 → D4 → D3 → D2 → D1
           → E3 → E2 → E1 → F3 → F2 → F1 → A1 → A2 → A3 → A4
           → G4 → G3 → G2 → G1 → J2.2 (DOUT)
```

Every LED has its reference **beside** it (`A1…A4`, `B1…B3`, `C1…C3`, `D1…D4`,
`E1…E3`, `F1…F3`, `G1…G4`) — not underneath. The top silk also has
`5V / DIN / GND` and `5V / DOUT / GND`; the bottom silk repeats
`J1 GND DIN 5V` and `J2 GND DOUT 5V` next to the wire pads.

**Digit geometry** (origin bottom-left, mm):

| Segment | LEDs | LED centres | PVC cutout |
|---|---|---|---|
| A | 4 | (20/40/60/80, 157.5) | 17,154 → 83,161 |
| G | 4 | (20/40/60/80, 85) | 17,81.5 → 83,88.5 |
| D | 4 | (20/40/60/80, 12.5) | 17,9.5 → 83,16.5 |
| F | 3 | (12.5, 145/122.5/100) | 9,97 → 15.5,148 |
| B | 3 | (87.5, 100/122.5/145) | 84.5,97 → 91,148 |
| E | 3 | (12.5, 70/47.5/25) | 9,22 → 15.5,73 |
| C | 3 | (87.5, 25/47.5/70) | 84.5,22 → 91,73 |

`segment_mask.dxf`: 7 apertures (`CUT`), board outline, 4 holes, A–G labels
(`LABEL`), 1.5 mm bridges.

---

## 4. Fitting C10 on the back

* C10 at **(68, 5)**, body 8.5 × 8.5 mm, 10.5 mm tall, on the **back**.
* Pads: **+5 V at (64.3, 5)**, **GND at (71.7, 5)**, **5.0 × 3.0 mm** (enlarged for hand soldering).
* The **+** on `B_Silkscreen` is next to the 5 V pad.
* Front stays flat for the PVC; leave ~12 mm behind the panel for the cap.
* Pads are opened by `B_Mask`, no paste (hand solder).

---

## 5. Power and signal

* 1.44 A worst case (24 × 60 mA); use 5 V / 3 A.
* **3.3 V logic into 5 V WS2812B is marginal** (V<sub>IH</sub> ≈ 3.5 V). Use a
  74AHCT125 or run the LEDs at 4.0–4.5 V.
* 330–470 Ω in series with DIN at J1.
* Data 0.3 mm over the bottom GND plane.

---

## 6. Ordering

1. Upload `out/WS2812B-7SEG-2L_gerbers.zip`; 2 layers, 100 × 170 mm, 1.0 mm, HASL.
2. PCB Assembly → **top side only**; upload `BOM_JLCPCB.csv` + `CPL_JLCPCB.csv`.
3. Do **not** add C10 or the headers to the assembly list.
4. Check B3/D1 rotation in the placement preview.

---

## 7. Verification

* 5 V top pour: **one region, 26/26 pads**;
* data: **25/25 links**, no shared copper;
* top GND: **24 islands, 24/24 pad-to-via**;
* bottom GND plane: **one region, 29/29 targets** (24 LED vias + J1.3 + J2.3 +
  C10 GND + 2 back-pad GNDs);
* C10: 1 back-side 5 V island, 2 vias to top, clear of the plane;
* J1/J2: **6 back pads, 4 vias to the top nets**, all isolated from the plane;
* all nets ≥ 0.20 mm after 0.10 mm dilation; **36 PTH + 4 NPTH** aligned;
* silkscreen clear of pads; DXF valid;
* **previews are rendered from the parsed Gerber layers**, not from the
  design tables, and the script asserts that the C10 pads exist in `B_Cu`
  (5.0 × 3.0) and `B_Mask` (5.1 × 3.1) and are gold at the correct pixel in
  `preview_bottom.png`;
* every pad's mask opening is checked: **102 top, 14 bottom**.

Not verified: thermal, EMC, firmware, LED binning, PVC fit, fab DFM.

---

## 8. Files

```
out/
├── WS2812B-7SEG-2L_gerbers.zip   ← fabrication (10 files)
├── gerbers/                       ← F/B Cu, F/B mask, F/B silk, paste, outline, PTH, NPTH
├── BOM_JLCPCB.csv                 ← 24 LEDs only
├── BOM_full.csv                   ← LEDs + C10 (DNP) + J1/J2 (DNP)
├── CPL_JLCPCB.csv                 ← 24 LEDs, rotations only
├── segment_mask.dxf               ← PVC cut-out drawing
├── preview_top.png                ← top: 5 V pour, data, refs
├── preview_bottom.png             ← bottom: plane, wire pads, C10, holes
│                                     + overlaid 2x C10/J1 detail panel
└── c10_zoom.png                   ← 2x close-up: C10 pads + J1 pads/holes
```

Regenerate:

```bash
python3 make_board.py
python3 verify.py
```
