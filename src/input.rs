use sinput_hid::Buttons;

// Five consecutive samples at 1 ms intervals span 4 ms. Each bit has an
// independent history, so bouncing on one input cannot delay the others.
const SAMPLES: usize = 5;

#[derive(Default)]
pub(crate) struct Debouncer {
    history: [u32; SAMPLES],
    stable: u32,
}

impl Debouncer {
    // Start each USB session (and resume) from the physical switch positions.
    pub(crate) fn seed(&mut self, buttons: Buttons) {
        self.stable = buttons.bits();
        self.history.fill(self.stable);
    }

    pub(crate) fn sample(&mut self, buttons: Buttons) {
        self.history.rotate_left(1);
        self.history[SAMPLES - 1] = buttons.bits();
        let mut all_pressed = u32::MAX;
        let mut any_pressed = 0;
        for sample in self.history {
            all_pressed &= sample;
            any_pressed |= sample;
        }
        self.stable = (self.stable & any_pressed) | all_pressed;
    }

    pub(crate) fn buttons(&self) -> Buttons {
        Buttons::from_bits(self.stable)
    }
}

// Interpolate each half independently, with integer rounding and end stops.
pub(crate) fn calibrate_trigger(raw: u16, [low, center, high]: [u16; 3]) -> u16 {
    let (start, end, offset, span) = if raw < center {
        (low, center, 0, 2_048)
    } else {
        (center, high, 2_048, 2_047)
    };
    let distance = u32::from(raw.clamp(start, end) - start);
    let width = u32::from(end - start);
    let scaled = (distance * span + width / 2) / width;
    offset + u16::try_from(scaled).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_both_edges_independently() {
        let mut filter = Debouncer::default();
        for bits in [3, 2, 3, 2] {
            filter.sample(Buttons::from_bits(bits));
            assert_eq!(filter.buttons().bits(), 0);
        }
        filter.sample(Buttons::from_bits(3));
        assert_eq!(filter.buttons().bits(), 2);
        for bits in [1, 3, 1, 3] {
            filter.sample(Buttons::from_bits(bits));
        }
        assert_eq!(filter.buttons().bits(), 3);
        for _ in 0..4 {
            filter.sample(Buttons::from_bits(0));
            assert_eq!(filter.buttons().bits(), 3);
        }
        filter.sample(Buttons::from_bits(0));
        assert_eq!(filter.buttons().bits(), 0);
    }

    #[test]
    fn resume_discards_old_presses_and_partial_transitions() {
        let mut filter = Debouncer::default();
        filter.seed(Buttons::from_bits(1));
        for _ in 0..4 {
            filter.sample(Buttons::from_bits(3));
        }
        filter.seed(Buttons::from_bits(4));
        assert_eq!(filter.buttons().bits(), 4);
        filter.sample(Buttons::from_bits(6));
        assert_eq!(filter.buttons().bits(), 4);
    }

    #[test]
    fn trigger_has_an_identity_default_and_monotonic_calibration() {
        let calibration = [20, 1_949, 4_060];
        let mut last = 0;
        for raw in 0..=4_095 {
            assert_eq!(calibrate_trigger(raw, [0, 2_048, 4_095]), raw);
            let value = calibrate_trigger(raw, calibration);
            assert!((last..=4_095).contains(&value));
            last = value;
        }
        for (raw, expected) in [
            (0, 0),
            (20, 0),
            (1_949, 2_048),
            (4_060, 4_095),
            (4_095, 4_095),
        ] {
            assert_eq!(calibrate_trigger(raw, calibration), expected);
        }
    }
}
