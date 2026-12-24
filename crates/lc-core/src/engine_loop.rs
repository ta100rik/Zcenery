//! The engine loop (D25, D58): the engine runs in its own thread at 44 Hz behind one lock,
//! so DMX keeps flowing while the screens draw; the screens lock it once per frame.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use lc_engine::Engine;

use crate::ports::DmxOut;

/// The engine, shared by the engine thread and the screens.
pub type Shared = Arc<Mutex<Engine>>;

/// Locks a mutex, also after a thread holding it panicked: the last state is still good to use.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// One tick: run the engine, hand every universe to the outputs.
fn tick(engine: &Shared, dmx: &impl DmxOut, time: f64) {
    let mut engine = lock(engine);
    engine.tick(time);
    let mut universes = engine.show.universes();
    universes.extend(dmx.extra_universes());
    universes.sort_unstable();
    universes.dedup();
    let frames = universes
        .into_iter()
        .map(|universe| (universe, engine.dmx(universe).0))
        .collect();
    drop(engine);
    dmx.send(frames);
}

/// Runs the engine at 44 Hz in its own thread and hands every universe to the outputs.
pub fn spawn_engine(engine: Shared, dmx: impl DmxOut) {
    let start = Instant::now();
    std::thread::Builder::new()
        .name("engine".into())
        .spawn(move || {
            loop {
                let t0 = Instant::now();
                tick(&engine, &dmx, start.elapsed().as_secs_f64());
                std::thread::sleep(Duration::from_micros(22_727).saturating_sub(t0.elapsed()));
            }
        })
        .ok();
}

#[cfg(test)]
#[path = "../tests/engine_loop.rs"]
mod tests;
