# Pico 2 SL3 R9/R10 enclosure for one toolhead

Open [SL3-Lid-CORE-One.3mf](SL3-Lid-CORE-One.3mf) **as a project** in
PrusaSlicer 3 for a standard CORE One or One+ with a 0.4 mm HF nozzle.
For another printer, use [Lid.stl](Lid.stl) with your own printer profile.
The lid is one solid. All legends and pin marks are recessed by 0.60 mm
and can be paint-filled after printing.

![Assembled enclosure from both ends with recessed labels and simplified electronics](Enclosure.png)

## Print the lid

Use one PLA spool for the lid and supports. Print upright, lettering up,
with the four posts and rear walls on the bed. The support settings below
leave a gap for the PLA to release.

| Setting | Value |
| --- | --- |
| First layer and model layers | 0.20 mm, fixed |
| Shell and infill | Four perimeters, five top and bottom layers, 20% infill |
| Brim | 3 mm outside |
| Supports | Snug, build plate only, 50° threshold, no sheath |
| Support interface | Three top layers, 0.20 mm spacing, 0.20 mm top contact distance |
| Support clearance in XY | 80% of external perimeter width |

PrusaSlicer 3.0.0-beta1 estimated **1 h 30 min and 34.4 g** with no tool
changes. There are 86 model layers. The slicer also inserts support-only
passes between some model layers. The last interface passes are at 7.6
and 15.0 mm, below the deck and Pico roof respectively.

![Joined rear walls and PLA supports at 7.6 mm in the slice preview](Rear-posts-slice.png)

## Base and fit tests

Keep the existing heat-set base if you have one. Use **four M3 × 20 mm**
lid screws. Older M3 × 30 mm screws will bottom out. The lid project
contains only the lid. Print these parts separately at 100% scale.

| Part | How to print |
| --- | --- |
| [Base](Base.stl) | Flat panel face down, tabs on the bed, no supports |
| [Optional insert test](Insert-fit-test.stl) | Use the same material and settings as the base. Test both insert pockets. |
| [Optional port gauge](Port-fit-check.stl) | Six 0.20 mm layers, flat on the bed, no supports |

For the base, start with a 0.4 mm nozzle, 0.20 mm layers, four perimeters,
five top and bottom layers and 20% infill. The flat bottom sits on a panel
or adhesive pad. You can remove the lid without disturbing the panel mounts.

To use the port gauge, disconnect the board. Put USB at the top and
orient the round notch at the upper left. Align the
four holes, lower the gauge over all headers by hand and check the plugs
at 09, T and RGB. The gauge checks the openings in plan view only.

## Read the pin marks

Look down at the lid with **USB at the top**. The symbols along the bottom
edge line up with the pins on 2.54 mm centers. Each outer group applies to
its entire side. Read each connector from left to right.

| Connector | Marks | Pin functions, left to right |
| --- | --- | --- |
| Left bank 00–09, center 10–13 and SLOT | **− + ●** | Return, 3.3 V, signal |
| Right bank 14–22 and T | **● + −** | Signal, 3.3 V, return |
| Four-pin RGB only | **● + − ×** | Data, 5 V, ground, unused |

The four marks below RGB apply only to that lower socket. **12** above
it follows the three-pin center order. See the [pinout table](connector-pinout.csv)
for trigger, SLOT and RGB connections.

## Hardware

| Location | Quantity | Hardware |
| --- | --- | --- |
| Base posts and mounting tabs | 8 | Standard CNC Kitchen M3 × 5.7 mm heat-set inserts, Ø4.6 mm outside |
| Lid through PCB | 4 | M3 × 20 mm button-head screws, measured under the head |
| Panel through tabs | 4 | M3 machine screws with 8 mm projecting above the panel |

