//! The bootloader's update area as an [`lc_wing::update::Sink`] (D193), shared by the
//! fader module and the programmer.

#![no_std]

use embassy_boot_rp::{BlockingFirmwareUpdater, State};
use embedded_storage::nor_flash::NorFlash;
use lc_wing::update::{FlashError, Sink};

/// How long new firmware may run on trial before it must have confirmed itself.
pub const TRIAL_SECS: u64 = 60;

/// The update area and the bootloader's state.
pub struct Boot<'d, DFU: NorFlash, STATE: NorFlash> {
    updater: BlockingFirmwareUpdater<'d, DFU, STATE>,
    trial: bool,
}

impl<'d, DFU: NorFlash, STATE: NorFlash> Boot<'d, DFU, STATE> {
    pub fn new(mut updater: BlockingFirmwareUpdater<'d, DFU, STATE>) -> Self {
        let trial = matches!(updater.get_state(), Ok(State::Swap));
        Self { updater, trial }
    }
}

/// New firmware on trial: it confirms itself once it reached the console or programmer.
pub trait Trial {
    /// Running new firmware that hasn't confirmed itself yet.
    fn trial(&self) -> bool;
    /// This firmware works: keep it.
    fn confirm(&mut self);
}

impl<DFU: NorFlash, STATE: NorFlash> Trial for Boot<'_, DFU, STATE> {
    fn trial(&self) -> bool {
        self.trial
    }

    fn confirm(&mut self) {
        if self.trial && self.updater.mark_booted().is_ok() {
            self.trial = false;
        }
    }
}

impl<DFU: NorFlash, STATE: NorFlash> Sink for Boot<'_, DFU, STATE> {
    fn prepare(&mut self, _size: u32) -> Result<(), FlashError> {
        // Sectors are erased as they are written; new firmware is only taken once the
        // running one confirmed itself.
        if self.trial { Err(FlashError) } else { Ok(()) }
    }

    fn write(&mut self, offset: u32, data: &[u8]) -> Result<(), FlashError> {
        self.updater
            .write_firmware(offset as usize, data)
            .map_err(|_| FlashError)
    }

    fn install(&mut self) -> Result<(), FlashError> {
        self.updater.mark_updated().map_err(|_| FlashError)
    }
}
