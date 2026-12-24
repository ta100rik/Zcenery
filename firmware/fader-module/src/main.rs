//! A Zcenery fader module (M9): 4 ALPS motor faders, 12 keys with lights, one Pico, on the
//! wing's RS485 bus. What it does is all in `lc_wing::modules::module` (tested on the console with a
//! simulated wing); this file only reads and drives the hardware. Pins: see the README.
//!
//! Every millisecond: read the faders (MCP3008), touch (MPR121) and keys, then drive the
//! motors (TB6612FNG). Meanwhile: answer the programmer on the bus, show the lights, and
//! take new firmware from the console (D193) into the bootloader's update area.

#![no_std]
#![no_main]

use core::cell::RefCell;

use embassy_boot_rp::{AlignedBuffer, BlockingFirmwareUpdater, FirmwareUpdaterConfig};
use embassy_executor::Spawner;
use embassy_futures::join::join4;
use embassy_rp::bind_interrupts;
use embassy_rp::dma;
use embassy_rp::flash::{Blocking, Flash};
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::i2c::{self, I2c};
use embassy_rp::peripherals::{DMA_CH0, I2C0, PIO0, UART0};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{Grb, PioWs2812, PioWs2812Program};
use embassy_rp::pwm::{self, Pwm};
use embassy_rp::spi::{self, Spi};
use embassy_rp::uart::{self, BufferedUart};
use embassy_rp::watchdog::Watchdog;
use embassy_sync_boot::blocking_mutex::Mutex;
use embassy_sync_boot::blocking_mutex::raw::NoopRawMutex;
use embassy_time::{Duration, Instant, Ticker, Timer};
use embedded_io_async::Read;
use lc_wing::bus::{BAUD, Deframer, FRAME, KIND_FADERS, Msg, SLOT_US};
use lc_wing::modules::module::Module;
use lc_wing::update::{Receiver, Reply, Sink};
use lc_wing::{FADERS, KEYS, TOP, colour};
use panic_halt as _;
use smart_leds::RGB8;
use zcenery_boot::{Boot, TRIAL_SECS, Trial};

bind_interrupts!(struct Irqs {
    UART0_IRQ => uart::BufferedInterruptHandler<UART0>;
    I2C0_IRQ => i2c::InterruptHandler<I2C0>;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

/// The MPR121's I2C address (ADDR pin to ground).
const MPR121: u8 = 0x5A;
/// PWM counter top: 125 MHz / 6250 = 20 kHz, above hearing.
const PWM_TOP: u16 = 6249;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(embassy_rp::config::Config::default());

    // Who we are on the bus: the flash chip's unique id.
    let mut id = [0u8; 8];
    let mut flash = Flash::<_, Blocking, { 2 * 1024 * 1024 }>::new_blocking(p.FLASH);
    flash.blocking_unique_id(&mut id).ok();
    let module = RefCell::new(Module::new(u64::from_be_bytes(id), KIND_FADERS));

    // The bootloader's watchdog runs on: fed below, so a hang restarts the board.
    let mut watchdog = Watchdog::new(p.WATCHDOG);
    watchdog.start(Duration::from_secs(8));
    // Firmware updates (D193) go to the bootloader's update area.
    let flash: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(flash));
    let config = FirmwareUpdaterConfig::from_linkerfile_blocking(&flash, &flash);
    let mut aligned = AlignedBuffer([0; 1]);
    let boot = RefCell::new(Boot::new(BlockingFirmwareUpdater::new(
        config,
        &mut aligned.0,
    )));

    // RS485: UART0 on GP0 (to DI) and GP1 (from RO); GP2 drives DE and /RE together.
    let mut uart_config = uart::Config::default();
    uart_config.baudrate = BAUD;
    static mut TX: [u8; 64] = [0; 64];
    static mut RX: [u8; 256] = [0; 256];
    #[allow(static_mut_refs)]
    // SAFETY: main runs once; these buffers are only ever handed to this UART.
    let (tx_buf, rx_buf) = unsafe { (&mut TX, &mut RX) };
    let uart = BufferedUart::new(p.UART0, p.PIN_0, p.PIN_1, Irqs, tx_buf, rx_buf, uart_config);
    let direction = Output::new(p.PIN_2, Level::Low);

    // Faders: MCP3008 on SPI0 (GP16 MISO, GP18 SCK, GP19 MOSI, GP17 CS).
    let mut spi_config = spi::Config::default();
    spi_config.frequency = 1_000_000;
    let adc = Spi::new_blocking(p.SPI0, p.PIN_18, p.PIN_19, p.PIN_16, spi_config);
    let cs = Output::new(p.PIN_17, Level::High);

    // Touch: MPR121 on I2C0 (GP4 SDA, GP5 SCL), electrodes 0-3 on the fader knobs.
    let mut i2c_config = i2c::Config::default();
    i2c_config.frequency = 400_000;
    let touch = I2c::new_async(p.I2C0, p.PIN_5, p.PIN_4, Irqs, i2c_config);

    // Motors: two TB6612FNG boards, PWMA/PWMB and STBY tied high; each motor's IN1/IN2 on
    // one PWM slice (GP6/7, GP8/9, GP10/11, GP12/13).
    let mut pwm_config = pwm::Config::default();
    pwm_config.top = PWM_TOP;
    let motors = [
        Pwm::new_output_ab(p.PWM_SLICE3, p.PIN_6, p.PIN_7, pwm_config.clone()),
        Pwm::new_output_ab(p.PWM_SLICE4, p.PIN_8, p.PIN_9, pwm_config.clone()),
        Pwm::new_output_ab(p.PWM_SLICE5, p.PIN_10, p.PIN_11, pwm_config.clone()),
        Pwm::new_output_ab(p.PWM_SLICE6, p.PIN_12, p.PIN_13, pwm_config.clone()),
    ];

    // Keys: a 3 × 4 matrix with a diode per key. Rows Go, Flash, Back (GP20-22) are driven
    // high one at a time; columns, one per fader (GP14, GP15, GP26, GP27), read with pull-downs.
    let rows = [
        Output::new(p.PIN_20, Level::Low),
        Output::new(p.PIN_21, Level::Low),
        Output::new(p.PIN_22, Level::Low),
    ];
    let columns = [
        Input::new(p.PIN_14, Pull::Down),
        Input::new(p.PIN_15, Pull::Down),
        Input::new(p.PIN_26, Pull::Down),
        Input::new(p.PIN_27, Pull::Down),
    ];

    // Lights: 12 WS2812B LEDs, one under each key, data on GP28.
    let Pio {
        mut common, sm0, ..
    } = Pio::new(p.PIO0, Irqs);
    let program = PioWs2812Program::new(&mut common);
    let leds =
        PioWs2812::<_, 0, KEYS, Grb>::new(&mut common, sm0, p.DMA_CH0, Irqs, p.PIN_28, &program);

    join4(
        bus(&module, &boot, uart, direction),
        hardware(
            &module,
            Hardware {
                adc,
                cs,
                touch,
                motors,
                rows,
                columns,
            },
        ),
        lights(&module, leds),
        guard(&boot, watchdog),
    )
    .await;
}

