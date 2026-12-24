//! The Zcenery wing's programmer (M9): a class-compliant USB MIDI device named "Zcenery
//! Wing" on the console's side, the master of the RS485 bus on the other. What it does is
//! all in `lc_wing::modules::programmer` (tested on the console with a simulated wing); this file
//! moves bytes. Pins: see the README.
//!
//! New firmware from the console (D193) goes into the bootloader's update area, or over
//! the bus to one fader module.
//!
//! Not here yet: the programmer's own 24-key pad, page keys and encoders (their pins wait
//! for the programmer's board), so the wing only sends fader-module events for now.

#![no_std]
#![no_main]

use core::cell::RefCell;
use embassy_executor::Spawner;
use embassy_futures::join::join5;
use embassy_rp::bind_interrupts;
use embassy_rp::flash::{Blocking, Flash};
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::{UART0, USB};
use embassy_rp::uart::{self, BufferedUart, BufferedUartRx, BufferedUartTx};
use embassy_rp::usb::{self, Driver};
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::channel::Channel;

use embassy_boot_rp::{AlignedBuffer, BlockingFirmwareUpdater, FirmwareUpdaterConfig};
use embassy_rp::watchdog::Watchdog;
use embassy_sync_boot::blocking_mutex::Mutex;
use embassy_sync_boot::blocking_mutex::raw::NoopRawMutex as BootMutex;
use embassy_time::{Duration, Instant, Timer, with_timeout};
use embassy_usb::class::midi::MidiClass;
use embedded_io_async::Read;
use lc_wing::bus::{ANSWER_US, BAUD, Deframer, FRAME, Msg, SLOT_US, SLOTS};
use lc_wing::midi::{Command, Event, Reader};
use lc_wing::modules::programmer::{Programmer, Route};
use lc_wing::update::{Receiver, Reply, Sink, Step};
use lc_wing::usb::{pack, unpack};
use panic_halt as _;
use static_cell::StaticCell;
use zcenery_boot::{Boot, TRIAL_SECS, Trial};

bind_interrupts!(struct Irqs {
    UART0_IRQ => uart::BufferedInterruptHandler<UART0>;
    USBCTRL_IRQ => usb::InterruptHandler<USB>;
});

/// pid.codes' test id, until the wing has a product id of its own.
const VID: u16 = 0x1209;
const PID: u16 = 0x0001;

