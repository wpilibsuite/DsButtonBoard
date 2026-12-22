"""Pico 2 SL3 R9/R10 enclosure. Multi-tool, flush labels.

Run with Python and CadQuery 2.8.

Dimensions in mm, viewed from above with USB up. XY inputs are measured
right and down from the PCB's top left. Z is up from the mounting panel.
"""

from pathlib import Path

import cadquery as cq
import matplotlib
import numpy as np

OUT = Path(__file__).resolve().parent
PCB_W, PCB_H = 70, 90
HOLES = [(x, y) for x in (18, 52) for y in (4.5, 85.5)]
TABS = [(x, y) for x in (-13, 83) for y in (10, 80)]
M3_BORE = 3.6
LID_POST_OD = 6.4
# Standard CNC Kitchen M3 x 5.7 inserts (4.6 mm knurl OD). Straight
# pilots enter from above. Tune the bore with the fit test if needed.
INSERT_BORE = 4.0
POST_OD = 8.4
POST_DEPTH = 8.0
TAB_HEIGHT = 8.0
TAB_DEPTH = 6.8
FIT = 0.6  # clearance on each edge of the carrier
FLOOR = 2.8
PCB_Z = 9
PCB_TOP = PCB_Z + 1.6
SEAM = 18.4
HEADER_HEIGHT = 11.8  # Molex 171971, from the component face of the PCB
DECK = PCB_TOP + HEADER_HEIGHT
# The ceiling is the first 0.20 mm boundary above the bare SC1632 debug socket.
HOOD, ROOF = 27.8, 2.0
DEPTH = 0.6  # three layers of recessed lettering at 0.20 mm
# R9/R10 Molex SL offsets from the pin row. The unrotated latch points down
# the board (+Y in the PCB drawing). The right bank is rotated 180 degrees.
SL_BODY_GAP = 0.40
SL_LATCH_GAP = 0.65  # extra room for the mating housing's release tab
SL_CORNER = 0.35
SL_BANK_X = 7.84
SL_CENTER_ROWS = (65.8, 77.0)
SL_HALF_WIDTH = 10.08 / 2 + SL_BODY_GAP
SL_HALF_DEPTH = 5.10 / 2 + SL_BODY_GAP
# Pico heartbeat, BOOTSEL, carrier slot and RGB indicators
PORTS = [(29.3, 5.3, 4), (31.5, 12.5, 9), (21.5, 24.8, 7), (40.8, 55.35, 6.6)]


def pos(x, y, z):
    return (x, PCB_H - y, z)


def box(x0, y0, x1, y1, z0, z1, radius=0):
    obj = cq.Workplane("XY", origin=pos((x0+x1)/2, (y0+y1)/2, z0)).box(
        x1-x0, y1-y0, z1-z0, centered=(True, True, False)
    )
    return obj.edges("|Z").fillet(radius) if radius else obj


def post(x, y, diameter, z0, z1):
    return cq.Workplane("XY", origin=pos(x, y, z0)).circle(diameter/2).extrude(z1-z0)


def base_shell():
    outside = box(-5, -3, 75, 93, 0, SEAM, 5)
    inside = box(-FIT, -FIT, PCB_W+FIT, PCB_H+FIT, FLOOR, SEAM+1, 3+FIT)
    return outside.cut(inside)


def add_tab(part, x, y, end):
    ear = box(min(x, end), y-6, max(x, end), y+6, 0, TAB_HEIGHT)
    ear = ear.union(post(x, y, 12, 0, TAB_HEIGHT))
    # Panel screws enter from below. Leave a shoulder under the insert.
    part = part.union(ear).cut(post(x, y, M3_BORE, -1, TAB_HEIGHT+1))
    return part.cut(post(x, y, INSERT_BORE, TAB_HEIGHT-TAB_DEPTH, TAB_HEIGHT+1))


