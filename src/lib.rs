#![no_std]

#[cfg(all(target_arch = "arm", target_os = "none"))]
pub mod firmware;

#[cfg(any(test, all(target_arch = "arm", target_os = "none")))]
mod hid_output;

#[cfg(any(test, all(target_arch = "arm", target_os = "none")))]
mod input;

use sinput_hid::{
    Button, ButtonCapabilities, Buttons, DeviceConfig, FaceButtonStyle, GamepadFormat, GamepadType,
    JoystickCapabilities, LedCapabilities, MotionCapabilities, TouchpadCapabilities,
    TriggerCapabilities,
};

/// SINPUT input-report cadence for the button board.
pub const REPORT_PERIOD_US: u16 = 8_000;

/// Raw GP26 ADC codes at release, half travel, and full travel.
/// The stock mapping passes all 12-bit readings through unchanged.
pub const TRIGGER_CALIBRATION: [u16; 3] = [0, 2_048, 4_095];

const _: () = {
    let [low, center, high] = TRIGGER_CALIBRATION;
    assert!(low < center && center < high && high <= 4_095);
};

/// Zero-based Driver Station slot for the correct-slot LED.
///
/// Slot 0 is the first slot, slot 1 is the second, and so on.
pub const CORRECT_PLAYER_SLOT: u8 = 2;

/// Driver Station mode. Use 0x1F for a raw joystick or 0x00 for a mapped gamepad.
pub const SUB_PRODUCT: u8 = 0x1F;

/// Number of active-low button inputs exposed on the Pico headers.
///
/// When moving GP27 or GP28 to ADC, reduce this count and remove the last
/// Misc entry below. SDL requires Power, Misc1, Misc2, Misc3 in sequence.
pub const BUTTON_INPUT_COUNT: usize = 23;

/// SINPUT controls assigned, in order, to GP2-GP22, GP27, and GP28.
pub const BUTTON_ASSIGNMENTS: [Button; BUTTON_INPUT_COUNT] = button_assignments(SUB_PRODUCT);

const fn button_assignments(sub_product: u8) -> [Button; BUTTON_INPUT_COUNT] {
    [
        Button::South,
        Button::East,
        Button::West,
        Button::North,
        Button::LeftStick,
        Button::RightStick,
        Button::LeftBumper,
        Button::RightBumper,
        Button::LeftTrigger,
        Button::RightTrigger,
        Button::LeftUpperGrip,
        Button::RightUpperGrip,
        Button::Start,
        Button::Select,
        Button::Guide,
        Button::Share,
        Button::LeftLowerGrip,
        Button::RightLowerGrip,
        Button::LeftTouchpad,
        // With dual-stage triggers, SDL would map a second touchpad click to
        // the nonexistent misc7 button. Use the free D-pad in gamepad mode.
        if sub_product == 0x1F {
            Button::RightTouchpad
        } else {
            Button::DpadDown
        },
        Button::Power,
        Button::Misc1,
        Button::Misc2,
    ]
}

/// SDL drops the entire extra button group if the enabled bits have gaps.
const fn assigned_buttons(assignments: &[Button]) -> Buttons {
    let mut buttons = Buttons::from_bits(0);
    let mut i = 0;
    while i < assignments.len() {
        let button = assignments[i];
        assert!(!buttons.is_pressed(button), "Duplicate button assignment");
        buttons.set(button, true);
        i += 1;
    }
    let extras = buttons.bits() >> (Button::Power as u8);
    assert!(
        matches!(extras, 0 | 1 | 3 | 7 | 15),
        "Keep Power, Misc1, Misc2 and Misc3 contiguous, starting with Power"
    );
    buttons
}

const ASSIGNED_BUTTONS: Buttons = assigned_buttons(&BUTTON_ASSIGNMENTS);

/// Reports whether a SINPUT player number matches this board's configured slot.
///
/// SDL sends the zero-based slot plus one and uses zero for an unassigned board.
#[must_use]
pub const fn player_slot_is_correct(player_number: u8) -> bool {
    matches!(player_number.checked_sub(1), Some(slot) if slot == CORRECT_PLAYER_SLOT)
}

/// Extracts red, green, and blue bytes from a packed SINPUT RGB command.
#[must_use]
pub const fn rgb_channels(rgb: u32) -> [u8; 3] {
    let bytes = rgb.to_le_bytes();
    [bytes[0], bytes[1], bytes[2]]
}

/// Creates the capabilities advertised by this controller firmware.
#[must_use]
pub fn device_config(mac_address: [u8; 6]) -> DeviceConfig {
    config_for_buttons(mac_address, SUB_PRODUCT, ASSIGNED_BUTTONS)
}

