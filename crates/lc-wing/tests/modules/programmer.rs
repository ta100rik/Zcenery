use super::*;
use crate::TOP;
use crate::modules::module;

/// A wing in software: the programmer and modules on a perfect bus.
struct Wing {
    programmer: Programmer,
    modules: [module::Module; 2],
}

impl Wing {
    fn new() -> Self {
        Self {
            programmer: Programmer::new(),
            modules: [
                module::Module::new(0xAAAA_0001, KIND_FADERS),
                module::Module::new(0xBBBB_0002, KIND_FADERS),
            ],
        }
    }

    /// One bus turn; gives the console's events.
    fn turn(&mut self, seen: &mut [Option<Event>; 64], n: &mut usize) {
        let msg = self.programmer.next_msg();
        let mut replies: [Option<module::Reply>; 2] = [None, None];
        for (reply, module) in replies.iter_mut().zip(&mut self.modules) {
            *reply = module.hear(&msg);
        }
        // Slots: the earlier slot wins the bus; the same slot is a collision.
        let mut ordered = replies;
        ordered.sort_unstable_by_key(|reply| reply.map_or(u8::MAX, |reply| reply.slot));
        let collision = matches!(ordered, [Some(a), Some(b)] if a.slot == b.slot && a.slot > 0);
        let mut answered = false;
        for reply in ordered.iter().flatten() {
            if collision {
                break;
            }
            answered = true;
            for event in self.programmer.hear(&reply.msg).iter() {
                seen[*n] = Some(event);
                *n += 1;
            }
        }
        if !answered
            && matches!(msg, Msg::Ask { .. })
            && let Some(event) = self.programmer.missed()
        {
            seen[*n] = Some(event);
            *n += 1;
        }
    }
}

#[test]
fn modules_are_found_addressed_and_asked() {
    let mut wing = Wing::new();
    let mut seen = [None; 64];
    let mut n = 0;
    for _ in 0..40 {
        wing.turn(&mut seen, &mut n);
        // The console hears of them once they answered at their address.
        if wing.programmer.modules().iter().count() == 2 {
            break;
        }
    }
    let addresses: [Option<u8>; 2] = core::array::from_fn(|at| wing.modules[at].address());
    assert!(addresses[0].is_some() && addresses[1].is_some() && addresses[0] != addresses[1]);
    let modules = wing.programmer.modules();
    assert_eq!(modules.iter().count(), 2);
    // A hand moves strip 1 of the first module's address; the console hears it.
    let at = usize::from(addresses[0].unwrap());
    wing.modules[0].sense([0, 9000, 0, 0], 0, 0);
    let (mut seen, mut n) = ([None; 64], 0);
    for _ in 0..6 {
        wing.turn(&mut seen, &mut n);
    }
    let strip = (at * FADERS + 1) as u8;
    assert!(
        seen.iter()
            .flatten()
            .any(|e| *e == Event::Fader { strip, value: 9000 })
    );
}

#[test]
fn the_console_moves_a_motor_and_a_touch_lets_it_go() {
    let mut wing = Wing::new();
    let (mut seen, mut n) = ([None; 64], 0);
    while wing.modules.iter().any(|module| module.address().is_none()) {
        wing.turn(&mut seen, &mut n);
        n = 0;
    }
    let at = usize::from(wing.modules[0].address().unwrap());
    let strip = (at * FADERS) as u8;
    wing.programmer
        .command(&Command::Motor { strip, value: TOP });
    for _ in 0..4 {
        wing.turn(&mut seen, &mut n);
        n = 0;
    }
    assert!(wing.modules[0].drive(1)[0] > 0, "the motor pushes up");
    wing.modules[0].sense([4000, 0, 0, 0], 0b1, 0);
    for _ in 0..4 {
        wing.turn(&mut seen, &mut n);
    }
    assert_eq!(wing.modules[0].drive(1)[0], 0, "the hand wins");
    assert!(
        seen[..n]
            .iter()
            .flatten()
            .any(|e| *e == Event::Touch { strip, on: true })
    );
    wing.modules[0].sense([4000, 0, 0, 0], 0, 0);
    for _ in 0..4 {
        wing.turn(&mut seen, &mut n);
    }
    assert_eq!(
        wing.modules[0].drive(1)[0],
        0,
        "no snapping back after letting go"
    );
}

