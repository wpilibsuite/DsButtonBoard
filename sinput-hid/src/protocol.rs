use core::cmp::min;

use crate::{
    ConfigStatus, ConnectionStatus, DeviceConfig, GamepadInput, HapticChannel, Hooks, Motion,
    RumbleChannel, StereoHaptics, StereoRumble, Touchpads,
    descriptors::{FEATURE_REPORT_ID, INPUT_REPORT_ID, OUTPUT_REPORT_ID},
};

/// Length of every SINPUT device-to-host report.
pub const INPUT_REPORT_LEN: usize = 64;

const COMMAND_HAPTIC: u8 = 0x01;
const COMMAND_FEATURES: u8 = 0x02;
const COMMAND_PLAYER_LED: u8 = 0x03;
const COMMAND_JOYSTICK_RGB: u8 = 0x04;

/// A command handled by the output-report parser.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputCommand {
    /// Dual-frequency haptics were delivered to the hook.
    Haptics,
    /// ERM rumble was delivered to the hook.
    Rumble,
    /// A one-shot feature report was requested.
    FeaturesRequested,
    /// A player LED value was delivered to the hook.
    PlayerLeds,
    /// A joystick RGB value was delivered to the hook.
    JoystickRgb,
}

/// Outcome of parsing a complete output report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputReportStatus {
    /// The report ID, command, or haptic type is not handled by SINPUT.
    Ignored,
    /// A supported command was handled.
    Handled(OutputCommand),
}

/// A recognized output command did not include its complete payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutputReportError {
    /// Command byte from the report.
    pub command: u8,
    /// Minimum required report length.
    pub needed: usize,
    /// Received report length.
    pub actual: usize,
}

/// Stateful SINPUT protocol engine.
///
/// It owns its hooks and cached samples. Keeping one instance per logical
/// controller avoids the global state used by the C implementation.
pub struct Sinput<H> {
    config: DeviceConfig,
    hooks: H,
    gamepad: GamepadInput,
    motion: Motion,
    touchpads: Touchpads,
    plug_status: u8,
    charge_percent: u8,
    feature_requested: bool,
}

impl<H: Hooks> Sinput<H> {
    /// Creates an engine and silently normalizes the configuration.
    #[must_use]
    pub fn new(config: DeviceConfig, hooks: H) -> Self {
        Self::new_with_status(config, hooks).0
    }

    /// Creates an engine and returns whether the configuration was normalized.
    #[must_use]
    pub fn new_with_status(mut config: DeviceConfig, hooks: H) -> (Self, ConfigStatus) {
        let status = config.normalize();
        (
            Self {
                config,
                hooks,
                gamepad: GamepadInput::default(),
                motion: Motion::default(),
                touchpads: Touchpads::default(),
                plug_status: 0,
                charge_percent: 100,
                feature_requested: false,
            },
            status,
        )
    }

    /// Returns the active normalized configuration.
    #[must_use]
    pub const fn config(&self) -> &DeviceConfig {
        &self.config
    }

    /// Replaces and normalizes the active configuration.
    pub fn set_config(&mut self, mut config: DeviceConfig) -> ConfigStatus {
        let status = config.normalize();
        self.config = config;
        status
    }

    /// Returns a shared reference to the hook implementation.
    #[must_use]
    pub const fn hooks(&self) -> &H {
        &self.hooks
    }

    /// Returns a mutable reference to the hook implementation.
    pub const fn hooks_mut(&mut self) -> &mut H {
        &mut self.hooks
    }

    /// Consumes the engine and returns its hook implementation.
    pub fn into_hooks(self) -> H {
        self.hooks
    }

    /// Discards a pending feature reply, clears the player assignment, and turns off RGB.
    pub fn reset_session(&mut self) {
        self.feature_requested = false;
        self.hooks.set_player_leds(0);
        self.hooks.set_joystick_rgb(0);
    }