def add_standoff(part, x, y):
    # The 20 mm lid screw projects 6.6 mm into the post. Leave space
    # under the screw tip for displaced plastic.
    part = part.union(post(x, y, POST_OD, FLOOR-0.2, PCB_Z))
    return part.cut(post(x, y, INSERT_BORE, PCB_Z-POST_DEPTH, PCB_Z+1))


def make_sample():
    # One blind post and one through tab with the production stack heights.
    sample = add_tab(box(0, 0, 12, 12, 0, FLOOR), 18, 6, 11)
    sample = sample.faces("<Z").edges().chamfer(0.4)
    return add_standoff(sample, 6, 6)


def make_base():
    base = base_shell()
    for x, y in TABS:
        base = add_tab(base, x, y, -4 if x < 0 else 74)
    # Ease the outside corners of the ear roots and the bed-facing rim.
    for x, y in TABS:
        for edge_y in (y-6, y+6):
            pt = pos(-5 if x < 0 else 75, edge_y, TAB_HEIGHT/2)
            base = base.edges(cq.selectors.NearestToPointSelector(pt)).fillet(1.6)
    base = base.faces("<Z").edges().chamfer(0.4)
    for x, y in HOLES:
        base = add_standoff(base, x, y)
    # Carry insertion loads at the long edges, clear of the solder tails.
    for x in (0.5, 67.3):
        base = base.union(box(x, 6, x+2.2, 84, FLOOR-0.2, PCB_Z, 0.9))
    return base


def deck_legends():
    # Numbered buttons use the PCB's Bxx labels. T denotes the trigger.
    for i in range(10):
        yield f"{i:02}", -1.0, 8 + 8.2*i, 3.6
        yield "T" if i == 0 else str(23-i), PCB_W + 1.0, 8 + 8.2*i, 3.6
    yield "13", 24, 86.6, 3.6
    yield "SLOT", 33.14, 86.6, 3.6
    yield "RGB", 44, 86.6, 3.6


def hood_legends():
    for i, x in enumerate((21.3, 33.14, 47.1)):
        yield str(i+10), x, 57.45, 3.6
    yield "RUN", 37.4, 5.3, 3.6
    yield "BOOT", 42, 12.5, 3.6
    yield "SLOT", 31.5, 24.8, 3.6
    yield "RGB", 30.5, 53.4, 3.6
    yield "BUTTON", 35, 34, 5.6
    yield "BOARD", 35, 40, 5.6


def pin_marks():
    # USB up. X is the leftmost pad of each bottom header in the R9/R10 PCB
    # coordinates, measured from the left edge. The side banks face each other.
    groups = (
        (5.30, "-+."),    # 00-09
        (18.40, "-+."),   # 13
        (30.60, "-+."),   # SLOT
        (42.80, ".+-x"),  # RGB: data, 5 V, ground, unused
        (59.62, ".+-"),   # 14-22 and T
    )
    for start_x, marks in groups:
        for pin, mark in enumerate(marks):
            center = pos(start_x + 2.54 * pin, 90.05, DECK - DEPTH)
            # Draw the marks explicitly to keep strokes printable at 2.54 mm pitch.
            plane = cq.Workplane("XY")
            if mark == ".":
                shape = plane.circle(0.72).extrude(DEPTH)
            else:
                shape = plane.rect(1.92, 0.8).extrude(DEPTH)
                if mark in "+x":
                    shape = shape.union(plane.rect(0.8, 1.92).extrude(DEPTH))
                if mark == "x":
                    shape = shape.rotate((0, 0, 0), (0, 0, 1), 45)
            yield shape.translate(center).val()


def make_legends():
    font = Path(matplotlib.get_data_path()) / "fonts/ttf/DejaVuSans-Bold.ttf"
    glyphs = list(pin_marks())
    for face_z, labels in ((DECK, deck_legends()),
                           (HOOD, hood_legends())):
        for text, x, y, size in labels:
            word = cq.Compound.makeText(text, size, DEPTH,
                                        fontPath=str(font), kind="bold")
            center = cq.Vector(*pos(x, y, face_z - DEPTH/2))
            glyphs.extend(word.translate(center - word.BoundingBox().center).Solids())
    return cq.Compound.makeCompound(glyphs)


