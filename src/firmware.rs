mod usb_in;

use core::{
    cell::{Cell, RefCell},
    task::Poll,
};

use embassy_futures::{
    join::{join, join4},
    poll_once,
    select::select,
};
use embassy_rp::{
    Peri,
    adc::{Adc, Blocking, Channel, Config as AdcConfig},
    bind_interrupts,
    gpio::{AnyPin, Input, Level, Output, Pull},
    peripherals::{ADC, DMA_CH0, PIN_0, PIN_1, PIN_24, PIN_25, PIN_26, PIO0, USB},
    pio::{self, Pio},
    pio_programs::ws2812::{Grb, PioWs2812, PioWs2812Program},
    usb::{Driver as UsbDriver, InterruptHandler as UsbInterruptHandler},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Instant, Timer};
use embassy_usb::{
    Builder, Config as UsbConfig, Handler as UsbHandler, UsbVersion,
    class::hid::{
        Config as HidConfig, HidBootProtocol, HidReaderWriter, HidSubclass, HidWriter, ReportId,
        RequestHandler, State as HidState,
    },
    control::OutResponse,
};
use smart_leds::RGB8;

use crate::{
    BUTTON_ASSIGNMENTS, BUTTON_INPUT_COUNT, REPORT_PERIOD_US, TRIGGER_CALIBRATION, device_config,
    hid_output::control_output_report,
    input::{Debouncer, calibrate_trigger},
    player_slot_is_correct, rgb_channels, usb_serial_number,
};
use sinput_hid::{
    Buttons, ConnectionStatus, GamepadInput, Hooks, INPUT_REPORT_LEN, OutputCommand,
    OutputReportStatus, Power, Sinput,
    descriptors::{
        DEFAULT_PRODUCT_ID, DEFAULT_VENDOR_ID, HID_REPORT_DESCRIPTOR, INPUT_REPORT_ID,
        OUTPUT_REPORT_ID, OUTPUT_REPORT_LEN,
    },
};

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => UsbInterruptHandler<USB>;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => embassy_rp::dma::InterruptHandler<DMA_CH0>;
});

const USB_PACKET_SIZE: usize = 64;
const _: () = assert!(INPUT_REPORT_LEN == USB_PACKET_SIZE);

// WS2812B-V5/V6 receivers need more than 280 us of low time to latch.
// Also covers SK6812 variants. Delay after the driver's write (the 55 us
// built into that driver already outlasts this single 30 us pixel frame).
const RGB_RESET_GAP_US: u64 = 350;

static RGB_LED: Signal<CriticalSectionRawMutex, [u8; 3]> = Signal::new();

/// Board resources shared by the Pico and Pico 2 firmware entry points.
pub struct BoardPeripherals {
    pub usb: Peri<'static, USB>,
    pub pio: Peri<'static, PIO0>,
    pub dma: Peri<'static, DMA_CH0>,
    pub correct_slot_led: Peri<'static, PIN_0>,
    pub rgb_led: Peri<'static, PIN_1>,
    pub vbus_sense: Peri<'static, PIN_24>,
    pub watchdog_led: Peri<'static, PIN_25>,
    pub adc: Peri<'static, ADC>,
    pub left_trigger: Peri<'static, PIN_26>,
    // Pass additional ADC pins separately with their concrete pin types.
    pub buttons: [Peri<'static, AnyPin>; BUTTON_INPUT_COUNT],
}

struct Board<'d> {
    buttons: [Input<'d>; BUTTON_INPUT_COUNT],
    switches: Debouncer,
    correct_slot_led: Output<'d>,
    slot_lit: bool,
    rgb: [u8; 3],
    adc: Adc<'d, Blocking>,
    left_trigger: Channel<'d>,
}

impl Board<'_> {
    fn raw_buttons(&self) -> Buttons {
        let mut buttons = Buttons::default();
        for (input, button) in self.buttons.iter().zip(BUTTON_ASSIGNMENTS) {
            buttons.set(button, input.is_low());
        }

        buttons
    }

    fn sample_switches(&mut self) {
        self.switches.sample(self.raw_buttons());
    }