#[test]
fn a_key_held_for_a_few_scans_reaches_the_console() {
    let mut wing = Wing::new();
    let (mut seen, mut n) = ([None; 64], 0);
    while wing.modules.iter().any(|module| module.address().is_none()) {
        wing.turn(&mut seen, &mut n);
        n = 0;
    }
    let at = usize::from(wing.modules[1].address().unwrap());
    // Flash under fader 3 (key 3·3+1), held steady.
    for _ in 0..6 {
        wing.modules[1].sense([0; 4], 0, 1 << 10);
    }
    for _ in 0..4 {
        wing.turn(&mut seen, &mut n);
    }
    let strip = (at * FADERS + 3) as u8;
    assert!(seen[..n].iter().flatten().any(|e| *e
        == Event::Key {
            strip,
            key: StripKey::Flash,
            down: true
        }));
}

#[test]
fn an_unplugged_module_goes_and_its_strips_keep_their_numbers() {
    let mut wing = Wing::new();
    let (mut seen, mut n) = ([None; 64], 0);
    while wing.modules.iter().any(|module| module.address().is_none()) {
        wing.turn(&mut seen, &mut n);
        n = 0;
    }
    let first = wing.modules[0].address().unwrap();
    // Unplug the first module: it no longer hears anything.
    wing.modules[0] = module::Module::new(0xAAAA_0001, KIND_FADERS);
    let mut gone = false;
    for _ in 0..(2 * usize::from(GONE) + 10) {
        let msg = wing.programmer.next_msg();
        let reply = match &msg {
            Msg::Find { .. } => None,
            _ => wing.modules[1].hear(&msg),
        };
        match reply {
            Some(reply) => {
                wing.programmer.hear(&reply.msg);
            }
            None if matches!(msg, Msg::Ask { .. }) => {
                gone |= wing.programmer.missed().is_some();
            }
            None => {}
        }
    }
    assert!(gone);
    let modules = wing.programmer.modules();
    assert_eq!(modules.iter().count(), 1);
    assert!(
        modules.list[usize::from(first)].is_none(),
        "a gap, not a shift"
    );
}

#[test]
fn firmware_steps_reach_the_right_module_and_back() {
    use crate::update::{CHUNK, Reply, Step, Target};
    let mut wing = Wing::new();
    let (mut seen, mut n) = ([None; 64], 0);
    while wing.modules.iter().any(|module| module.address().is_none()) {
        wing.turn(&mut seen, &mut n);
        n = 0;
    }
    let id = 0xBBBB_0002 & ((1 << 35) - 1);
    let begin = Step::Begin {
        target: Target::Module(id),
        size: 10,
        crc: 0,
    };
    let Route::Bus(msg) = wing.programmer.route(begin) else {
        panic!("goes over the bus");
    };
    assert!(wing.programmer.updating_module());
    assert_eq!(
        wing.modules[0].update_step(&msg),
        None,
        "not for the first module"
    );
    assert_eq!(wing.modules[1].update_step(&msg), Some(begin));
    // Through a real frame and back.
    let mut frame = [0u8; crate::bus::FRAME];
    let len = msg.frame(&mut frame);
    let mut deframer = crate::bus::Deframer::default();
    let heard = frame[..len].iter().find_map(|byte| deframer.push(*byte));
    assert_eq!(heard, Some(msg));
    let address = wing.modules[1].address().unwrap();
    let answer = Msg::Updated {
        address,
        reply: Reply::Ready { next: 0 },
    };
    let out = wing.programmer.hear(&answer);
    assert_eq!(
        out.iter().next(),
        Some(Event::Update(Reply::Ready { next: 0 }))
    );
    let mut data = [0; CHUNK];
    data[..10].fill(7);
    let chunk = Step::Chunk {
        offset: 0,
        len: 10,
        data,
    };
    assert!(matches!(wing.programmer.route(chunk), Route::Bus(_)));
    // The console's SysEx survives too.
    let mut bytes = [0u8; 64];
    let n = Command::Update(chunk).write(&mut bytes);
    let mut reader = crate::midi::Reader::new();
    let back = bytes[..n].iter().find_map(|byte| reader.command(*byte));
    assert_eq!(back, Some(Command::Update(chunk)));
    // Unknown module: answered right away.
    let lost = Step::Begin {
        target: Target::Module(42),
        size: 10,
        crc: 0,
    };
    assert_eq!(
        wing.programmer.route(lost),
        Route::Answer(Reply::Failed(crate::update::Fail::NoModule))
    );
}
