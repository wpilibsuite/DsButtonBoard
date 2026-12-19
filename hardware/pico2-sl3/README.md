# Pico 2 SL3 carrier

**Pico 2 R9 · Assembly B3**

This board accepts a removable, non-wireless Raspberry Pi Pico 2 with
factory headers (SC1632). Fit the module into J27 and J28 with its
Micro-USB port facing **USB END**. The assembler installs the sockets.
The module itself is supplied separately.

![Top view of the Pico 2 R9 carrier](DS-Button-Board-Pico2-SL3-Top.png)

See the [shared wiring guide](../shared/README.md) for pinouts, harness
parts, and enclosure dimensions.

## Design and ordering

Open the [KiCad 10 project](DS-Button-Board-Pico2-SL3.kicad_pro). Keep
the local symbol and footprint libraries alongside it. If this is a fresh
KiCad install, enable the standard footprint libraries when prompted.

| File | Use |
| --- | --- |
| [Gerber ZIP](fabrication/DS-Button-Board-Pico2-SL3-R9-Gerbers.zip) | Two-layer, nominal 1.6 mm FR-4 |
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

## Flash and test

Before applying power to a new assembly, use the
[R9 inspection and bench checks](bring-up.md).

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