def pico_cover(top, inner=False):
    # The neck clears both front screw heads. The shoulders flare out
    # to cover D1 and D2 and leave a flat ledge beside each harness bank.
    if inner:
        neck, side, front, turn, back, radius = 23.6, 18, -FIT, 9.2, 58.2, 1.2
    else:
        neck, side, front, turn, back, radius = 21.6, 16, -3, 8.4, 60.2, 3.2
    left = [(neck, front), (neck, turn), (side, turn+neck-side), (side, back)]
    outline = left + [(PCB_W-x, y) for x, y in reversed(left)]
    # Overlap the upper 2.2 mm of the deck and cut through the seam below.
    z = SEAM-0.2 if inner else DECK-2.2
    section = cq.Workplane("XY", origin=(0, 0, z))
    cover = section.polyline([(x, PCB_H-y) for x, y in outline]).close().extrude(top-z)
    return cover.edges("|Z").fillet(radius)


def snug_windows():
    """Three continuous openings in PCB coordinates, including latch reliefs."""
    half_width, half_depth = SL_HALF_WIDTH, SL_HALF_DEPTH
    half_latch = 7.62 / 2 + SL_LATCH_GAP
    latch_end = 4.05 + SL_LATCH_GAP

    # First and last pin rows of J1-J10. Rotating the entire outline
    # about the bank centers puts the J24 latch at the USB end on the right.
    x = SL_BANK_X
    first, last = 8.0, 81.8
    left = [
        (x-half_width, first-half_depth), (x+half_width, first-half_depth),
        (x+half_width, last+half_depth), (x+half_latch, last+half_depth),
        (x+half_latch, last+latch_end), (x-half_latch, last+latch_end),
        (x-half_latch, last+half_depth), (x-half_width, last+half_depth),
    ]
    yield left
    yield [(PCB_W-x, first+last-y) for x, y in left]

    # Keep the center open between rows. Only J26 extends one additional
    # pin pitch to the right of J13. Its latch shifts by half that pitch.
    first, last = SL_CENTER_ROWS
    a, b, c = 20.94, 33.14, 45.34
    step = last-half_depth
    bottom = last+half_depth
    center = [
        (a-half_width, first-half_depth), (c+half_width, first-half_depth),
        (c+half_width, step), (c+half_width+2.54, step),
        (c+half_width+2.54, bottom),
    ]
    for x in (c+1.27, b, a):
        center.extend([
            (x+half_latch, bottom), (x+half_latch, last+latch_end),
            (x-half_latch, last+latch_end), (x-half_latch, bottom),
        ])
    center.append((a-half_width, bottom))
    yield center


def braced_post(x, y):
    """Carry the wall beside the center ports into the full rear screw boss."""
    radius = LID_POST_OD / 2
    bank_edge = SL_BANK_X + SL_HALF_WIDTH
    left, right = ((bank_edge, x+radius) if x < PCB_W/2
                   else (x-radius, PCB_W-bank_edge))
    front = SL_CENTER_ROWS[0] - SL_HALF_DEPTH + SL_CORNER
    # The through-cut for the center ports trims the inner edge to the
    # exact latch and RGB profiles. Round both outside corners at the back.
    wall = box(left, front, right, y+radius, PCB_TOP, SEAM+0.2)
    return wall.edges("|Z and <Y").fillet(radius)


def cut_windows(lid):
    start = PCB_TOP-1
    for outline in snug_windows():
        path = [(x, PCB_H-y) for x, y in outline]
        tool = cq.Workplane("XY", origin=(0, 0, start))
        tool = tool.polyline(path).close().extrude(DECK+1-start)
        lid = lid.cut(tool.edges("|Z").fillet(SL_CORNER))
    return lid


