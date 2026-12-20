#!/usr/bin/env python3
"""Vector cut files (DXF + SVG) for the 12 mm-stroke 7-segment overlay.

1:1 mm, no dimensions, one closed path per aperture, four 2.2 mm holes and
the 100 x 170 rounded outline.  Use these for a cutter; the PNG is only a
reference drawing.
"""
import math
import os

import ezdxf
from ezdxf import units

from cut_files import SEG, NPTH, W, H, R_CORNER

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")


def write_svg(path):
    L = ['<?xml version="1.0" encoding="UTF-8"?>',
         f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}mm" height="{H}mm" '
         f'viewBox="0 0 {W} {H}">',
         '<g fill="none" stroke="#000000" stroke-width="0.05" '
         'stroke-linejoin="round">',
         f'<rect x="0" y="0" width="{W}" height="{H}" rx="{R_CORNER}"/>']
    for name in "AGDFBEC":
        s = SEG[name]
        pts = " ".join(f"{x:.3f},{H - y:.3f}" for x, y in s["pts"])
        L.append(f'<polygon points="{pts}"/>')
    for hx, hy, hd in NPTH:
        L.append(f'<circle cx="{hx:.3f}" cy="{H - hy:.3f}" r="{hd / 2:.3f}"/>')
    L += ['</g>', '</svg>', '']
    with open(path, "w") as fh:
        fh.write("\n".join(L))


def write_dxf(path):
    doc = ezdxf.new("R2010")
    doc.units = units.MM
    doc.layers.add("CUT", color=1)
    msp = doc.modelspace()

    for name in "AGDFBEC":
        msp.add_lwpolyline(SEG[name]["pts"], close=True,
                           dxfattribs={"layer": "CUT"})
    for hx, hy, hd in NPTH:
        msp.add_circle((hx, hy), hd / 2, dxfattribs={"layer": "CUT"})

    a = {"layer": "CUT"}
    msp.add_line((R_CORNER, 0), (W - R_CORNER, 0), dxfattribs=a)
    msp.add_arc((W - R_CORNER, R_CORNER), R_CORNER, 270, 360, dxfattribs=a)
    msp.add_line((W, R_CORNER), (W, H - R_CORNER), dxfattribs=a)
    msp.add_arc((W - R_CORNER, H - R_CORNER), R_CORNER, 0, 90, dxfattribs=a)
    msp.add_line((W - R_CORNER, H), (R_CORNER, H), dxfattribs=a)
    msp.add_arc((R_CORNER, H - R_CORNER), R_CORNER, 90, 180, dxfattribs=a)
    msp.add_line((0, H - R_CORNER), (0, R_CORNER), dxfattribs=a)
    msp.add_arc((R_CORNER, R_CORNER), R_CORNER, 180, 270, dxfattribs=a)

    doc.saveas(path)


def write_cricut_dxf(path):
    """R12 / AC1009, only POLYLINE + CIRCLE, no LWPOLYLINE or ARC."""
    doc = ezdxf.new("R12")
    doc.layers.add("CUT", color=1)
    msp = doc.modelspace()
    for name in "AGDFBEC":
        msp.add_polyline2d(SEG[name]["pts"], close=True,
                           dxfattribs={"layer": "CUT"})
    for hx, hy, hd in NPTH:
        msp.add_circle((hx, hy), hd / 2, dxfattribs={"layer": "CUT"})

    # rounded outline, arcs flattened to short lines (no ARC entities)
    pts = []
    def add(p):
        if not pts or abs(p[0] - pts[-1][0]) > 1e-9 or abs(p[1] - pts[-1][1]) > 1e-9:
            pts.append(p)
    def arc(cx, cy, r, a0, a1, n=8):
        for i in range(n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n)
            add((cx + r * math.cos(a), cy + r * math.sin(a)))

    add((R_CORNER, 0))
    add((W - R_CORNER, 0))
    arc(W - R_CORNER, R_CORNER, R_CORNER, 270, 360)
    add((W, R_CORNER))
    add((W, H - R_CORNER))
    arc(W - R_CORNER, H - R_CORNER, R_CORNER, 0, 90)
    add((W - R_CORNER, H))
    add((R_CORNER, H))
    arc(R_CORNER, H - R_CORNER, R_CORNER, 90, 180)
    add((0, H - R_CORNER))
    add((0, R_CORNER))
    arc(R_CORNER, R_CORNER, R_CORNER, 180, 270)
    msp.add_polyline2d(pts, close=True, dxfattribs={"layer": "CUT"})
    doc.saveas(path)