type Events = Channel<NoopRawMutex, Event, 64>;
type Commands = Channel<NoopRawMutex, Command, 64>;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(embassy_rp::config::Config::default());

    let mut id = [0u8; 8];
    let mut flash = Flash::<_, Blocking, { 2 * 1024 * 1024 }>::new_blocking(p.FLASH);
    flash.blocking_unique_id(&mut id).ok();
    static SERIAL: StaticCell<[u8; 16]> = StaticCell::new();
    let serial = SERIAL.init(hex(id));

    // The bootloader's watchdog runs on: fed below, so a hang restarts the board.
    let mut watchdog = Watchdog::new(p.WATCHDOG);
    watchdog.start(Duration::from_secs(8));
    // Firmware updates (D193) go to the bootloader's update area.
    let flash: Mutex<BootMutex, _> = Mutex::new(RefCell::new(flash));
    let boot_config = FirmwareUpdaterConfig::from_linkerfile_blocking(&flash, &flash);
    let mut aligned = AlignedBuffer([0; 1]);
    let boot = RefCell::new(Boot::new(BlockingFirmwareUpdater::new(
        boot_config,
        &mut aligned.0,
    )));

    // USB MIDI.
    let driver = Driver::new(p.USB, Irqs);
    let mut config = embassy_usb::Config::new(VID, PID);
    config.manufacturer = Some("Bites & Bytes");
    config.product = Some("Zcenery Wing");
    config.serial_number = core::str::from_utf8(serial).ok();
    config.max_power = 100;
    static CONFIG: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL: StaticCell<[u8; 64]> = StaticCell::new();
    let mut builder = embassy_usb::Builder::new(
        driver,
        config,
        CONFIG.init([0; 256]),
        BOS.init([0; 256]),
        &mut [],
        CONTROL.init([0; 64]),
    );
    // One MIDI port each way, 64-byte packets.
    let midi = MidiClass::new(&mut builder, 1, 1, 64);
    let mut device = builder.build();
    let (mut sender, mut receiver) = midi.split();

    // RS485: as on the fader modules, UART0 on GP0/GP1 and DE + /RE on GP2.
    let mut uart_config = uart::Config::default();
    uart_config.baudrate = BAUD;
    static TX: StaticCell<[u8; 64]> = StaticCell::new();
    static RX: StaticCell<[u8; 256]> = StaticCell::new();
    let uart = BufferedUart::new(
        p.UART0,
        p.PIN_0,
        p.PIN_1,
        Irqs,
        TX.init([0; 64]),
        RX.init([0; 256]),
        uart_config,
    );
    let direction = Output::new(p.PIN_2, Level::Low);

    let events = Events::new();
    let commands = Commands::new();

    let to_console = async {
        loop {
            sender.wait_connection().await;
            loop {
                let event = events.receive().await;
                let mut bytes = [0u8; 64];
                let n = event.write(&mut bytes);
                let mut packets = [0u8; 64];
                let mut len = 0;
                pack(&bytes[..n], |packet| {
                    if len + 4 <= packets.len() {
                        packets[len..len + 4].copy_from_slice(&packet);
                        len += 4;
                    }
                });
                if sender.write_packet(&packets[..len]).await.is_err() {
                    break;
                }
            }
        }
    };
    let from_console = async {
        let mut reader = Reader::new();
        loop {
            receiver.wait_connection().await;
            let mut buf = [0u8; 64];
            while let Ok(n) = receiver.read_packet(&mut buf).await {
                for packet in buf[..n].chunks_exact(4) {
                    let packet = [packet[0], packet[1], packet[2], packet[3]];
                    for byte in unpack(&packet) {
                        if let Some(command) = reader.command(*byte) {
                            commands.send(command).await;
                        }
                    }
                }
            }
        }
    };

    let guard = async {
        let start = Instant::now();
        loop {
            watchdog.feed(Duration::from_secs(8));
            // New firmware that hasn't heard from the console in time: back to the old one.
            if boot.borrow().trial() && start.elapsed() > Duration::from_secs(TRIAL_SECS) {
                cortex_m::peripheral::SCB::sys_reset();
            }
            Timer::after(Duration::from_secs(1)).await;
        }
    };

    join5(
        device.run(),
        to_console,
        from_console,
        bus(uart, direction, &events, &commands, &boot),
        guard,
    )
    .await;
}

/// The bus master: ask every module in turn, look for new ones now and then, and carry
/// out the console's commands and firmware steps.
async fn bus<B: Sink + Trial>(
    uart: BufferedUart,
    direction: Output<'_>,
    events: &Events,
    commands: &Commands,
    boot: &RefCell<B>,
) {
    let (tx, rx) = uart.split();
    let mut bus = Bus {
        tx,
        rx,
        direction,
        deframer: Deframer::default(),
        programmer: Programmer::new(),
        receiver: Receiver::new(),
    };
    loop {
        // During an update the bus waits for the console's next step.
        let updating = bus.programmer.updating_module() || bus.receiver.active();
        let command = if updating {
            match with_timeout(Duration::from_secs(10), commands.receive()).await {
                Ok(command) => Some(command),
                Err(_) => {
                    // The console went away halfway: stop; the old firmware stays.
                    bus.update(Step::Abort, events, boot).await;
                    continue;
                }
            }
        } else {
            commands.try_receive().ok()
        };
        if let Some(command) = command {
            // The console talks to us: new firmware works.
            boot.borrow_mut().confirm();
            match command {
                Command::Update(step) => bus.update(step, events, boot).await,
                other => {
                    if let Some(event) = bus.programmer.command(&other) {
                        let _ = events.try_send(event);
                    }
                }
            }
            continue;
        }
        bus.turn(events).await;
    }
}

