//! Protocol encoding and callback contract tests.

use sinput_hid::{
    Button, Buttons, ConfigStatus, ConnectionStatus, DeviceConfig, FaceButtonStyle, GamepadFormat,
    GamepadInput, GamepadType, HapticChannel, Hooks, Joystick, Motion, OutputCommand,
    OutputReportStatus, Power, RumbleChannel, Sinput, StereoHaptics, StereoRumble, TouchContact,
    Touchpads, Vector3,
};

#[derive(Default)]
struct RecordingHooks {
    power: Option<Power>,
    input: Option<GamepadInput>,
    motion: Option<Motion>,
    touchpads: Option<Touchpads>,
    rumble: Option<StereoRumble>,
    haptics: Option<StereoHaptics>,
    player_leds: Option<u8>,
    joystick_rgb: Option<u32>,
}

impl Hooks for RecordingHooks {
    fn read_power(&mut self) -> Option<Power> {
        self.power.take()
    }

    fn read_input(&mut self) -> Option<GamepadInput> {
        self.input.take()
    }

    fn read_motion(&mut self) -> Option<Motion> {
        self.motion.take()
    }

    fn read_touchpads(&mut self) -> Option<Touchpads> {
        self.touchpads.take()
    }

    fn set_rumble(&mut self, rumble: StereoRumble) {
        self.rumble = Some(rumble);
    }

    fn set_haptics(&mut self, haptics: StereoHaptics) {
        self.haptics = Some(haptics);
    }

    fn set_player_leds(&mut self, player_number: u8) {
        self.player_leds = Some(player_number);
    }

    fn set_joystick_rgb(&mut self, rgb: u32) {
        self.joystick_rgb = Some(rgb);
    }
}

#[test]
fn config_is_normalized() {
    let config = DeviceConfig {
        polling_rate_us: 1,
        sub_product: 0xff,
        ..DeviceConfig::default()
    };
    let (engine, status) = Sinput::new_with_status(config, ());

    assert_eq!(status, ConfigStatus::Sanitized);
    assert_eq!(engine.config().polling_rate_us, 8_000);
    assert_eq!(engine.config().sub_product, 0x1f);
}

#[test]
fn normal_report_encodes_and_caches_all_samples() {
    let buttons = Buttons::default()
        .with(Button::South, true)
        .with(Button::DpadRight, true)
        .with(Button::Guide, true)
        .with(Button::Misc3, true);
    let hooks = RecordingHooks {
        power: Some(Power {
            charge_percent: 125,
            connection_status: ConnectionStatus::Unplugged,
        }),
        input: Some(GamepadInput {
            buttons,
            left_stick: Joystick {
                x: -2_048,
                y: 2_047,
            },
            right_stick: Joystick { x: -1, y: 1 },
            left_trigger: 0,
            right_trigger: 4_095,
        }),
        motion: Some(Motion {
            timestamp_us: 0x1122_3344_aabb_ccdd,
            gyro: Vector3 { x: 4, y: 5, z: 6 },
            accel: Vector3 { x: 1, y: 2, z: 3 },
        }),
        touchpads: Some(Touchpads {
            left: TouchContact {
                x: 7,
                y: 8,
                pressure: 9,
            },
            right: TouchContact {
                x: 10,
                y: 11,
                pressure: 12,
            },
        }),
        ..RecordingHooks::default()
    };
    let mut engine = Sinput::new(DeviceConfig::default(), hooks);

    let first = engine.generate_input_report();
    assert_eq!(first[0], 0x01);
    assert_eq!(first[1], 4);
    assert_eq!(first[2], 100);
    assert_eq!(&first[3..7], &buttons.bits().to_le_bytes());
    assert_eq!(read_i16(&first, 7), i16::MIN);
    assert_eq!(read_i16(&first, 9), 32_752);
    assert_eq!(read_i16(&first, 11), -16);
    assert_eq!(read_i16(&first, 13), 16);
    assert_eq!(read_i16(&first, 15), i16::MIN);
    assert_eq!(read_i16(&first, 17), i16::MAX);
    assert_eq!(
        u32::from_le_bytes(first[19..23].try_into().unwrap()),
        0xaabb_ccdd
    );
    assert_eq!(read_i16(&first, 23), 1);
    assert_eq!(read_i16(&first, 29), 4);
    assert_eq!(read_i16(&first, 35), 7);
    assert_eq!(read_i16(&first, 45), 12);
    assert!(first[47..].iter().all(|byte| *byte == 0));

    // Every input provider now returns None, so the complete previous values
    // must be reused exactly.
    assert_eq!(engine.generate_input_report(), first);
}