    fn show_indicators(&mut self, visible: bool) {
        self.correct_slot_led
            .set_level(Level::from(visible && self.slot_lit));
        RGB_LED.signal(if visible { self.rgb } else { [0; 3] });
    }
}

impl Hooks for Board<'_> {
    fn read_power(&mut self) -> Option<Power> {
        Some(Power {
            charge_percent: 100,
            connection_status: ConnectionStatus::PluggedNoBattery,
        })
    }

    fn read_input(&mut self) -> Option<GamepadInput> {
        let buttons = self.switches.buttons();
        let raw = self.adc.blocking_read(&mut self.left_trigger).unwrap_or(0);
        defmt::trace!("GP26 ADC {=u16}", raw);
        let left_trigger = calibrate_trigger(raw, TRIGGER_CALIBRATION);
        Some(GamepadInput {
            buttons,
            left_trigger,
            ..GamepadInput::default()
        })
    }

    fn set_player_leds(&mut self, player_number: u8) {
        self.slot_lit = player_slot_is_correct(player_number);
        self.correct_slot_led.set_level(Level::from(self.slot_lit));
    }

    fn set_joystick_rgb(&mut self, rgb: u32) {
        self.rgb = rgb_channels(rgb);
        RGB_LED.signal(self.rgb);
    }
}

struct Controller<'d> {
    // USB callbacks and report generation borrow the engine within a single task.
    sinput: RefCell<Sinput<Board<'d>>>,
    vbus_present: Cell<bool>,
    configured: Cell<bool>,
    suspended: Cell<bool>,
    last_packet_was_state: Cell<bool>,
    panel_changed: Signal<CriticalSectionRawMutex, ()>,
}

impl<'d> Controller<'d> {
    fn new(board: Board<'d>, identity: [u8; 6]) -> Self {
        Self {
            sinput: RefCell::new(Sinput::new(device_config(identity), board)),
            vbus_present: Cell::new(false),
            configured: Cell::new(false),
            suspended: Cell::new(false),
            last_packet_was_state: Cell::new(false),
            panel_changed: Signal::new(),
        }
    }

    fn active(&self) -> bool {
        self.configured.get() && !self.suspended.get()
    }

    fn refresh_panel(&self) {
        if self.active() {
            let mut device = self.sinput.borrow_mut();
            let board = device.hooks_mut();
            let buttons = board.raw_buttons();
            board.switches.seed(buttons);
        }
        self.panel_changed.signal(());
    }

    fn expire_state(&self) {
        // A queued capabilities reply remains valid across suspend.
        if self.last_packet_was_state.get() {
            usb_in::expire_state();
        }
    }

    fn send_report(&self, writer: &mut InputWriter<'_>) {
        let mut device = self.sinput.borrow_mut();
        self.expire_state();
        // One 64-byte packet, no ZLP. On the RP driver Pending means
        // no bytes were queued. Never wait with a sampled button state.
        device.try_send_input_report(|report| {
            let sent = matches!(poll_once(writer.write(report)), Poll::Ready(Ok(())));
            if sent {
                self.last_packet_was_state.set(report[0] == INPUT_REPORT_ID);
            }
            sent
        });
    }

    fn end_usb_session(&self) {
        self.configured.set(false);
        // A bus reset can end suspend without a resume callback.
        self.suspended.set(false);
        self.last_packet_was_state.set(false);
        self.sinput.borrow_mut().reset_session();
        self.refresh_panel();
    }
}

struct HidRequestHandler<'a, 'd> {
    controller: &'a Controller<'d>,
    on_control_pipe: bool,
}

struct UsbEventHandler<'a, 'd> {
    controller: &'a Controller<'d>,
}

impl UsbHandler for UsbEventHandler<'_, '_> {
    fn enabled(&mut self, enabled: bool) {
        if enabled {
            defmt::debug!("USB enabled");
        } else {
            self.controller.end_usb_session();
            defmt::debug!("USB disabled");
        }
    }

    fn reset(&mut self) {
        self.controller.end_usb_session();
        defmt::debug!("USB bus reset");
    }

    fn suspended(&mut self, suspended: bool) {
        if self.controller.suspended.replace(suspended) == suspended {
            return;
        }
        if suspended {
            self.controller.expire_state();
        }
        self.controller
            .sinput
            .borrow_mut()
            .hooks_mut()
            .show_indicators(!suspended);
        self.controller.refresh_panel();
    }