Allow two extra inserts for the fit test. Use the same material and
print settings as the base. The standard inserts fit straight Ø4.0 mm
pilot holes per [CNC Kitchen's dimension chart](https://cnckitchen.com/s/CNCKitchen_Heat-Set-Insert-Dimensions-and-Design-Guidelines.pdf).
The larger M3 VORON inserts require different holes. If necessary, tune
`INSERT_BORE` in [case.py](case.py) using the test piece. Check that
both inserts seat squarely and that the threads remain clear after cooling.

For the panel screws, add 8 mm to the combined thickness of the panel
and any washer. For example, use M3 × 12 mm for a 4 mm panel without
washers. Each 20 mm lid screw reaches 6.6 mm into its post, leaving
1.4 mm at the bottom.

## Assemble

1. With the PCB and lid removed, install all eight inserts **from above**.
   Follow [CNC Kitchen's heat-setting instructions](https://cnckitchen.com/blog/tips-and-tricks-for-heat-set-inserts).
   Use a slim tip for the inner posts. A Ø9 mm shaft clears the wall
   for the last 9.4 mm of reach. Finish each insert flush with the
   plastic. Let the brass cool and check that the PCB seats are flat.
2. Lower the assembled board onto the standoffs. Put the Pico's Micro-USB
   port at either short end of the symmetric base. Check that the board
   rests flat and no solder tails touch the floor or side rails.
3. Align the lid's USB opening with the Pico. Start all four M3 screws
   through the lid and PCB into the inserts. Tighten by hand in a diagonal sequence
   until snug. Stop if the PCB bows or the case resists closing.
4. Plug in the harnesses. **00–22** match B00–B22, **T** is J24,
   **SLOT** beside 13 is J25, and **RGB** beside J25 is the four-pin J26.
   The upper **SLOT** and **RGB** openings show D1 and D2 from above.
   **RUN** shows the heartbeat. Reach BOOTSEL through **BOOT** with a
   blunt plastic tool. If a latch is difficult to reach, release it with
   a plastic tool or lift the lid before removing that plug.
5. Print [the template](Mounting-guide.pdf) at actual size. Check the
   50 mm bar and compare the base to the template before marking the panel.
   Drill four Ø3.6 mm clearance holes in the panel. Drive the panel screws
   upward into the tab inserts. Page 3 shows both screw directions.

## Fit and dimensions

The R10 stagger changes the SL drill positions. R9 and R10 have the same
housing centers and mounting holes. The centered USB relief is 20 mm wide
and opens through the roof. The roof starts 1.3 mm behind the socket face.
The deck has a single flat underside. The braces on both sides of the
center opening join the rear posts and reach the PCB.

| Feature | Nominal size in mm |
| --- | --- |
| Case body | 80 × 96, height 22.4 around the ports and 27.8 at the Pico cover |
| Footprint including tabs | 108 × 96 |
| Panel mounts | Four 8 mm thick tabs on 96 × 70 centers, Ø3.6 screw entry underneath |
| Insert pilots | Ø4.0 × 8 deep in the Ø8.4 posts, Ø4.0 × 6.8 deep in the tabs |
| PCB | 70 × 90 × 1.6, R3 corners, 0.6 edge clearance per side |
| PCB mounts | 34 × 81 center spacing, Ø3.2 PCB holes, Ø3.6 lid clearance holes |
| Heights above panel | Floor 2.8, PCB underside 9, PCB top 10.6, deck underside 18.4, Pico roof underside 25.8 |

With USB at the top, the left and center latches point down and the right latches
point up. Each side opening measures 10.88 × 81.45 mm overall. The center
opening measures 37.82 × 18.85 mm and steps out around the fourth RGB pin.
The minimum nominal clearance is 0.40 mm at the housing and 0.65 mm
at the header latch.

With the [SC1632 Pico 2](https://pip.raspberrypi.com/categories/1264-raspberry-pi-pico-2-h)
on 8.5 mm sockets, the nominal gap over the unplugged debug header is
0.13 mm. The opening dimensions use the [Molex SL drawing](https://www.molex.com/content/dam/molex/molex-dot-com/products/automated/en-us/salesdrawingpdf/171/171971/1719710008_sd.pdf).
Remove all support and brim remnants from the posts, braces and rim.
Dry-fit the lid and USB plug before tightening. Check that the board sits
flat and that the plug latches are accessible.

## Rebuild

[Pico2-SL3.step](Pico2-SL3.step) shows the parts in their assembled positions.
Edit [case.py](case.py) and run these commands in this folder with Python 3.12.

```powershell
python -m pip install cadquery==2.8.0 matplotlib
python case.py
```

The script replaces the local STEP and STL files. The 3MF, illustrations,
pinout and mounting guide are static. After editing the geometry, reload
the new lid STL in PrusaSlicer and check the slice before saving the project.