    /// Builds the next 64-byte device-to-host report.
    ///
    /// A feature request is answered once with report ID 2. Other calls return
    /// the normal gamepad report with ID 1.
    pub fn generate_input_report(&mut self) -> [u8; INPUT_REPORT_LEN] {
        let mut out = [0_u8; INPUT_REPORT_LEN];
        self.write_input_report(&mut out);
        out
    }

    /// Writes the next device-to-host report into a caller-owned buffer.
    pub fn write_input_report(&mut self, out: &mut [u8; INPUT_REPORT_LEN]) {
        if self.feature_requested {
            self.feature_requested = false;
            self.write_feature_report(out);
        } else {
            self.write_state_report(out);
        }
    }

    /// Offers one interrupt report to a nonblocking transport. If the endpoint
    /// is busy, discard live samples and retry a capabilities reply next time.
    pub fn try_send_input_report(&mut self, send: impl FnOnce(&[u8; INPUT_REPORT_LEN]) -> bool) {
        let pending = self.feature_requested;
        if !send(&self.generate_input_report()) {
            self.feature_requested = pending;
        }
    }

    /// Answers HID `GET_REPORT` without consuming an interrupt capabilities request.
    /// Returns the length including the ID, or None for a bad ID or short buffer.
    pub fn get_input_report(&mut self, id: u8, buf: &mut [u8]) -> Option<usize> {
        let out = buf.get_mut(..INPUT_REPORT_LEN)?.try_into().ok()?;
        match id {
            INPUT_REPORT_ID => self.write_state_report(out),
            FEATURE_REPORT_ID => self.write_feature_report(out),
            _ => return None,
        }
        Some(INPUT_REPORT_LEN)
    }

    fn write_state_report(&mut self, out: &mut [u8; INPUT_REPORT_LEN]) {
        if let Some(power) = self.hooks.read_power() {
            self.charge_percent = min(power.charge_percent, 100);
            self.plug_status = connection_status_to_wire(power.connection_status);
        }
        if let Some(gamepad) = self.hooks.read_input() {
            self.gamepad = gamepad;
        }
        if let Some(motion) = self.hooks.read_motion() {
            self.motion = motion;
        }
        if let Some(touchpads) = self.hooks.read_touchpads() {
            self.touchpads = touchpads;
        }

        out.fill(0);
        out[0] = INPUT_REPORT_ID;
        out[1] = self.plug_status;
        out[2] = self.charge_percent;
        out[3..7].copy_from_slice(&self.gamepad.buttons.to_le_bytes());

        write_i16(out, 7, scale_axis(self.gamepad.left_stick.x));
        write_i16(out, 9, scale_axis(self.gamepad.left_stick.y));
        write_i16(out, 11, scale_axis(self.gamepad.right_stick.x));
        write_i16(out, 13, scale_axis(self.gamepad.right_stick.y));
        write_i16(out, 15, scale_trigger(self.gamepad.left_trigger));
        write_i16(out, 17, scale_trigger(self.gamepad.right_trigger));

        let timestamp_bytes = self.motion.timestamp_us.to_le_bytes();
        out[19..23].copy_from_slice(&timestamp_bytes[..4]);
        write_i16(out, 23, self.motion.accel.x);
        write_i16(out, 25, self.motion.accel.y);
        write_i16(out, 27, self.motion.accel.z);
        write_i16(out, 29, self.motion.gyro.x);
        write_i16(out, 31, self.motion.gyro.y);
        write_i16(out, 33, self.motion.gyro.z);

        write_i16(out, 35, self.touchpads.left.x);
        write_i16(out, 37, self.touchpads.left.y);
        write_i16(out, 39, self.touchpads.left.pressure);
        write_i16(out, 41, self.touchpads.right.x);
        write_i16(out, 43, self.touchpads.right.y);
        write_i16(out, 45, self.touchpads.right.pressure);
    }

