# FIRST Driver Station Button Board

Build a USB button board for the FIRST Driver Station. Wire switches directly
to a Raspberry Pi Pico (RP2040) or Pico 2 (RP2350), or use the
[Pico 2 SL3 carrier](#pico-2-sl3-carrier) for pluggable Molex SL harnesses.

The firmware presents a SINPUT controller named `Button Board` with 23
active-low digital inputs and one analog trigger. Dedicated LEDs show the
Driver Station slot assignment and joystick color. The Pico's own LED shows
the firmware heartbeat.

[Build and customize a UF2](#build-from-source) to use a different slot, change
the controls, or add analog inputs.

## Install or update over USB

You can install the firmware or update an existing board with a board-specific
UF2 file, a USB data cable, and access to **BOOTSEL**.

| Board | Firmware file | BOOTSEL drive |
| --- | --- | --- |
| Raspberry Pi Pico (RP2040) | `pico-controller-pico1.uf2` | `RPI-RP2` |
| Raspberry Pi Pico 2 (RP2350), including the SL3 carrier | `pico-controller-pico2.uf2` | `RP2350` |

1. [Build the matching UF2](#build-from-source) or download the artifact
   for your board from a [successful CI run](#continuous-integration).
   When a [release](https://github.com/wpilibsuite/DsButtonBoard/releases)
   is available, you can also use its **Assets**.
2. Unplug the board, hold **BOOTSEL**, and reconnect it over USB. Release the
   button when the drive appears.
3. Copy the matching `.uf2` file to the drive. The drive ejects automatically and
   the board reboots. You can repeat these steps to restore an earlier UF2.
   [Raspberry Pi BOOTSEL instructions](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html)
4. Check that the Pico's own LED shows its heartbeat and that `Button Board`
   appears in the Driver Station's joystick view. Press and release each wired
   button and verify the intended input. Assign it to the expected slot (slot 2
   in the standard build) and check that the correct-slot LED lights. Move the
   board to a different slot and check that the LED goes out. If an analog
   trigger is wired, move it through its travel and verify that raw axis 4
   follows it. If the board has an RGB LED, check it when the host sets a
   joystick color.

The release builds use the pin assignments below and expect Driver Station slot 2
(the third slot). For different settings, use the
[source build instructions](#build-from-source). This project targets the
non-wireless Pico and Pico 2, which both have their onboard LED on GP25.

## Pico 2 SL3 carrier

The optional [SL3 carrier](hardware/README.md) is a 70 × 90 mm, two-layer
board. The [R10 ordering guide](hardware/pico2-sl3/README.md#design-and-ordering)
links to the KiCad project, Gerbers, and matching B3 assembly files. Check
the JLCPCB preview against the [placement notes](hardware/pico2-sl3/assembly/JLCPCB-placement-notes.txt),
especially the orientation of RGB LED D2 and the Pico sockets.

The assembler fits the straight Pico sockets (J27 and J28). R10 staggers
the SL holes to help hold the headers during soldering. Hand-solder the Molex SL
headers (J1–J26) and supply a [Pico 2 with factory headers](https://pip.raspberrypi.com/categories/1264-raspberry-pi-pico-2-h)
(`SC1632`). Seat the Pico with its Micro-USB port facing **USB END**.

Unplug USB before wiring. Use the [top view](hardware/pico2-sl3/DS-Button-Board-Pico2-SL3-Top.png)
to find each port. The square pad marks pin 1. J15–J24 face the opposite
way from J1–J14, so use the [Molex circuit numbers](hardware/shared/connector-pinout.csv)
when making cables.

| Carrier port | Wiring | Default joystick behavior |
| --- | --- | --- |
| J1–J23 · B00–B22 | Normally open switch between pins 1 and 3. Leave pin 2 open. | The B label gives the raw button index. J1 is button 0 and J23 is button 22. |
| J24 · TRIGGER | 10 kΩ linear potentiometer across pins 1 and 2, wiper on 3. Leave unplugged if unused. | GP26 reports raw axis 4. |
| J25 · SLOT | Optional bare, low-forward-voltage LED with cathode on 1 and anode on 3. | The external LED and green D1 light in [slot 2](#player-slot-behavior) by default. |
| J26 · 5V RGB | One 5 V WS2812-compatible GRB pixel, 60 mA maximum. Pin 1 is data, 2 is 5 V, 3 is GND, and 4 is unused. | The remote pixel mirrors the joystick color on D2. |

**The pinout printed on the back applies only to the three-pin ports.**
J1–J25 share a protected 3.3 V output on pin 2 with an **80 mA total**
budget. J26 has a separate 5 V output. Do not connect either supply to
external power. See the [wiring and mounting guide](hardware/shared/README.md)
and [harness parts list](hardware/shared/harness-parts.csv).

## Driver Station classification

The standard Pico and Pico 2 builds both appear as joysticks in the FIRST
Driver Station. Set `SUB_PRODUCT` in [src/lib.rs](src/lib.rs) to select the
SINPUT mode for a custom build.

| `SUB_PRODUCT` | Driver Station mode | GP21 |
| --- | --- | --- |
| `0x1F` (default) | Joystick with raw buttons and axes | Raw button 19 |
| `0x00` | Gamepad with mapped controls | D-pad Down |

Both modes support all 23 switches and the analog trigger. With this combination
of controls, SDL runs out of miscellaneous gamepad buttons for the second
touchpad click. Gamepad mode uses D-pad Down for GP21 so it remains usable.

In gamepad mode, holding GP14 (Start) and GP21 (D-pad Down) together can move
the board to slot 2. Turn off **Enable Gamepad Slot Shortcuts** in the Driver
Station settings if you need to hold those switches together without changing slots.

After changing modes, [build the firmware](#build-from-source) and
[flash the new UF2](#install-or-update-over-usb). Check the button and axis
assignments in the Driver Station's Gamepad Tab.

## Pin assignment

The table uses GPIO numbers. In the default joystick mode, the button numbers
are the zero-based raw indices in the Driver Station and WPILib. For example,
read GP2 with `getRawButton(0)` in Java or `GetRawButton(0)` in C++.
Wire each normally open switch between its GPIO and GND. Every switch input
uses an internal pull-up. GP25 connects to the onboard LED and is unavailable
on the headers.

If you wired a board using the earlier pinout, disconnect the old wrong-slot
LED from GP1 and use this table to move the affected button wires and WS2812
data wire before flashing. GP26 now serves as the analog trigger input.

| GPIO | Purpose (joystick mode) | Default SINPUT control | Electrical behavior |
| --- | --- | --- | --- |
| GP0 | Correct-slot LED | Player assignment | Active high when the board is assigned to `CORRECT_PLAYER_SLOT` |
| GP1 | Addressable RGB LED | Joystick RGB | WS2812 data, GRB byte order |
| GP2 | Button 0 | South / A | Active-low input with pull-up |
| GP3 | Button 1 | East / B | Active-low input with pull-up |
| GP4 | Button 2 | West / X | Active-low input with pull-up |
| GP5 | Button 3 | North / Y | Active-low input with pull-up |
| GP6 | Button 4 | Left-stick click | Active-low input with pull-up |
| GP7 | Button 5 | Right-stick click | Active-low input with pull-up |
| GP8 | Button 6 | Left bumper | Active-low input with pull-up |
| GP9 | Button 7 | Right bumper | Active-low input with pull-up |
| GP10 | Button 8 | Left digital trigger | Active-low input with pull-up |
| GP11 | Button 9 | Right digital trigger | Active-low input with pull-up |
| GP12 | Button 10 | Left upper grip / paddle | Active-low input with pull-up |
| GP13 | Button 11 | Right upper grip / paddle | Active-low input with pull-up |
| GP14 | Button 12 | Start | Active-low input with pull-up |
| GP15 | Button 13 | Select / Back | Active-low input with pull-up |
| GP16 | Button 14 | Guide / Home | Active-low input with pull-up |
| GP17 | Button 15 | Share / Capture | Active-low input with pull-up |
| GP18 | Button 16 | Left lower grip / paddle | Active-low input with pull-up |
| GP19 | Button 17 | Right lower grip / paddle | Active-low input with pull-up |
| GP20 | Button 18 | Left touchpad click | Active-low input with pull-up |
| GP21 | Button 19 | Right touchpad click | Active-low input with pull-up |
| GP22 | Button 20 | Power / extra button | Active-low input with pull-up |
| GP25 | Onboard LED | Firmware heartbeat | Active high for 5 seconds, then low for 1 second |
| GP26 | Analog trigger | Left analog trigger / raw axis 4 | 0–3.3 V ADC input with pull-down |
| GP27 | Button 21 | Misc 1 / extra button | Active-low input with pull-up |
| GP28 | Button 22 | Misc 2 / extra button | Active-low input with pull-up |

When wiring directly to a Pico, use a suitable series resistor with the
correct-slot LED. GP0 sources 3.3 V when active. Give the Pico and WS2812 a
common ground. For a 5 V WS2812 supply, use a logic-level shifter or a pixel
whose data input accepts a 3.3 V signal. The SL3 carrier includes the slot
LED resistor and separate 5 V data buffers for D2 and J26. Both Pico builds
wait 350 µs after each RGB write so the pixels can latch the color before
the next update.

### Switch timing and USB sleep

While configured and awake, the firmware scans each switch every 1 ms.
A change takes five consecutive matching samples (about 4 ms). USB reports
still go out every 8 ms. Check short taps with your actual switches. A pulse
that ends between reports can be missed.

USB suspend pauses scanning and the heartbeat, blanks the slot LEDs, and
sends black to both RGB pixels. On resume the firmware reads the switches
again and restores the host's slot and color. A bus reset clears both.
The [SL3 accessory rails stay powered](hardware/pico2-sl3/bring-up.md#optional-usb-power-measurements)
even when the LEDs are dark.

The firmware discards unsent switch samples when polling stops. On Pico 2
and RP2040 B2 or later it also requests cancellation of an old packet in
the USB controller. Early RP2040 B0/B1 chips lack reliable endpoint abort
([RP2040-E2](https://datasheets.raspberrypi.com/rp2040/rp2040-datasheet.pdf)).
On those chips or if an abort times out, one previously queued report can
still reach the host.

### Stock analog trigger

With the board unplugged, connect the outer terminals of a 10 kΩ linear
potentiometer to `3V3(OUT)` (header pin 36) and `AGND` (pin 33). Connect the
wiper to GP26 (pin 31). The ADC reads 0–3.3 V, from released to fully pressed.
You can leave GP26 open if you only need buttons. Its pull-down holds the
trigger at the released end. The stock joystick reports the trigger on raw
axis 4, from about `-1.0` to `+1.0` in robot code.
[Raspberry Pi pinouts](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html#non-wireless-board-layout)

The pull-down also loads the wiper, so mechanical half travel can read
slightly below center. For a specific trigger, record the raw GP26 ADC
codes at release, half travel and full travel. Use [RTT](#optional-swd-debugging)
with `DEFMT_LOG=trace` and look for `GP26 ADC`. Set `TRIGGER_CALIBRATION`
in [src/lib.rs](src/lib.rs) to those three increasing values and rebuild.
The firmware maps each half separately and clamps beyond the endpoints.
The default `[0, 2048, 4095]` passes through every ADC code unchanged.

### Player-slot behavior

`CORRECT_PLAYER_SLOT` defaults to `2`, the third slot in the Driver Station.
Set it to the slot number shown in the Gamepad Tab, such as `0` for slot 0 or
`1` for slot 1, then rebuild and flash the UF2 for your board.
[Source setting](src/lib.rs)

GP0 lights when the Driver Station assigns the board to that slot. It stays
off at startup, while unassigned, and in other slots. Unplugging USB, resetting
the bus, or deconfiguring the device clears the assignment and turns off the
joystick RGB LED until the host sends a new color.

SDL sends the slot number plus one over USB and reserves zero for an
unassigned board. The firmware converts that value to the Driver Station slot
number before checking the setting. If you used a custom value with the older
one-based setting, subtract one when migrating it.

### SINPUT grouping notes

SINPUT groups some button capabilities with related controls. Advertising the
two stick-click buttons also advertises two sticks, whose axes remain centered.
Touchpad clicks also advertise touchpads, but this board sends no contacts.
In joystick mode, SDL may expose an always-centered POV/hat. All switches in
that mode report as buttons.

SDL requires extra buttons in order, starting with `Power`, then `Misc1`,
`Misc2`, and `Misc3`. The firmware derives these capabilities from the button
assignments and rejects gaps at compile time. If you repurpose GP27 alone,
remove GP27 from both boards' GPIO arrays and remove the last assignment
(`Button::Misc2`). GP28 then uses `Misc1` and becomes raw button 21.

### Change a button assignment

The order in `button_assignments` in [src/lib.rs](src/lib.rs) matches the order
of GPIOs in the board's `buttons` array. For example, swap the first two entries,
`Button::South` and `Button::East`, to make GP2 report East (B) and GP3 report
South (A). Rebuild and flash the UF2, then press both switches in the Driver
Station's Gamepad Tab to see the new assignments.

### Analog inputs

GP26, GP27, and GP28 can serve as ADC inputs on both boards. The standard
firmware uses GP26 for the left trigger and GP27 and GP28 for buttons 21 and
22. This example replaces button 22 (`Misc2`) on **GP28** with a potentiometer
on the left stick's X axis. The standard configuration already advertises that
stick.

#### Wire the potentiometer

With the board unplugged, disconnect the switch on GP28. Connect one outer
terminal of a linear potentiometer to `3V3(OUT)` (header pin 36), the other to
`AGND` (pin 33), and the wiper to `GP28` (pin 34). Keep the wiper voltage within
the ADC range of 0 to approximately 3.3 V. The header pins are the same on both
boards. [Raspberry Pi pinouts](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html#non-wireless-board-layout)

#### Make the firmware changes

1. In [src/lib.rs](src/lib.rs), set `BUTTON_INPUT_COUNT` to `22` and remove
   `Button::Misc2` from `button_assignments`. The remaining switches keep their
   raw button indices.
2. In [src/firmware.rs](src/firmware.rs), import `PIN_28` and add a field to
   `BoardPeripherals`.

   ```rust
   pub analog_x_pin: Peri<'static, PIN_28>,
   ```

   In both [Pico](firmware/pico1/src/main.rs) and [Pico 2](firmware/pico2/src/main.rs)
   entry points, remove `peripherals.PIN_28.into()` from `buttons` and add the
   pin to the `BoardPeripherals` initializer.

   ```rust
   analog_x_pin: peripherals.PIN_28,
   ```

3. In `src/firmware.rs`, add another channel to `struct Board<'d>` and
   initialize it in `run`. It uses the ADC driver that already reads GP26.

   ```rust
   // Field in Board<'d>
   analog_x: Channel<'d>,
   ```

   ```rust
   // Field in the Board initializer in run
   analog_x: Channel::new_pin(hardware.analog_x_pin, Pull::None),
   ```

4. In `Board::read_input`, replace the `Some(GamepadInput { ... })` at the end
   with the following. Subtracting the midpoint maps the ADC's `0..=4095` to the
   stick's `-2048..=2047`. A failed read uses the midpoint and leaves X centered.

   ```rust
   let raw = self.adc.blocking_read(&mut self.analog_x).unwrap_or(2_048);
   let x = i16::try_from(raw).unwrap_or(2_048) - 2_048;
   Some(GamepadInput {
       buttons,
       left_stick: sinput_hid::Joystick { x, y: 0 },
       left_trigger,
       ..GamepadInput::default()
   })
   ```

5. [Build](#build-from-source) and [flash](#install-or-update-over-usb) the UF2
   for your board. In the Driver Station's joystick view, turn the potentiometer
   and check that the first axis moves through center.

For a two-axis thumbstick, repeat the pin and button changes for GP27 (button 21,
`Misc1`), update the button count to `21`, and create a second `Channel` on the
same ADC. Center that reading and put it in `left_stick.y`. If the physical
stick centers away from the nominal midpoint, calibrate its center and apply a
small dead zone.

## Project layout

```text
DsButtonBoard/
|-- firmware/
|   |-- pico1/       # RP2040 entry point and memory map
|   `-- pico2/       # RP2350 entry point and memory map
|-- hardware/
|   |-- pico2-sl3/   # KiCad project, fabrication and assembly files
|   `-- shared/      # Connector pinout, harness parts, and mounting dimensions
|-- sinput-hid/      # In-tree, transport-independent SINPUT implementation
|-- xtask/           # Host build task for ELF-to-UF2 conversion
`-- src/
    |-- firmware.rs   # Shared Embassy USB, GPIO, and WS2812 runtime
    |-- firmware/     # RP USB endpoint handling
    |-- input.rs      # Switch debounce and trigger calibration
    |-- hid_output.rs # HID control transfer framing
    `-- lib.rs        # Pin/control assignments and device configuration
```

All packages are members of one Cargo workspace. The firmware uses Embassy for
the async runtime, USB, GPIO, and PIO, `flip-link` for stack-overflow protection,
and `defmt` over RTT for logs and panic diagnostics. The in-tree `sinput-hid`
crate is maintained with the firmware.

## Build from source

Choose any [customizations](#custom-build-examples) you want before building
your board's UF2.

Install [Rust with rustup](https://rustup.rs/), clone this repository, and run the
commands below from its root. The checked-in toolchain file selects stable Rust,
both Arm targets, and the LLVM tools needed by `flip-link`.

```sh
cargo install flip-link --version 0.1.12 --locked
```

UF2 conversion uses the `elf2uf2-core` library from
[`elf2uf2-rs`](https://github.com/JoNil/elf2uf2-rs), which Cargo fetches at the
pinned Git revision.

Run the command for your board. The SL3 carrier uses the standard Pico 2 build.

```sh
cargo build-pico1
cargo build-pico2
```

The release UF2 files are written beside the ELF files. Use the
[BOOTSEL steps above](#install-or-update-over-usb) to flash them.

- `target/thumbv6m-none-eabi/release/pico-controller-pico1.uf2`
- `target/thumbv8m.main-none-eabihf/release/pico-controller-pico2.uf2`

The build aliases run a host-side task that converts the linked ELF to UF2.
Use `cargo xtask` to build a debug UF2 or pass additional Cargo build options.
The task uses Cargo's reported executable path, so custom target directories and
profiles are supported.

```sh
cargo xtask pico1
cargo xtask pico2 --release --locked
```

### Custom build examples

- [Match a different Driver Station slot](#player-slot-behavior) by setting the expected slot for the indicator LED.
- [Select joystick or gamepad mode](#driver-station-classification) by changing the advertised SINPUT sub-product.
- [Swap two button assignments](#change-a-button-assignment) by editing the control list.
- [Add a potentiometer or thumbstick](#analog-inputs) by using a GPIO as an ADC channel.
- [Control custom outputs](#control-custom-outputs) using joystick RGB or rumble commands.

### Control custom outputs

A custom build can use SINPUT output commands for indicators or other
logic-level outputs. Pass the GPIO through `BoardPeripherals` in both board
entry points, initialize it as an output on `Board` in `run`, and update it
in a `Hooks` callback. If you reuse a button GPIO, remove it from the
`buttons` array and update the shared button assignments and count. Check
that the advertised button capabilities still match your layout. Follow the
[extra button ordering rules](#sinput-grouping-notes) when reusing GP22, GP27, or GP28.
[Board hooks](src/firmware.rs) · [Board configuration](src/lib.rs)

In WPILib robot code, use the board's current Driver Station slot as the HID
port. The Java examples below use `var board = DriverStation.getGenericHID(2);`
for a board in slot 2.
[WPILib Java](https://github.com/wpilibsuite/allwpilib/blob/main/wpilibj/src/main/java/org/wpilib/driverstation/GenericHID.java#L474-L520) · [WPILib C++](https://github.com/wpilibsuite/allwpilib/blob/main/wpilibc/src/main/native/include/wpi/driverstation/GenericHID.hpp)

- **Joystick RGB.** The standard firmware advertises RGB support and receives
  color commands in `set_joystick_rgb`. Read the three 8-bit channels with
  `rgb_channels(rgb)`. For example, use a nonzero red value to turn on an
  indicator, or use the red value as a PWM brightness setting. Keep the
  existing `RGB_LED.signal` call if you also want the WS2812 to display the
  color.

  Use `GenericHID.setLeds(r, g, b)` in Java or `GenericHID::SetLeds(r, g, b)`
  in C++. Each channel takes an integer from 0 to 255. For example, call
  `board.setLeds(255, 0, 0)` to send full red.

- **Rumble.** In [src/lib.rs](src/lib.rs), set `rumble: true` in
  `config_for_buttons` and change the assertion in
  `config_matches_advertised_capabilities` to `assert!(config.rumble);`.
  Implement `set_rumble` on `Board`. The `StereoRumble` request carries left and right
  amplitudes from 0 to 255. For example, turn on an output when
  `rumble.left.amplitude` is nonzero.

  Use `GenericHID.setRawRumble` in Java or `GenericHID::SetRawRumble` in C++.
  Each channel takes a 16-bit integer. The SINPUT report carries the upper
  byte, so shift an 8-bit output mask left by 8. For example, in Java call
  `board.setRawRumble(GenericHID.RumbleType.LEFT_RUMBLE, 0b0000_0101 << 8)`
  to send `0b0000_0101` to `rumble.left.amplitude`.
  Map bits 0 and 2 to outputs 1 and 3 to turn on those outputs, and send
  zero to turn off all outputs on that channel.

Initialize custom outputs to off and clear them on a zero command. The USB
session reset already sends RGB zero through `set_joystick_rgb`. Clear any
rumble-driven outputs through `hooks_mut()` in `Controller::end_usb_session`
as well.

### Optional SWD debugging

With an SWD probe connected, use probe-rs to build, flash, reset, and stream RTT
logs.

```sh
cargo install probe-rs-tools --locked
cargo flash-pico1
cargo flash-pico2
```

The probe-rs targets are `RP2040` and `RP235x`, respectively. The `build-pico` and
`flash-pico` aliases are Pico 2 shortcuts.

In PowerShell, set `DEFMT_LOG` to include debug-level logs for a run.

```powershell
$env:DEFMT_LOG = "debug"
cargo flash-pico1
Remove-Item Env:DEFMT_LOG
```

`panic-probe` sends panic details through the same RTT channel.

## Tests

Host tests cover switch debounce, trigger calibration, joystick and gamepad
mappings, extra button ordering, identity, serial formatting, HID control
reports, busy endpoints, and the SINPUT protocol.

```sh
cargo fmt --all --check
cargo test --workspace --locked
```

## Continuous integration

The [CI workflow](.github/workflows/ci.yml) runs on pushes, pull requests, and
manual dispatch. It checks formatting, runs the host tests, and builds release
firmware and UF2 files for both Pico and Pico 2 using the Cargo build task.
Successful firmware jobs upload `firmware-pico1` and `firmware-pico2` artifacts
containing the corresponding UF2 files. GitHub retains these downloads for a
limited time. See [GitHub's artifact download instructions](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts).

## License

See the [MIT-0 license](LICENSE) and the
[notices included with the carrier design](hardware/pico2-sl3/licenses/).