def make_port_gauge():
    """Flat six-layer fit check. The round notch marks the USB end on the left."""
    z = SEAM
    plate = box(-5, -3, 75, 93, z, z+1.2, 5)
    plate = plate.cut(box(23, -1.6, 47, 54, z-1, z+2, 1))
    plate = plate.cut(post(8, -3, 5, z-1, z+2))
    for x, y in HOLES:
        plate = plate.cut(post(x, y, M3_BORE, z-1, z+2))
    return cut_windows(plate).translate((0, 0, -z))


def make_lid():
    ceiling = HOOD - ROOF
    # One support plane at the base seam, with the two rear posts tied to the walls.
    lid = box(-5, -3, 75, 93, SEAM, DECK, 5)
    lid = lid.faces(">Z").edges().chamfer(0.6)
    cover = pico_cover(HOOD).faces(">Z").edges().chamfer(0.9)
    lid = lid.union(cover).cut(pico_cover(ceiling, inner=True))
    # Set the roof edge 1.3 mm behind the socket face to clear the plug.
    lid = lid.cut(box(25, -5, 45, 0.5, SEAM-1, HOOD+1, radius=1))
    for x, y in HOLES:
        if y > SL_CENTER_ROWS[-1]:
            lid = lid.union(braced_post(x, y))
        else:
            lid = lid.union(post(x, y, LID_POST_OD, PCB_TOP, SEAM+0.2))
        lid = lid.cut(post(x, y, M3_BORE, PCB_TOP-1, DECK+1))
    lid = cut_windows(lid)
    for x, y, diameter in PORTS:
        lid = lid.cut(post(x, y, diameter, SEAM-1, HOOD+1))
    for i in range(-3, 4):
        slit = cq.Workplane("XY", origin=pos(35+4*i, 47, ceiling-1))
        lid = lid.cut(slit.slot2D(6.4, 1.8, angle=60).extrude(ROOF+2))
    return lid


def write_stl(part, name):
    path = OUT / f"{name}.stl"
    part.val().exportStl(str(path), tolerance=0.02, angularTolerance=0.12)
    # Snap floating-point noise at the origin to zero. Otherwise some
    # slicers report repaired edges at the build plate after the lid flip.
    triangles = np.memmap(path, offset=84, mode="r+", dtype=[
        ("normal", "<f4", 3), ("v", "<f4", (3, 3)), ("attr", "<u2")
    ])
    vertices = triangles["v"]
    vertices[np.abs(vertices) < 1e-6] = 0.0
    triangles.flush()


def build():
    base = make_base()
    blank = make_lid()
    legends = make_legends()
    lid = blank.cut(legends)
    for part in (base, lid):
        assert len(part.solids().vals()) == 1 and part.val().isValid()
    assert all(s.isValid() and s.Volume() > 0 for s in legends.Solids())
    # All glyphs must be completely inside the uncut lid, clear of bevels and ports.
    error = abs(blank.val().Volume() - lid.val().Volume() - legends.Volume())
    assert error < 0.001, f"Legend volume mismatch: {error} mm^3"

    write_stl(make_sample(), "Insert-fit-test")
    write_stl(make_port_gauge(), "Port-fit-check")
    write_stl(base, "Base")
    offset = (0, 0, -PCB_TOP)
    # Use a common origin to keep the flush inlays at their installed heights.
    write_stl(lid.translate(offset), "Lid-body")
    write_stl(cq.Workplane(obj=legends).translate(offset), "Lid-labels")

    assembly = cq.Assembly(name="Pico 2 SL3")
    assembly.add(base, name="Base", color=cq.Color(0.12, 0.19, 0.24))
    assembly.add(lid, name="Lid-body", color=cq.Color(1.0, 0.39, 0.09))
    assembly.add(legends, name="Lid-labels", color=cq.Color(0.09, 0.17, 0.27))
    assembly.export(str(OUT / "Pico2-SL3.step"))


if __name__ == "__main__":
    build()