struct Hardware<'d> {
    adc: Spi<'d, embassy_rp::peripherals::SPI0, spi::Blocking>,
    cs: Output<'d>,
    touch: I2c<'d, I2C0, i2c::Async>,
    motors: [Pwm<'d>; FADERS],
    rows: [Output<'d>; 3],
    columns: [Input<'d>; 4],
}

/// Feeds the watchdog. New firmware on trial that hasn't reached the programmer in time
/// restarts, and the bootloader goes back to the old firmware.
async fn guard(boot: &RefCell<impl Trial>, mut watchdog: Watchdog) {
    let start = Instant::now();
    loop {
        watchdog.feed(Duration::from_secs(8));
        if boot.borrow().trial() && start.elapsed() > Duration::from_secs(TRIAL_SECS) {
            cortex_m::peripheral::SCB::sys_reset();
        }
        Timer::after(Duration::from_secs(1)).await;
    }
}

/// Answers the programmer: every frame it hears, in its slot after a Find, and firmware
/// update steps.
async fn bus<B: Sink + Trial>(
    module: &RefCell<Module>,
    boot: &RefCell<B>,
    uart: BufferedUart,
    mut direction: Output<'_>,
) {
    let (mut tx, mut rx) = uart.split();
    let mut deframer = Deframer::default();
    let mut receiver = Receiver::new();
    let mut buf = [0u8; 32];
    let mut frame = [0u8; FRAME];
    loop {
        let Ok(count) = rx.read(&mut buf).await else {
            continue;
        };
        for byte in &buf[..count] {
            let Some(msg) = deframer.push(*byte) else {
                continue;
            };
            let step = module.borrow().update_step(&msg);
            let (answer, slot) = if let Some(step) = step {
                let reply = receiver.step(&mut *boot.borrow_mut(), &step);
                let Some(address) = module.borrow().address() else {
                    continue;
                };
                (Msg::Updated { address, reply }, 0)
            } else {
                let Some(reply) = module.borrow_mut().hear(&msg) else {
                    continue;
                };
                (reply.msg, reply.slot)
            };
            // Talking to the programmer: new firmware works.
            if module.borrow().address().is_some() {
                boot.borrow_mut().confirm();
            }
            if slot > 0 {
                Timer::after(Duration::from_micros(u64::from(slot) * SLOT_US)).await;
            }
            let len = answer.frame(&mut frame);
            direction.set_high();
            let mut sent = 0;
            while sent < len {
                sent += tx.blocking_write(&frame[sent..len]).unwrap_or(0);
            }
            tx.blocking_flush().ok();
            while tx.busy() {}
            direction.set_low();
            // Installed: restart into it (the bootloader starts it on trial).
            if matches!(
                answer,
                Msg::Updated {
                    reply: Reply::Done,
                    ..
                }
            ) {
                Timer::after(Duration::from_millis(20)).await;
                cortex_m::peripheral::SCB::sys_reset();
            }
        }
    }
}

/// The 1 kHz loop: sense, then drive the motors.
async fn hardware(module: &RefCell<Module>, mut hw: Hardware<'_>) {
    // MPR121: stop, touch/release thresholds for electrodes 0-3, then run those 4 with
    // baseline tracking.
    let _ = hw.touch.write_async(MPR121, [0x80, 0x63]).await;
    let _ = hw.touch.write_async(MPR121, [0x5E, 0x00]).await;
    for electrode in 0..FADERS as u8 {
        let _ = hw
            .touch
            .write_async(MPR121, [0x41 + 2 * electrode, 12])
            .await;
        let _ = hw
            .touch
            .write_async(MPR121, [0x42 + 2 * electrode, 6])
            .await;
    }
    let _ = hw
        .touch
        .write_async(MPR121, [0x5E, 0x80 | FADERS as u8])
        .await;

    let mut ticker = Ticker::every(Duration::from_millis(1));
    loop {
        let faders = core::array::from_fn(|channel| read_fader(&mut hw, channel));
        let mut status = [0u8; 2];
        let touched = match hw.touch.write_read_async(MPR121, [0x00], &mut status).await {
            Ok(()) => status[0] & 0x0F,
            Err(_) => 0,
        };
        let keys = scan_keys(&mut hw).await;
        let power = {
            let mut module = module.borrow_mut();
            module.sense(faders, touched, keys);
            module.drive(1)
        };
        for (motor, power) in hw.motors.iter_mut().zip(power) {
            set_motor(motor, power);
        }
        ticker.next().await;
    }
}

/// One fader from the MCP3008 (10 bits), as 0..=TOP.
fn read_fader(hw: &mut Hardware<'_>, channel: usize) -> u16 {
    let channel = channel as u8;
    // Start bit, then single-ended + the channel in the next byte's top nibble.
    let mut data = [0x01, (0x08 | (channel & 7)) << 4, 0];
    hw.cs.set_low();
    let ok = hw.adc.blocking_transfer_in_place(&mut data).is_ok();
    hw.cs.set_high();
    if !ok {
        return 0;
    }
    let raw = (u16::from(data[1] & 0x03) << 8) | u16::from(data[2]);
    // 10 bits to 14.
    ((raw << 4) | (raw >> 6)).min(TOP)
}

/// The keys as bits: fader `f`'s key `k` (Go 0, Flash 1, Back 2) is bit `f × 3 + k`.
async fn scan_keys(hw: &mut Hardware<'_>) -> u16 {
    let mut keys = 0u16;
    for (key, row) in hw.rows.iter_mut().enumerate() {
        row.set_high();
        Timer::after(Duration::from_micros(5)).await;
        for (fader, column) in hw.columns.iter().enumerate() {
            if column.is_high() {
                keys |= 1 << (fader * 3 + key);
            }
        }
        row.set_low();
    }
    keys
}

/// Motor power in thousandths (+ is up) as PWM on IN1 (up) or IN2 (down).
fn set_motor(motor: &mut Pwm<'_>, power: i16) {
    let duty = u32::from(power.unsigned_abs().min(1000)) * u32::from(PWM_TOP + 1) / 1000;
    let duty = duty as u16;
    let mut config = pwm::Config::default();
    config.top = PWM_TOP;
    (config.compare_a, config.compare_b) = if power > 0 { (duty, 0) } else { (0, duty) };
    motor.set_config(&config);
}

/// Shows the key lights the programmer asked for, 50 times a second.
async fn lights(module: &RefCell<Module>, mut leds: PioWs2812<'_, PIO0, 0, KEYS, Grb>) {
    let mut ticker = Ticker::every(Duration::from_millis(20));
    loop {
        let lights = module.borrow().lights;
        let colours = lights.map(|light| {
            let [r, g, b] = colour::rgb(light);
            RGB8 { r, g, b }
        });
        leds.write(&colours).await;
        ticker.next().await;
    }
}
