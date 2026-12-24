//! What a fader or key module does on the bus, without the hardware: the firmware feeds it
//! what the faders, touch and keys read and drives the motors it asks for; the simulated
//! wing in the console's tests runs the very same code.

use crate::bus::{ALL, FREE, KIND_FADERS, Msg, slot};
use crate::modules::keys::Debounce;
use crate::modules::motor::Motor;
use crate::update::Step;
use crate::{FADERS, KEYS};

/// One module.
#[derive(Clone, Debug)]
pub struct Module {
    pub serial: u64,
    pub kind: u8,
    address: Option<u8>,
    motors: [Motor; FADERS],
    /// What the keys' lights should show (0 off).
    pub lights: [u8; KEYS],
    faders: [u16; FADERS],
    touched: u8,
    keys: Debounce,
    down: u16,
}

/// A reply and when to send it: right away, or in a slot after [`Msg::Find`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub msg: Msg,
    /// Slots to wait first (0: answer now).
    pub slot: u8,
}

impl Module {
    #[must_use]
    pub const fn new(serial: u64, kind: u8) -> Self {
        Self {
            serial,
            kind,
            address: None,
            motors: [Motor::new(); FADERS],
            lights: [0; KEYS],
            faders: [0; FADERS],
            touched: 0,
            keys: Debounce::new(),
            down: 0,
        }
    }

    #[must_use]
    pub const fn address(&self) -> Option<u8> {
        self.address
    }

    /// What the hardware reads now, every millisecond: fader positions (0..=TOP), touch
    /// bits and the raw keys.
    pub fn sense(&mut self, faders: [u16; FADERS], touched: u8, raw_keys: u16) {
        self.faders = faders;
        self.touched = touched;
        self.down = self.keys.scan(raw_keys);
    }

    /// The motors' power for the next `ms` (thousandths, + is up).
    pub fn drive(&mut self, ms: u32) -> [i16; FADERS] {
        if self.kind != KIND_FADERS {
            return [0; FADERS];
        }
        core::array::from_fn(|at| {
            self.motors[at].step(self.faders[at], self.touched & (1 << at) != 0, ms)
        })
    }

    /// A firmware update step for this module (D193): the board hands it to its
    /// [`crate::update::Receiver`] and answers with [`Msg::Updated`].
    #[must_use]
    pub fn update_step(&self, msg: &Msg) -> Option<Step> {
        match *msg {
            Msg::Update { address, step } if Some(address) == self.address => Some(step),
            _ => None,
        }
    }

    /// A message from the programmer; gives the reply, if any.
    pub fn hear(&mut self, msg: &Msg) -> Option<Reply> {
        match *msg {
            Msg::Find { round } if self.address.is_none() => Some(Reply {
                msg: Msg::Here {
                    serial: self.serial,
                    kind: self.kind,
                },
                slot: slot(self.serial, round) + 1,
            }),
            Msg::Address { serial, address } if serial == self.serial && address != ALL => {
                self.address = Some(address);
                None
            }
            Msg::Ask {
                address,
                motors,
                lights,
            } if Some(address) == self.address => {
                for (motor, target) in self.motors.iter_mut().zip(motors) {
                    // A target the motor already had (or reached) is no new order.
                    if target == FREE {
                        motor.go_to(None);
                    } else if Some(target) != motor.last_order() {
                        motor.go_to(Some(target));
                    }
                }
                self.lights = lights;
                Some(Reply {
                    msg: Msg::State {
                        address,
                        faders: self.faders,
                        touched: self.touched,
                        keys: self.down,
                    },
                    slot: 0,
                })
            }
            _ => None,
        }
    }
}
