use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use lc_engine::Engine;
use lc_model::Show;

use super::*;
use crate::ports::Frame;

#[derive(Default, Clone)]
struct Sink(Arc<Mutex<BTreeMap<u16, Frame>>>);
impl DmxOut for Sink {
    fn extra_universes(&self) -> Vec<u16> {
        vec![7]
    }
    fn send(&self, frames: BTreeMap<u16, Frame>) {
        *lock(&self.0) = frames;
    }
}

#[test]
fn a_tick_sends_the_shows_universes_and_the_outputs_own() {
    let engine: Shared = Arc::new(Mutex::new(Engine::new(Show::example())));
    let sink = Sink::default();
    tick(&engine, &sink, 0.0);
    let sent = lock(&sink.0);
    assert!(sent.contains_key(&7), "the output's own universe");
    for universe in lock(&engine).show.universes() {
        assert!(sent.contains_key(&universe), "universe {universe}");
    }
}
