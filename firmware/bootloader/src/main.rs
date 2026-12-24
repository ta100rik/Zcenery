//! The wing's bootloader (D193), on every Pico before the firmware. It starts the
//! firmware; after an update it swaps the new firmware in and starts it on trial. If the
//! new firmware doesn't confirm itself (it crashes, hangs and the watchdog bites, or it
//! can't reach the programmer or the console), the next start swaps the old one back.
//! A swap survives a power cut halfway.

#![no_std]
#![no_main]

use core::cell::RefCell;

use cortex_m_rt::{entry, exception};
use embassy_boot_rp::{BootLoader, BootLoaderConfig, WatchdogFlash};
use embassy_sync_boot::blocking_mutex::Mutex;
use embassy_sync_boot::blocking_mutex::raw::NoopRawMutex;
use embassy_time::Duration;

const FLASH_SIZE: usize = 2 * 1024 * 1024;

#[entry]
fn main() -> ! {
    let p = embassy_rp::init(embassy_rp::config::Config::default());
    // The watchdog keeps running into the firmware, which must feed it.
    let flash = WatchdogFlash::<FLASH_SIZE>::start(p.FLASH, p.WATCHDOG, Duration::from_secs(8));
    let flash: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(flash));
    let config = BootLoaderConfig::from_linkerfile_blocking(&flash, &flash, &flash);
    let active = config.active.offset();
    let loader: BootLoader = BootLoader::prepare(config);
    // SAFETY: the active partition holds a firmware linked for that address.
    unsafe { loader.load(embassy_rp::flash::FLASH_BASE as u32 + active) }
}

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = ".HardFault.user"))]
unsafe extern "C" fn HardFault() {
    cortex_m::peripheral::SCB::sys_reset();
}

#[exception]
unsafe fn DefaultHandler(_: i16) -> ! {
    cortex_m::peripheral::SCB::sys_reset();
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    cortex_m::peripheral::SCB::sys_reset();
}