    /// Parses one host-to-device report and invokes the corresponding hook.
    ///
    /// Unrelated report IDs and unknown commands are ignored. Recognized
    /// commands with short payloads return an error instead of reading beyond
    /// the supplied slice as the upstream C implementation can do.
    ///
    /// # Errors
    ///
    /// Returns an `OutputReportError` when a recognized command does not contain
    /// its full minimum payload.
    pub fn handle_output_report(
        &mut self,
        data: &[u8],
    ) -> Result<OutputReportStatus, OutputReportError> {
        if data.len() < 2 || data[0] != OUTPUT_REPORT_ID {
            return Ok(OutputReportStatus::Ignored);
        }

        match data[1] {
            COMMAND_HAPTIC => self.handle_haptic(data),
            COMMAND_FEATURES => {
                self.feature_requested = true;
                Ok(OutputReportStatus::Handled(
                    OutputCommand::FeaturesRequested,
                ))
            }
            COMMAND_PLAYER_LED => {
                require_len(data, COMMAND_PLAYER_LED, 3)?;
                self.hooks.set_player_leds(data[2]);
                Ok(OutputReportStatus::Handled(OutputCommand::PlayerLeds))
            }
            COMMAND_JOYSTICK_RGB => {
                require_len(data, COMMAND_JOYSTICK_RGB, 6)?;
                let rgb = u32::from_le_bytes([data[2], data[3], data[4], data[5]]);
                self.hooks.set_joystick_rgb(rgb);
                Ok(OutputReportStatus::Handled(OutputCommand::JoystickRgb))
            }
            _ => Ok(OutputReportStatus::Ignored),
        }
    }

    fn handle_haptic(&mut self, data: &[u8]) -> Result<OutputReportStatus, OutputReportError> {
        require_len(data, COMMAND_HAPTIC, 3)?;
        match data[2] {
            1 => {
                require_len(data, COMMAND_HAPTIC, 19)?;
                let haptics = StereoHaptics {
                    left: HapticChannel {
                        frequency_1: read_u16(data, 3),
                        amplitude_1: read_u16(data, 5),
                        frequency_2: read_u16(data, 7),
                        amplitude_2: read_u16(data, 9),
                    },
                    right: HapticChannel {
                        frequency_1: read_u16(data, 11),
                        amplitude_1: read_u16(data, 13),
                        frequency_2: read_u16(data, 15),
                        amplitude_2: read_u16(data, 17),
                    },
                };
                self.hooks.set_haptics(haptics);
                Ok(OutputReportStatus::Handled(OutputCommand::Haptics))
            }
            2 => {
                require_len(data, COMMAND_HAPTIC, 7)?;
                let rumble = StereoRumble {
                    left: RumbleChannel {
                        amplitude: data[3],
                        brake: data[4] != 0,
                    },
                    right: RumbleChannel {
                        amplitude: data[5],
                        brake: data[6] != 0,
                    },
                };
                self.hooks.set_rumble(rumble);
                Ok(OutputReportStatus::Handled(OutputCommand::Rumble))
            }
            _ => Ok(OutputReportStatus::Ignored),
        }
    }

