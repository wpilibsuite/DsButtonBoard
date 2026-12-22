# Pico 2 SL3 carrier

**Pico 2 R10 · Assembly B3**

This board accepts a removable, non-wireless Raspberry Pi Pico 2 with
factory headers (SC1632). Fit the module into J27 and J28 with its
Micro-USB port facing **USB END**. The assembler installs the sockets.
The module itself is supplied separately.

![Top view of the Pico 2 R10 carrier](DS-Button-Board-Pico2-SL3-Top.png)

See the [shared wiring guide](../shared/README.md) for pinouts, harness
parts, and board dimensions. The [R9/R10 enclosure](enclosure/README.md)
comes in two complete versions. Choose [one toolhead with engraved labels](enclosure/singletoolhead/README.md)
or [multiple toolheads with flush inlays](enclosure/multitoolhead/README.md).
Both use the same flat base, four mounting tabs and M3 inserts.

## Design and ordering

Open the [KiCad 10 project](DS-Button-Board-Pico2-SL3.kicad_pro). Keep
the local symbol and footprint libraries alongside it. If this is a fresh
KiCad install, enable the standard footprint libraries when prompted.

| File | Use |
| --- | --- |
| [R10 Gerber ZIP](fabrication/DS-Button-Board-Pico2-SL3-R10-Gerbers.zip) | Two-layer, nominal 1.6 mm FR-4, staggered SL holes |
| [JLCPCB BOM](assembly/jlcpcb-quote-bom.csv) and [CPL](assembly/jlcpcb-cpl.csv) | Matching top-side assembly imports |
| [Placement notes](assembly/JLCPCB-placement-notes.txt) | D2 rotation, socket alignment, and component polarity |
| [Full parts BOM](assembly/pcb-bom.csv) | Purchasing reference, not a JLCPCB upload |
| [Schematic PDF](DS-Button-Board-Pico2-SL3-Schematic.pdf) | Read-only schematic |

Choose top-side Economic assembly at JLCPCB. Have the assembler fit
J27 and J28, HCTL 1×20 female sockets (JLCPCB `C2897383`). Each socket
body should follow its own plated-hole row. J1–J26 are excluded from
the assembly uploads. Hand-fit the Molex SL headers afterward. D1 is
the Basic green LED `C2297`. Verify the JLCPCB preview against the
placement notes, including D2's B3 placement angle.

## Staggered SL holes

R10 uses the [local DSSL footprints](DSSL.pretty/) on J1–J26. The holes
alternate 0.127 mm (0.005 in) to either side of the nominal row to hold
the headers during hand soldering. Pin 1 shifts away from the latch.
The stagger follows the part rotation, including the reversed right bank.
The 2.54 mm pitch along the row, housing positions, pin numbers, case
openings and straight Pico sockets J27–J28 are unchanged.

The pattern comes from Pete Lewis’s [Sneaky Footprints](https://web.archive.org/web/20230609211905/https://www.sparkfun.com/tutorials/114)
and SparkFun’s [three-pin](https://github.com/sparkfun/SparkFun-Eagle-Libraries/blob/main/SparkFun-Connectors.lbr#L2360-L2388)
and [four-pin](https://github.com/sparkfun/SparkFun-Eagle-Libraries/blob/main/SparkFun-Connectors.lbr#L2832-L2858)
Molex LOCK footprints. Those use 1.016 mm drills. R10 retains the SL
footprint’s 1.74 mm pads and 1.09 mm drills. The [Molex drawing](https://www.molex.com/content/dam/molex/molex-dot-com/products/automated/en-us/salesdrawingpdf/171/171971/1719710008_sd.pdf)
specifies 0.65 mm square pins and a straight row of 1.09 ± 0.08 mm holes.
The stagger is a custom change. Retention depends on the actual plated holes
and pins. Test one three-pin and one four-pin part before fitting a batch.
Both should seat flat without forcing. Solder every pin.

The two DSSL footprints adapt the KiCad library team's
[Connector_Molex footprints](https://gitlab.com/kicad/libraries/kicad-footprints/-/tree/master/Connector_Molex.pretty)
with staggered pads and updated names and descriptions. They retain the
[KiCad library license](licenses/KiCad-library-license.md).

## Flash and test

Before applying power to a new assembly, use the
[R10 inspection and bench checks](bring-up.md).

1. [Build `pico-controller-pico2.uf2`](../../README.md#build-from-source)
   or download the [Pico 2 CI artifact](../../README.md#continuous-integration).
2. Hold **BOOTSEL** on the Pico 2 while plugging in a USB data cable.
3. Release the button when the `RP2350` drive appears. Copy the UF2 to
   the drive. The Pico 2 reboots automatically.
4. Follow the [Driver Station checks](../../README.md#install-or-update-over-usb).
   The Pico's LED is the heartbeat. Green D1 and an optional J25 LED
   should light together in the configured slot. Send a joystick color
   and check that D2 and the optional J26 pixel match.

See [licenses](licenses/) for bundled notices.