#[test]
fn feature_request_is_one_shot_and_matches_capabilities() {
    let mut config = DeviceConfig {
        polling_rate_us: 1_000,
        mac_address: [1, 2, 3, 4, 5, 6],
        rumble: true,
        gamepad_format: GamepadFormat::Handheld,
        gamepad_type: GamepadType::Steam,
        face_button_style: FaceButtonStyle::Abxy,
        sub_product: 0x15,
        ..DeviceConfig::default()
    };
    config.buttons.face = true;
    config.buttons.dpad = true;
    config.buttons.bumpers = true;
    config.buttons.triggers = true;
    config.buttons.upper_grips = true;
    config.buttons.lower_grips = true;
    config.buttons.start_select = true;
    config.buttons.home = true;
    config.buttons.share = true;
    config.buttons.power = true;
    config.buttons.misc1 = true;
    config.buttons.misc2 = true;
    config.buttons.misc3 = true;
    config.touchpads.left = true;
    config.touchpads.right = true;
    config.motion.accelerometer = true;
    config.motion.gyroscope = true;
    config.motion.accelerometer_g_range = 16;
    config.motion.gyroscope_dps_range = 2_000;
    config.joysticks.left = true;
    config.joysticks.right = true;
    config.triggers.left = true;
    config.triggers.right = true;
    config.leds.player = true;
    config.leds.joystick_rgb = true;

    let mut engine = Sinput::new(config, ());
    assert_eq!(
        engine.handle_output_report(&[0x03, 0x02]),
        Ok(OutputReportStatus::Handled(
            OutputCommand::FeaturesRequested
        ))
    );

    let feature = engine.generate_input_report();
    assert_eq!(&feature[..4], &[0x02, 0x02, 0x01, 0x00]);
    assert_eq!(feature[4], 0xff);
    assert_eq!(feature[5], 0x07);
    assert_eq!(feature[6], GamepadType::Steam as u8);
    assert_eq!(feature[7], ((FaceButtonStyle::Abxy as u8) << 5) | 0x15);
    assert_eq!(&feature[8..10], &1_000_u16.to_le_bytes());
    assert_eq!(&feature[10..12], &16_u16.to_le_bytes());
    assert_eq!(&feature[12..14], &2_000_u16.to_le_bytes());
    assert_eq!(&feature[14..18], &[0xff, 0xff, 0xff, 0x0f]);
    assert_eq!(&feature[18..20], &[2, 2]);
    assert_eq!(&feature[20..26], &[1, 2, 3, 4, 5, 6]);
    assert!(feature[26..].iter().all(|byte| *byte == 0));

    assert_eq!(engine.generate_input_report()[0], 0x01);
}