    fn write_feature_report(&self, out: &mut [u8; INPUT_REPORT_LEN]) {
        out.fill(0);
        out[0] = FEATURE_REPORT_ID;
        out[1] = COMMAND_FEATURES;
        out[2..4].copy_from_slice(&1_u16.to_le_bytes());

        let mut feature_flags_1 = 0_u8;
        feature_flags_1 |= u8::from(self.config.rumble);
        feature_flags_1 |= u8::from(self.config.leds.player) << 1;
        feature_flags_1 |= u8::from(self.config.motion.accelerometer) << 2;
        feature_flags_1 |= u8::from(self.config.motion.gyroscope) << 3;
        feature_flags_1 |= u8::from(self.config.joysticks.left) << 4;
        feature_flags_1 |= u8::from(self.config.joysticks.right) << 5;
        feature_flags_1 |= u8::from(self.config.triggers.left) << 6;
        feature_flags_1 |= u8::from(self.config.triggers.right) << 7;

        let mut feature_flags_2 = 0_u8;
        feature_flags_2 |= u8::from(self.config.touchpads.left);
        feature_flags_2 |= u8::from(self.config.leds.joystick_rgb) << 1;
        feature_flags_2 |= (self.config.gamepad_format as u8) << 2;

        out[4] = feature_flags_1;
        out[5] = feature_flags_2;
        out[6] = self.config.gamepad_type as u8;
        out[7] =
            ((self.config.face_button_style as u8 & 0x07) << 5) | (self.config.sub_product & 0x1f);
        out[8..10].copy_from_slice(&self.config.polling_rate_us.to_le_bytes());

        if self.config.motion.accelerometer {
            out[10..12].copy_from_slice(&self.config.motion.accelerometer_g_range.to_le_bytes());
        }
        if self.config.motion.gyroscope {
            out[12..14].copy_from_slice(&self.config.motion.gyroscope_dps_range.to_le_bytes());
        }

        out[14] = mask(self.config.buttons.face, 0x0f) | mask(self.config.buttons.dpad, 0xf0);
        out[15] = mask(self.config.joysticks.left, 0x01)
            | mask(self.config.joysticks.right, 0x02)
            | mask(self.config.buttons.bumpers, 0x0c)
            | mask(self.config.buttons.triggers, 0x30)
            | mask(self.config.buttons.upper_grips, 0xc0);
        out[16] = mask(self.config.buttons.start_select, 0x03)
            | mask(self.config.buttons.home, 0x04)
            | mask(self.config.buttons.share, 0x08)
            | mask(self.config.buttons.lower_grips, 0x30)
            | mask(self.config.touchpads.left, 0x40)
            | mask(self.config.touchpads.right, 0x80);
        out[17] = mask(self.config.buttons.power, 0x01)
            | mask(self.config.buttons.misc1, 0x02)
            | mask(self.config.buttons.misc2, 0x04)
            | mask(self.config.buttons.misc3, 0x08);

        // Preserve the upstream feature behavior: touch support is advertised
        // only when the left touchpad exists.
        if self.config.touchpads.left {
            out[18] = if self.config.touchpads.right { 2 } else { 1 };
            out[19] = 2;
        }
        out[20..26].copy_from_slice(&self.config.mac_address);
    }
}

const fn connection_status_to_wire(status: ConnectionStatus) -> u8 {
    status as u8 + 1
}

const fn mask(enabled: bool, value: u8) -> u8 {
    if enabled { value } else { 0 }
}

fn require_len(data: &[u8], command: u8, needed: usize) -> Result<(), OutputReportError> {
    if data.len() < needed {
        Err(OutputReportError {
            command,
            needed,
            actual: data.len(),
        })
    } else {
        Ok(())
    }
}

fn write_i16(out: &mut [u8; INPUT_REPORT_LEN], offset: usize, value: i16) {
    out[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn read_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn scale_axis(value: i16) -> i16 {
    let scaled = (i32::from(value) * 16).clamp(i32::from(i16::MIN), i32::from(i16::MAX));
    match i16::try_from(scaled) {
        Ok(value) => value,
        Err(_) if scaled.is_negative() => i16::MIN,
        Err(_) => i16::MAX,
    }
}

fn scale_trigger(value: u16) -> i16 {
    let value = min(value, 4_095);
    let scaled = (i32::from(value) * 65_535) / 4_095 + i32::from(i16::MIN);
    match i16::try_from(scaled) {
        Ok(value) => value,
        Err(_) if scaled.is_negative() => i16::MIN,
        Err(_) => i16::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::{scale_axis, scale_trigger};

    #[test]
    fn axis_scaling_clamps() {
        assert_eq!(scale_axis(-2_048), i16::MIN);
        assert_eq!(scale_axis(2_047), 32_752);
        assert_eq!(scale_axis(i16::MAX), i16::MAX);
    }

    #[test]
    fn trigger_scaling_matches_endpoints() {
        assert_eq!(scale_trigger(0), i16::MIN);
        assert_eq!(scale_trigger(4_095), i16::MAX);
        assert_eq!(scale_trigger(u16::MAX), i16::MAX);
    }
}