    fn configured(&mut self, configured: bool) {
        if configured && self.controller.vbus_present.get() {
            self.controller.configured.set(true);
            self.controller.refresh_panel();
            defmt::info!("SINPUT USB configured");
        } else {
            self.controller.end_usb_session();
            defmt::info!("SINPUT USB configuration cleared");
        }
    }
}

fn make_usb_config(serial_number: &str) -> UsbConfig<'_> {
    let mut config = UsbConfig::new(DEFAULT_VENDOR_ID, DEFAULT_PRODUCT_ID);
    config.bcd_usb = UsbVersion::Two;
    config.device_class = 0;
    config.device_sub_class = 0;
    config.device_protocol = 0;
    config.device_release = 0x0210;
    config.max_packet_size_0 = 64;
    config.manufacturer = Some("FIRST");
    config.product = Some("Button Board");
    config.serial_number = Some(serial_number);
    config.composite_with_iads = false;
    config.max_power = 350;
    config
}

async fn run_watchdog_led(led: &mut Output<'_>) {
    loop {
        led.set_high();
        Timer::after(Duration::from_secs(5)).await;
        led.set_low();
        Timer::after(Duration::from_secs(1)).await;
    }
}

type InputWriter<'d> = HidWriter<'d, UsbDriver<'d, USB>, USB_PACKET_SIZE>;

async fn run_input(controller: &Controller<'_>, writer: &mut InputWriter<'_>) {
    let scan = Duration::from_millis(1);
    let period = Duration::from_micros(u64::from(REPORT_PERIOD_US));
    let mut next_scan = Instant::now();
    let mut next_report = next_scan;

    loop {
        let now = Instant::now();
        controller.sinput.borrow_mut().hooks_mut().sample_switches();
        if now >= next_report {
            controller.send_report(writer);
            next_report += period;
            if next_report <= now {
                next_report = now + period;
            }
        }

        next_scan += scan;
        if next_scan <= now {
            // Missed samples cannot count towards debounce.
            next_scan = now + scan;
        }
        Timer::at(next_scan).await;
    }
}

async fn run_panel(controller: &Controller<'_>, mut writer: InputWriter<'_>, mut led: Output<'_>) {
    loop {
        controller.panel_changed.reset();
        if controller.suspended.get() {
            led.set_low();
            controller.panel_changed.wait().await;
        } else {
            let awake = async {
                if controller.active() {
                    join(
                        run_watchdog_led(&mut led),
                        run_input(controller, &mut writer),
                    )
                    .await;
                } else {
                    run_watchdog_led(&mut led).await;
                }
            };
            select(controller.panel_changed.wait(), awake).await;
        }
    }
}

impl RequestHandler for HidRequestHandler<'_, '_> {
    fn get_report(&mut self, id: ReportId, buf: &mut [u8]) -> Option<usize> {
        let ReportId::In(id) = id else {
            return None;
        };
        if !self.controller.active() {
            return None;
        }
        self.controller
            .sinput
            .borrow_mut()
            .get_input_report(id, buf)
    }

    fn set_report(&mut self, id: ReportId, data: &[u8]) -> OutResponse {
        if !matches!(id, ReportId::Out(OUTPUT_REPORT_ID)) || !self.controller.active() {
            return OutResponse::Rejected;
        }

        let mut framed = [0; OUTPUT_REPORT_LEN];
        let report = if self.on_control_pipe {
            control_output_report(data, &mut framed)
        } else {
            (!data.is_empty()).then_some(data)
        };
        let Some(report) = report else {
            return OutResponse::Rejected;
        };

        let status = self
            .controller
            .sinput
            .borrow_mut()
            .handle_output_report(report);
        match status {
            Ok(OutputReportStatus::Handled(command)) => log_output_command(command),
            Ok(OutputReportStatus::Ignored) => {
                defmt::debug!("Ignored unknown SINPUT output report");
            }
            Err(error) => defmt::warn!(
                "Short SINPUT output command {=u8:x}: needed {=usize}, got {=usize}",
                error.command,
                error.needed,
                error.actual
            ),
        }
        OutResponse::Accepted
    }
}