#[test]
fn output_commands_invoke_hooks() {
    let mut engine = Sinput::new(DeviceConfig::default(), RecordingHooks::default());

    let mut haptic_report = [0_u8; 19];
    haptic_report[..3].copy_from_slice(&[0x03, 0x01, 0x01]);
    for (index, value) in [10_u16, 11, 12, 13, 20, 21, 22, 23].into_iter().enumerate() {
        let offset = 3 + index * 2;
        haptic_report[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    assert_eq!(
        engine.handle_output_report(&haptic_report),
        Ok(OutputReportStatus::Handled(OutputCommand::Haptics))
    );
    assert_eq!(
        engine.hooks().haptics,
        Some(StereoHaptics {
            left: HapticChannel {
                frequency_1: 10,
                amplitude_1: 11,
                frequency_2: 12,
                amplitude_2: 13,
            },
            right: HapticChannel {
                frequency_1: 20,
                amplitude_1: 21,
                frequency_2: 22,
                amplitude_2: 23,
            },
        })
    );

    assert_eq!(
        engine.handle_output_report(&[0x03, 0x01, 0x02, 40, 1, 50, 0]),
        Ok(OutputReportStatus::Handled(OutputCommand::Rumble))
    );
    assert_eq!(
        engine.hooks().rumble,
        Some(StereoRumble {
            left: RumbleChannel {
                amplitude: 40,
                brake: true,
            },
            right: RumbleChannel {
                amplitude: 50,
                brake: false,
            },
        })
    );

    assert_eq!(
        engine.handle_output_report(&[0x03, 0x03, 4]),
        Ok(OutputReportStatus::Handled(OutputCommand::PlayerLeds))
    );
    assert_eq!(engine.hooks().player_leds, Some(4));

    assert_eq!(
        engine.handle_output_report(&[0x03, 0x04, 0x44, 0x33, 0x22, 0x11]),
        Ok(OutputReportStatus::Handled(OutputCommand::JoystickRgb))
    );
    assert_eq!(engine.hooks().joystick_rgb, Some(0x1122_3344));
}

#[test]
fn session_reset_clears_leds_and_discards_a_pending_feature_reply() {
    let mut engine = Sinput::new(DeviceConfig::default(), RecordingHooks::default());
    engine.handle_output_report(&[0x03, 0x03, 1]).unwrap();
    engine
        .handle_output_report(&[0x03, 0x04, 0xff, 0, 0, 0])
        .unwrap();
    engine.handle_output_report(&[0x03, 0x02]).unwrap();

    engine.reset_session();

    assert_eq!(engine.hooks().player_leds, Some(0));
    assert_eq!(engine.hooks().joystick_rgb, Some(0));
    assert_eq!(engine.generate_input_report()[0], 0x01);

    engine.handle_output_report(&[0x03, 0x03, 1]).unwrap();
    engine.handle_output_report(&[0x03, 0x02]).unwrap();
    assert_eq!(engine.hooks().player_leds, Some(1));
    assert_eq!(engine.generate_input_report()[0], 0x02);
}

#[test]
fn malformed_output_is_rejected_without_a_callback() {
    let mut engine = Sinput::new(DeviceConfig::default(), RecordingHooks::default());

    let error = engine
        .handle_output_report(&[0x03, 0x04, 0xaa])
        .unwrap_err();
    assert_eq!(error.command, 0x04);
    assert_eq!(error.needed, 6);
    assert_eq!(error.actual, 3);
    assert_eq!(engine.hooks().joystick_rgb, None);

    assert_eq!(
        engine.handle_output_report(&[0x99, 0x04]),
        Ok(OutputReportStatus::Ignored)
    );
}

fn read_i16(report: &[u8; 64], offset: usize) -> i16 {
    i16::from_le_bytes([report[offset], report[offset + 1]])
}

#[test]
fn control_reads_sample_inputs_and_leave_the_interrupt_reply_pending() {
    let mut engine = Sinput::new(DeviceConfig::default(), RecordingHooks::default());
    engine.handle_output_report(&[3, 2]).unwrap();
    let mut buf = [0xaa; 65];
    for id in [0, 3, 255] {
        assert_eq!(engine.get_input_report(id, &mut buf), None);
    }
    assert_eq!(engine.get_input_report(1, &mut buf[..63]), None);
    assert_eq!(buf, [0xaa; 65]);

    for pressed in [true, false] {
        engine.hooks_mut().input = Some(GamepadInput {
            buttons: Buttons::default().with(Button::South, pressed),
            ..GamepadInput::default()
        });
        assert_eq!(engine.get_input_report(1, &mut buf), Some(64));
        assert_eq!((buf[0], buf[3]), (1, u8::from(pressed)));
    }
    assert_eq!(engine.get_input_report(2, &mut buf), Some(64));
    assert_eq!(buf[0], 2);
    assert_eq!(buf[64], 0xaa);
    assert_eq!(engine.generate_input_report(), buf[..64]);
    assert_eq!(engine.generate_input_report()[0], 1);
    assert_eq!(engine.get_input_report(2, &mut buf), Some(64));
    assert_eq!(engine.generate_input_report()[0], 1);
}

#[test]
fn busy_endpoint_discards_button_samples_but_retries_capabilities() {
    let mut engine = Sinput::new(DeviceConfig::default(), RecordingHooks::default());
    for ms in (8..=1008).step_by(8) {
        engine.hooks_mut().input = Some(GamepadInput {
            buttons: Buttons::default().with(Button::South, ms == 16),
            ..GamepadInput::default()
        });
        engine.try_send_input_report(|report| {
            let accepted = ms == 8 || ms >= 1000;
            if accepted {
                assert_eq!((report[0], report[3]), (1, 0));
            }
            assert_eq!(report[3], u8::from(ms == 16));
            accepted
        });
    }

    engine.handle_output_report(&[3, 2]).unwrap();
    for accepted in [false, false, true] {
        engine.try_send_input_report(|report| {
            assert_eq!(report[0], 2);
            accepted
        });
    }
    assert_eq!(engine.generate_input_report()[0], 1);
    engine.handle_output_report(&[3, 2]).unwrap();
    engine.try_send_input_report(|_| false);
    engine.reset_session();
    assert_eq!(engine.generate_input_report()[0], 1);
}