struct Bus<'d> {
    tx: BufferedUartTx,
    rx: BufferedUartRx,
    direction: Output<'d>,
    deframer: Deframer,
    programmer: Programmer,
    receiver: Receiver,
}

impl Bus<'_> {
    /// One message to the modules and their answers.
    async fn turn(&mut self, events: &Events) {
        let msg = self.programmer.next_msg();
        send(&mut self.tx, &mut self.direction, &msg);
        match msg {
            Msg::Find { .. } => {
                // Every answer in the slots after it.
                let until = Instant::now() + Duration::from_micros(u64::from(SLOTS + 1) * SLOT_US);
                while let Some(heard) = receive(&mut self.rx, &mut self.deframer, until).await {
                    for event in self.programmer.hear(&heard).iter() {
                        let _ = events.try_send(event);
                    }
                }
            }
            Msg::Ask { .. } => {
                let until = Instant::now() + Duration::from_micros(ANSWER_US);
                if let Some(heard) = receive(&mut self.rx, &mut self.deframer, until).await {
                    for event in self.programmer.hear(&heard).iter() {
                        let _ = events.try_send(event);
                    }
                } else if let Some(event) = self.programmer.missed() {
                    let _ = events.try_send(event);
                }
            }
            _ => Timer::after(Duration::from_micros(50)).await,
        }
    }

    /// A firmware step: for the programmer itself or passed to a module.
    async fn update<B: Sink>(&mut self, step: Step, events: &Events, boot: &RefCell<B>) {
        match self.programmer.route(step) {
            Route::Answer(reply) => events.send(Event::Update(reply)).await,
            Route::Here(step) => {
                let reply = self.receiver.step(&mut *boot.borrow_mut(), &step);
                events.send(Event::Update(reply)).await;
                if reply == Reply::Done {
                    // Let the answer reach the console, then restart into the new firmware.
                    Timer::after(Duration::from_millis(300)).await;
                    cortex_m::peripheral::SCB::sys_reset();
                }
            }
            Route::Bus(msg) => {
                send(&mut self.tx, &mut self.direction, &msg);
                if matches!(step, Step::Abort) {
                    return;
                }
                // Writing a flash sector takes a moment.
                let wait = Duration::from_millis(if matches!(step, Step::Begin { .. }) {
                    2000
                } else {
                    400
                });
                let until = Instant::now() + wait;
                while let Some(heard) = receive(&mut self.rx, &mut self.deframer, until).await {
                    if matches!(heard, Msg::Updated { .. }) {
                        for event in self.programmer.hear(&heard).iter() {
                            events.send(event).await;
                        }
                        return;
                    }
                }
                events.send(self.programmer.update_missed()).await;
            }
        }
    }
}

fn send(tx: &mut BufferedUartTx, direction: &mut Output<'_>, msg: &Msg) {
    let mut frame = [0u8; FRAME];
    let len = msg.frame(&mut frame);
    direction.set_high();
    let mut sent = 0;
    while sent < len {
        sent += tx.blocking_write(&frame[sent..len]).unwrap_or(0);
    }
    tx.blocking_flush().ok();
    while tx.busy() {}
    direction.set_low();
}

/// The next whole frame before `until`, if one comes.
async fn receive(rx: &mut BufferedUartRx, deframer: &mut Deframer, until: Instant) -> Option<Msg> {
    let mut byte = [0u8; 1];
    loop {
        let left = until.checked_duration_since(Instant::now())?;
        match with_timeout(left, rx.read(&mut byte)).await {
            Ok(Ok(1)) => {
                if let Some(msg) = deframer.push(byte[0]) {
                    return Some(msg);
                }
            }
            Ok(_) => {}
            Err(_) => return None,
        }
    }
}

/// The Pico's id as 16 hex digits, for the USB serial number.
fn hex(id: [u8; 8]) -> [u8; 16] {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = [0u8; 16];
    for (at, byte) in id.iter().enumerate() {
        out[2 * at] = DIGITS[usize::from(byte >> 4)];
        out[2 * at + 1] = DIGITS[usize::from(byte & 0x0F)];
    }
    out
}