/// Runs the board-independent Embassy USB and SINPUT application.
pub async fn run(hardware: BoardPeripherals, identity: [u8; 6]) {
    let serial_bytes = usb_serial_number(identity);
    let serial_number = core::str::from_utf8(&serial_bytes).unwrap_or("000000000000");

    let board = Board {
        buttons: hardware.buttons.map(|pin| Input::new(pin, Pull::Up)),
        switches: Debouncer::default(),
        correct_slot_led: Output::new(hardware.correct_slot_led, Level::Low),
        slot_lit: false,
        rgb: [0; 3],
        adc: Adc::new_blocking(hardware.adc, AdcConfig::default()),
        // Keep the trigger released when no potentiometer is wired.
        left_trigger: Channel::new_pin(hardware.left_trigger, Pull::Down),
    };
    let controller = Controller::new(board, identity);

    let Pio {
        mut common, sm0, ..
    } = Pio::new(hardware.pio, Irqs);
    let ws2812_program = PioWs2812Program::new(&mut common);
    let mut ws2812 = PioWs2812::<_, 0, 1, Grb>::new(
        &mut common,
        sm0,
        hardware.dma,
        Irqs,
        hardware.rgb_led,
        &ws2812_program,
    );

    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    let mut msos_descriptor = [0; 256];
    let mut control_buffer = [0; USB_PACKET_SIZE];
    let mut hid_state = HidState::new();
    let mut usb_event_handler = UsbEventHandler {
        controller: &controller,
    };
    let mut control_handler = HidRequestHandler {
        controller: &controller,
        on_control_pipe: true,
    };

    let mut builder = Builder::new(
        UsbDriver::new(hardware.usb, Irqs),
        make_usb_config(serial_number),
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut msos_descriptor,
        &mut control_buffer,
    );
    builder.handler(&mut usb_event_handler);
    let hid_config = HidConfig {
        report_descriptor: &HID_REPORT_DESCRIPTOR,
        request_handler: Some(&mut control_handler),
        poll_ms: 1,
        max_packet_size: 64,
        hid_subclass: HidSubclass::No,
        hid_boot_protocol: HidBootProtocol::None,
    };
    let hid = HidReaderWriter::<_, USB_PACKET_SIZE, USB_PACKET_SIZE>::new(
        &mut builder,
        &mut hid_state,
        hid_config,
    );
    let mut usb = builder.build();
    let (reader, writer) = hid.split();

    let vbus_fut = async {
        let mut vbus = Input::new(hardware.vbus_sense, Pull::None);
        loop {
            vbus.wait_for_high().await;
            controller.vbus_present.set(true);
            vbus.wait_for_low().await;
            // The RP USB driver does not report VBUS removal.
            controller.vbus_present.set(false);
            controller.end_usb_session();
        }
    };
    let usb_fut = join(vbus_fut, usb.run());
    let output_fut = async {
        let mut endpoint_output_handler = HidRequestHandler {
            controller: &controller,
            on_control_pipe: false,
        };
        reader.run(true, &mut endpoint_output_handler).await;
    };
    let rgb_fut = async {
        ws2812.write(&[RGB8::default()]).await;
        loop {
            Timer::after_micros(RGB_RESET_GAP_US).await;
            let [r, g, b] = RGB_LED.wait().await;
            ws2812.write(&[RGB8::new(r, g, b)]).await;
        }
    };
    let panel_fut = run_panel(
        &controller,
        writer,
        Output::new(hardware.watchdog_led, Level::Low),
    );

    join4(usb_fut, panel_fut, output_fut, rgb_fut).await;
}

fn log_output_command(command: OutputCommand) {
    match command {
        OutputCommand::Haptics => defmt::debug!("Applied SINPUT haptics command"),
        OutputCommand::Rumble => defmt::debug!("Applied SINPUT rumble command"),
        OutputCommand::FeaturesRequested => defmt::debug!("SINPUT features requested"),
        OutputCommand::PlayerLeds => defmt::debug!("Applied SINPUT player LED command"),
        OutputCommand::JoystickRgb => defmt::debug!("Applied SINPUT joystick RGB command"),
    }
}