fn config_for_buttons(mac_address: [u8; 6], sub_product: u8, assigned: Buttons) -> DeviceConfig {
    DeviceConfig {
        polling_rate_us: REPORT_PERIOD_US,
        mac_address,
        buttons: ButtonCapabilities {
            face: true,
            dpad: assigned.bits() & 0xf0 != 0,
            bumpers: true,
            triggers: true,
            upper_grips: true,
            lower_grips: true,
            start_select: true,
            home: true,
            share: true,
            power: assigned.is_pressed(Button::Power),
            misc1: assigned.is_pressed(Button::Misc1),
            misc2: assigned.is_pressed(Button::Misc2),
            misc3: assigned.is_pressed(Button::Misc3),
        },
        touchpads: TouchpadCapabilities {
            left: assigned.is_pressed(Button::LeftTouchpad),
            right: assigned.is_pressed(Button::RightTouchpad),
        },
        motion: MotionCapabilities::default(),
        joysticks: JoystickCapabilities {
            // These flags advertise both the axes and stick-click buttons.
            left: true,
            right: true,
        },
        triggers: TriggerCapabilities {
            left: true,
            right: false,
        },
        rumble: false,
        leds: LedCapabilities {
            player: true,
            joystick_rgb: true,
        },
        gamepad_format: GamepadFormat::Joypad,
        gamepad_type: GamepadType::Standard,
        face_button_style: FaceButtonStyle::Abxy,
        sub_product,
    }
}

/// Derives a stable 48-bit controller identity from a board-specific 64-bit ID.
#[must_use]
pub fn controller_identity(chip_id: u64) -> [u8; 6] {
    let bytes = chip_id.to_be_bytes();
    [bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]]
}

/// Formats the controller identity as the twelve-character USB serial number.
#[must_use]
pub fn usb_serial_number(identity: [u8; 6]) -> [u8; 12] {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";

    let mut serial = [0_u8; 12];
    let mut index = 0;
    while index < identity.len() {
        serial[index * 2] = HEX[(identity[index] >> 4) as usize];
        serial[index * 2 + 1] = HEX[(identity[index] & 0x0f) as usize];
        index += 1;
    }
    serial
}

#[cfg(test)]
mod tests {
    use super::{
        CORRECT_PLAYER_SLOT, SUB_PRODUCT, assigned_buttons, button_assignments, config_for_buttons,
        controller_identity, device_config, player_slot_is_correct, rgb_channels,
        usb_serial_number,
    };
    use sinput_hid::{Button, FaceButtonStyle, GamepadType, Sinput};

    #[test]
    fn config_matches_advertised_capabilities() {
        let config = device_config([1, 2, 3, 4, 5, 6]);

        assert_eq!(config.polling_rate_us, 8_000);
        assert_eq!(config.mac_address, [1, 2, 3, 4, 5, 6]);
        assert!(config.buttons.face);
        assert_eq!(config.buttons.dpad, SUB_PRODUCT != 0x1F);
        assert!(config.joysticks.left && config.joysticks.right);
        assert!(config.triggers.left && !config.triggers.right);
        assert!(!config.rumble);
        assert!(config.leds.player && config.leds.joystick_rgb);
        assert_eq!(config.gamepad_type, GamepadType::Standard);
        assert_eq!(config.face_button_style, FaceButtonStyle::Abxy);
        assert_eq!(config.sub_product, SUB_PRODUCT);
    }

    #[test]
    fn identity_and_serial_are_stable() {
        let identity = controller_identity(0x0011_2233_4455_6677);

        assert_eq!(identity, [0x22, 0x33, 0x44, 0x55, 0x66, 0x77]);
        assert_eq!(usb_serial_number(identity), *b"223344556677");
    }

    #[test]
    fn both_modes_advertise_every_switch_and_keep_gp21_usable() {
        for (sub_product, gp21, touchpads) in [
            (0x1F, Button::RightTouchpad, 2),
            (0x00, Button::DpadDown, 1),
        ] {
            let assignments = button_assignments(sub_product);
            assert_eq!(assignments[19], gp21);
            let assigned = assigned_buttons(&assignments);
            let config = config_for_buttons([0; 6], sub_product, assigned);
            let mut device = Sinput::new(config, ());
            device.handle_output_report(&[0x03, 0x02]).unwrap();
            let features = device.generate_input_report();
            assert_eq!(features[7] & 0x1f, sub_product);
            assert_eq!(features[18], touchpads);

            // SINPUT advertises all four D-pad directions together. Only
            // D-pad Down has a switch, and only in gamepad mode.
            let mask = u32::from_le_bytes(features[14..18].try_into().unwrap());
            let dpad = if sub_product == 0 { 0xf0 } else { 0 };
            assert_eq!(mask, assigned.bits() | dpad);
            assert_eq!(assigned.bits() & 0xf0, dpad & (1 << Button::DpadDown as u8));
        }
    }

    #[test]
    fn removing_an_extra_button_keeps_the_remaining_buttons_enabled() {
        let assigned = assigned_buttons(&[Button::Power, Button::Misc1]);
        let config = config_for_buttons([0; 6], 0x1F, assigned);
        assert!(config.buttons.power && config.buttons.misc1);
        assert!(!config.buttons.misc2 && !config.buttons.misc3);
    }

    #[test]
    #[should_panic(expected = "Keep Power")]
    fn rejects_gaps_in_extra_buttons() {
        assigned_buttons(&[Button::Power, Button::Misc2]);
    }

    #[test]
    fn output_command_helpers_match_wire_encoding() {
        assert!(!player_slot_is_correct(0));
        for slot in 0..u8::MAX {
            assert_eq!(
                player_slot_is_correct(slot + 1),
                slot == CORRECT_PLAYER_SLOT
            );
        }
        assert_eq!(rgb_channels(0x00_33_22_11), [0x11, 0x22, 0x33]);
    }
}