def write_cricut_svg(path):
    """Minimal SVG: line-segment paths + circles only, 100 x 170 mm."""
    # outline as straight segments, corners approximated (no arcs)
    op = []
    def add(p):
        if not op or abs(p[0] - op[-1][0]) > 1e-9 or abs(p[1] - op[-1][1]) > 1e-9:
            op.append(p)
    def arc(cx, cy, r, a0, a1, n=8):
        for i in range(n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n)
            add((cx + r * math.cos(a), cy + r * math.sin(a)))
    add((R_CORNER, 0)); add((W - R_CORNER, 0))
    arc(W - R_CORNER, R_CORNER, R_CORNER, 270, 360)
    add((W, R_CORNER)); add((W, H - R_CORNER))
    arc(W - R_CORNER, H - R_CORNER, R_CORNER, 0, 90)
    add((W - R_CORNER, H)); add((R_CORNER, H))
    arc(R_CORNER, H - R_CORNER, R_CORNER, 90, 180)
    add((0, H - R_CORNER)); add((0, R_CORNER))
    arc(R_CORNER, R_CORNER, R_CORNER, 180, 270)

    L = ['<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="170mm" '
         'viewBox="0 0 100 170">']
    d = "M " + " L ".join(f"{x:.3f} {H - y:.3f}" for x, y in op) + " Z"
    L.append(f'<path d="{d}" fill="none" stroke="#000000" stroke-width="0.1"/>')
    for name in "AGDFBEC":
        pts = [(x, H - y) for x, y in SEG[name]["pts"]]
        d = "M " + " L ".join(f"{x:.3f} {y:.3f}" for x, y in pts) + " Z"
        L.append(f'<path d="{d}" fill="none" stroke="#000000" '
                 f'stroke-width="0.1"/>')
    for hx, hy, hd in NPTH:
        L.append(f'<circle cx="{hx:.3f}" cy="{H - hy:.3f}" r="{hd / 2:.3f}" '
                 f'fill="none" stroke="#000000" stroke-width="0.1"/>')
    L.append('</svg>')
    with open(path, "w") as fh:
        fh.write("\n".join(L) + "\n")


def write_cricut_holes_svg(path):
    """One compound path: outer sheet with 7 segment holes + 4 hole circles.

    fill-rule=evenodd means everything inside the outer path that is also
    inside a segment/circle subpath is a hole.  Design Space sees one shape
    with holes, so no manual subtraction/identification is needed.
    """
    op = []
    def add(p):
        if not op or abs(p[0] - op[-1][0]) > 1e-9 or abs(p[1] - op[-1][1]) > 1e-9:
            op.append(p)
    def arc(cx, cy, r, a0, a1, n=8):
        for i in range(n + 1):
            a = math.radians(a0 + (a1 - a0) * i / n)
            add((cx + r * math.cos(a), cy + r * math.sin(a)))
    add((R_CORNER, 0)); add((W - R_CORNER, 0))
    arc(W - R_CORNER, R_CORNER, R_CORNER, 270, 360)
    add((W, R_CORNER)); add((W, H - R_CORNER))
    arc(W - R_CORNER, H - R_CORNER, R_CORNER, 0, 90)
    add((W - R_CORNER, H)); add((R_CORNER, H))
    arc(R_CORNER, H - R_CORNER, R_CORNER, 90, 180)
    add((0, H - R_CORNER)); add((0, R_CORNER))
    arc(R_CORNER, R_CORNER, R_CORNER, 180, 270)

    parts = ["M " + " L ".join(f"{x:.3f} {H - y:.3f}" for x, y in op) + " Z"]
    for name in "AGDFBEC":
        pts = [(x, H - y) for x, y in SEG[name]["pts"]]
        parts.append("M " + " L ".join(f"{x:.3f} {y:.3f}" for x, y in pts) + " Z")
    for hx, hy, hd in NPTH:
        cx, cy, r = hx, H - hy, hd / 2
        pts = [(cx + r * math.cos(2 * math.pi * k / 24),
                cy + r * math.sin(2 * math.pi * k / 24)) for k in range(24)]
        parts.append("M " + " L ".join(f"{x:.3f} {y:.3f}" for x, y in pts) + " Z")

    svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="170mm" '
           'viewBox="0 0 100 170">\n'
           '<path fill="#000000" fill-rule="evenodd" d="' + " ".join(parts) + '"/>\n'
           '</svg>\n')
    with open(path, "w") as fh:
        fh.write(svg)


def main():
    svg = os.path.join(OUT, "segments_cut.svg")
    dxf = os.path.join(OUT, "segments_cut.dxf")
    cdxf = os.path.join(OUT, "segments_cut_cricut.dxf")
    write_svg(svg)
    write_dxf(dxf)
    write_cricut_dxf(cdxf)
    csvg = os.path.join(OUT, "segments_cut_cricut.svg")
    write_cricut_svg(csvg)
    chsvg = os.path.join(OUT, "segments_cut_cricut_holes.svg")
    write_cricut_holes_svg(chsvg)
    print(svg)
    print(dxf)
    print(cdxf)
    print(csvg)
    print(chsvg)


if __name__ == "__main__":
    main()
