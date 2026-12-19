//! Expire the single IN packet already handed to the RP USB controller.
//! embassy-rp 0.10 completes `write()` when the packet is armed. Dropping
//! the future alone can only discard a sample still waiting for space.

use embassy_rp::pac::{SYSINFO, USB, USB_DPRAM};
use embassy_time::{Duration, Instant};

// Our only interface is HID. embassy-rp allocates the first non-control
// endpoint in each direction, with one buffer and no software PID cache.
const HID_IN: usize = 1;

pub(super) fn expire_state() {
    let buffer = USB_DPRAM.ep_in_buffer_control(HID_IN);
    if !buffer.read().available(0) {
        return;
    }

    // RP2040-E2: B0/B1 cannot reliably abort. Never race the controller
    // by changing a buffer it still owns on those early chips.
    let chip = SYSINFO.chip_id().read();
    if chip.part() == 2 && chip.revision() < 2 {
        return;
    }

    // No other code uses EP_ABORT. The USB interrupt only acknowledges
    // completions and wakes the executor. All IN writes run in this task.
    // Clear any late completion of a previous timed-out abort first.
    USB.ep_abort_done().write(|w| w.set_ep_in(HID_IN, true));
    USB.ep_abort().modify(|w| w.set_ep_in(HID_IN, true));
    let start = Instant::now();
    while !USB.ep_abort_done().read().ep_in(HID_IN) {
        // Bound the wait even if the USB engine stops responding.
        if start.elapsed() >= Duration::from_micros(100) {
            USB.ep_abort().modify(|w| w.set_ep_in(HID_IN, false));
            USB.ep_abort_done().write(|w| w.set_ep_in(HID_IN, true));
            defmt::warn!("USB IN abort timed out");
            return;
        }
    }

    // The host may have fetched the packet while the abort was starting.
    // Rewind the toggle only if the controller still had an unsent packet.
    // The driver flips the stored PID before arming the next write.
    let status = buffer.read();
    if status.available(0) {
        buffer.write(|w| {
            w.set_pid(0, !status.pid(0));
            w.set_stall(status.stall());
        });
    }
    USB.ep_abort_done().write(|w| w.set_ep_in(HID_IN, true));
    USB.ep_abort().modify(|w| w.set_ep_in(HID_IN, false));
}
