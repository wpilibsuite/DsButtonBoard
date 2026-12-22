# Pico 2 SL3 R9/R10 enclosure for multiple toolheads

Open [SL3-Lid-INDX.3mf](SL3-Lid-INDX.3mf) **as a project** in PrusaSlicer 3.
The lid uses 0.60 mm deep, flush inlays. Print it upright with the posts
and rear walls on the bed and the lettering facing up.

**Leave Print Goals off for this project.** The file already contains the
support settings from **Breakaway interface supports**. Enabling that goal
in PrusaSlicer 3.0.0-beta1 forced the entire model onto tool 1 in the
comparison slice, including the lettering assigned to tool 3.

| Tool | Filament | What it prints |
| --- | --- | --- |
| 1 | PLA | Lid, brim, supports and a dense layer directly beneath the PETG |
| 2 | PETG | Two breakaway contact layers at each supported height |
| 3 | Contrasting PLA | Flush letters, numbers and pin symbols |
| 4 | Unused | No toolpaths |

![Top and underside of the two-color lid](Lid-preview.png)

The orange, pink and blue colors identify the tools in PrusaSlicer. Choose
two high-contrast PLA spools and check the loaded materials, nozzle sizes
and sheet before printing. The project uses the CORE One INDX 4T with four
0.4 mm HF nozzles, a satin sheet and Prusament profiles.

## Print the lid

![At Z 7.8 mm the orange walls continue into the screw posts. Pink PETG surrounds each joint.](Rear-posts-slice.png)

| Supported surface | Dense PLA at Z | PETG contact layers at Z |
| --- | --- | --- |
| Flat deck | 7.4 mm | 7.6 and 7.8 mm |
| Pico roof | 14.8 mm | 15.0 and 15.2 mm |

PrusaSlicer estimated 1 h 41 min and 35.1 g with 11 tool changes.
All 86 layers are 0.20 mm, including the first.

## Recreate the setup from STLs

1. Select [Lid-body.stl](Lid-body.stl) and [Lid-labels.stl](Lid-labels.stl)
   together and load them as **one object with multiple parts**. Keep the
   shared coordinates and 100% scale. Placing the lettering separately on
   the bed would move it out of the pockets.
2. Expand the object in the parts list. Assign the body to tool 1 and the
   labels to tool 3. Enable **Interface shells**. Start with 0.20 mm Balanced,
   0.20 mm first layer, four perimeters, five top and bottom layers, 20%
   infill and a 3 mm outer brim. Set **Bed temperature by extruder** to 1.
3. Set **Soluble material** (`filament_soluble`) on **tool 2 only** in
   this project. This is the flag Prusa's breakaway goal uses to generate
   the dense PLA foundation. PETG still peels off mechanically. Keep the
   filament type and temperature profile set to PETG.
4. Set the support extruder to 1 and interface extruder to 2. Use snug
   supports everywhere, a 50° threshold, 0.18 mm XY separation, no sheath
   and synchronized layers. Set three top and two bottom interface layers,
   a rectilinear interface, 0 mm interface spacing and 0 mm top and bottom
   contact distances. The zero gap is specific to this material pairing.
5. Use 96 mm/s for support and 48 mm/s for the interface. Limit the model
   printed over the interface to 40 mm/s and 500 mm/s². These values come
   from the installed 0.20 mm Balanced profile and its Breakaway interface
   supports goal. Recheck the preview after changing presets.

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
pinout and mounting guide are static. After editing the geometry, load
both lid STLs together and recheck the tool assignments before saving.
