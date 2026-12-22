# R10 carrier inspection and bench checks

Use one assembly to check the design before fitting a whole batch. These
are checks to perform on hardware. The limits and estimates below are
design values. Record actual results with the Pico model, firmware build,
USB host, cable, harness lengths and attached loads.

## Before power

1. Compare the assembly with the [top view](DS-Button-Board-Pico2-SL3-Top.png)
   and [B3 placement notes](assembly/JLCPCB-placement-notes.txt) with USB at the top.
   D2's chamfer belongs at upper left (GND), with +5 V at lower right.
   D1's cathode goes right. Q1 and U2–U5 have pin 1 at upper left.
   Check that both sockets sit straight over all 20 holes. The alternating
   hole offsets on J1–J26 are intentional. Check that each SL housing
   sits flat and that all pins are soldered.
2. With the Pico and cables removed, inspect for bridges. Check for
   shorts between VBUS, 3.3 V and ground and check harness continuity
   against the [circuit numbers](../shared/connector-pinout.csv).
   J15–J24 face the opposite way from J1–J14. Fit the Pico with its
   Micro-USB connector at **USB END**.
3. Label the four-pin cable **J26 · 1 DATA · 2 +5 V · 3 GND · 4 NC**.
   The rear pin legend applies only to J1–J25. Use pins 1 and 3 for
   passive switches on J1–J23 and leave pin 2 empty. Disconnect USB
   before rewiring. Never feed external power into the carrier outputs.

## Functional checks

- In the default build, exercise B00–B22 individually and in combination.
  Verify one press and one release per actuation, including rapid taps
  with the longest harness. Check for spurious events while changing RGB.
- Assign slot 2, a different slot and unassigned. D1 and J25 should agree.
  Send red, green, blue, white and off. If only the remote pixel flickers,
  measure supply and data relative to ground at the far end of J26.
  Check the [U3 buffer](https://www.ti.com/lit/ds/symlink/sn74ahct1g125.pdf)
  supply under load against its 4.5–5.5 V operating range.
- Pause interrupt polling for one second and tap a button during the gap.
  Check the first two input reports for a delayed press. Repeat under USB
  suspend with VBUS present. All indicators should go dark. Release one
  held switch and hold another before resume. The first state report
  should show only the new hold. Slot and color should return on resume
  and clear after a bus reset. Test both paths.
- For a USB trace, HID GET_REPORT on interface 0 with `wValue=0x0101`
  should give live state and `0x0102` should give capabilities. Request
  64 bytes and check the leading ID. Send the SINPUT capabilities command
  separately and verify one interrupt reply even with a control read pending.
- Check axis 4 with J24 open, then at 0, 25, 50, 75 and 100% of travel.
  Verify a steady release, monotonic travel and repeatability. For a 10 kΩ
  linear pot, the midpoint sees 2.5 kΩ plus R1's 100 Ω. With the
  [RP2350 pull-down range](https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf#page=1338)
  of 36–113 kΩ, the estimated wiper signal at the ADC is
  `0.5 × Rpd / (Rpd + 2.6 kΩ)`, or **46.6–48.9%** of the rail before
  ADC and pot tolerances. Try [three-point calibration](../../README.md#stock-analog-trigger)
  if the error matters. Check the quarter points again afterward.

## Optional USB power measurements

Measure current at USB VBUS with a data-capable fixture that resolves
sub-milliamp changes. Keep VBUS present during suspend. Confirm the bus
state with a USB trace or a host that can force suspend. Closing Driver
Station can stop polling while the bus stays active. Remove debug probes
and other possible power sources during measurements.

| USB state | Total VBUS current to check | Test condition |
| --- | --- | --- |
| Attached, unconfigured | [100 mA](https://www.microchip.com/content/dam/mchp/documents/MPU32/ApplicationNotes/ApplicationNotes/doc6487.pdf#page=22) | Capture startup before the host selects a configuration. Check attach inrush separately. |
| Configured, active | [350 mA declared](../../src/firmware.rs) | Set both pixels to white, light the slot indicators and exercise the intended loads together. |
| Suspended | [2.5 mA](https://compliance.usb.org/index.asp?UpdateFile=Electrical) | Suspend from the bright state. Repeat with switches held and with accessories attached. |

Use the same firmware for three measurements in each state. Start with
the Pico 2 alone, then add the empty carrier, then the intended harnesses.
If the module alone exceeds the suspend allowance, investigate MCU clocks
and USB wake support first. Raspberry Pi's [low-power figures](https://datasheets.raspberrypi.com/pico/pico-2-datasheet.pdf#page=14)
use a powered-down USB PHY. They cannot predict current during a resumable
USB session. The firmware stops periodic scans and blanks the LEDs during
suspend. The USB controller stays available for resume.

The [schematic](DS-Button-Board-Pico2-SL3-Schematic.pdf) explains why
accessories matter even when the LEDs are dark.

- U4's enable is tied to VBUS. It supplies U3 and J26. Use one remote
  5 V pixel rated at most 60 mA. U2 and onboard D2 run directly from VBUS.
- U5's enable is tied to 3.3 V. Its output supplies pin 2 on J1–J25
  with an 80 mA **combined** budget. A 10 kΩ pot alone draws about
  0.33 mA on this rail. A powered accessory can draw much more.
- Both switches limit fault current. R8 and R9 are 220 kΩ, giving
  roughly 123 mA nominal per [TPS2553](https://www.ti.com/lit/ds/symlink/tps2553.pdf#page=16).
  Neither enable nor fault signal reaches the Pico. Check total current
  at USB since the Pico converts 5 V to 3.3 V.
