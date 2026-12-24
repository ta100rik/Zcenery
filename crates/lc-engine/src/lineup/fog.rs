//! Fog and haze timers with a safety cut-off (D227). A song can run the show's hazers and
//! fog machines on a timer (on so many seconds, off so many). Whatever drives them (a timer,
//! the Haze button or a scene), the console stops them on blackout, when the show is over,
//! when the console quits or restarts, and when they made more than the show's limit in the
//! last hour.

use crate::lineup::lineup::Phase;
use crate::{Engine, tr, trf};

/// Why fog and haze are stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// More than the limit in the last hour; they come back when the hour has room again.
    Limit,
    /// The grand master is at 0.
    Blackout,
    /// The show is over (the line-up stopped or ran out), until a song plays again.
    ShowOver,
    /// The console is quitting or restarting.
    Quit,
}

/// What the fog and haze are doing.
#[derive(Clone, Debug, Default)]
pub struct FogRun {
    /// Output in seconds at full, per minute of the last hour (a ring by minute).
    used: Vec<f64>,
    minute: u64,
    /// What the playing song's timer asks now, 0..100; None without a timer.
    pub timer: Option<f64>,
    /// Stopped, and why.
    pub cut: Option<Cut>,
    /// A song played last tick (to notice the show is over).
    playing: bool,
}

impl FogRun {
    fn add(&mut self, now: f64, seconds: f64) {
        let minute = (now.max(0.0) / 60.0) as u64;
        if self.used.len() != 60 {
            self.used = vec![0.0; 60];
            self.minute = minute;
        }
        // Minutes that went by are empty.
        let gone = minute.saturating_sub(self.minute).min(60);
        for step in 1..=gone {
            self.used[((self.minute + step) % 60) as usize] = 0.0;
        }
        self.minute = self.minute.max(minute);
        self.used[(self.minute % 60) as usize] += seconds;
    }

    /// Minutes of output (at full) in the last hour.
    #[must_use]
    pub fn minutes(&self) -> f64 {
        self.used.iter().fold(0.0, |sum, seconds| sum + seconds) / 60.0
    }
}

impl Engine {
    /// The show has fog or haze, so the timers and the limit have work to do.
    fn smoke_fixtures(&self) -> Vec<u32> {
        self.show
            .fixtures
            .iter()
            .filter(|fixture| self.is_haze(fixture))
            .map(|fixture| fixture.id)
            .collect()
    }

    /// Before the mix: the song's timer, and whether fog and haze must stop.
    pub(crate) fn smoke_tick(&mut self) {
        let playing = self
            .lineup
            .play
            .as_ref()
            .filter(|play| matches!(play.phase, Phase::Song));
        let timer = playing.and_then(|play| {
            let song = self
                .show
                .lineup
                .artists
                .get(play.artist)?
                .songs
                .get(play.song)?;
            Some(song.smoke?.level_at(play.sec))
        });
        let now_playing = self.lineup.play.is_some();
        // The show is over (the line-up stopped or ran out): the Haze button goes off too,
        // and a scene that stays on stage doesn't keep the hazer going.
        let over = self.smoke.playing && !now_playing;
        if over && self.output.haze {
            self.output.haze = false;
            self.say(tr("Haze off: the show is over"));
        }
        self.smoke.playing = now_playing;
        self.smoke.timer = timer;
        let limit = self.show.smoke.fitted().per_hour;
        let used = self.smoke.minutes();
        let cut = match self.smoke.cut {
            Some(Cut::Quit) => Some(Cut::Quit),
            _ if self.output.grand_master <= 0.0 => Some(Cut::Blackout),
            _ if over => Some(Cut::ShowOver),
            // Until a song plays or the Haze button is pressed again.
            Some(Cut::ShowOver) if !now_playing && !self.output.haze => Some(Cut::ShowOver),
            // Back once there is half a minute of room in the hour again.
            Some(Cut::Limit) if limit.is_some_and(|limit| used > limit - 0.5) => Some(Cut::Limit),
            _ if limit.is_some_and(|limit| used >= limit) => Some(Cut::Limit),
            _ => None,
        };
        let asked = self.output.haze || timer.is_some_and(|level| level > 0.0);
        if cut != self.smoke.cut && asked {
            match cut {
                Some(Cut::Limit) => self.warn(&trf(
                    "Fog and haze stopped: {} minutes made in the last hour (limit {})",
                    &[
                        &format!("{used:.0}"),
                        &format!("{:.0}", limit.unwrap_or(60.0)),
                    ],
                )),
                Some(Cut::Blackout) => self.say(tr("Blackout: fog and haze stopped")),
                _ => {}
            }
        }
        self.smoke.cut = cut;
    }

    /// After the mix: counts what the fog and haze put out this tick.
    pub(crate) fn smoke_count(&mut self, elapsed: f64) {
        let level = self
            .smoke_fixtures()
            .into_iter()
            .filter_map(|id| self.on_stage().get(&id).map(|out| out.dim))
            .fold(0.0f64, f64::max);
        if level > 0.0 || !self.smoke.used.is_empty() {
            let now = self.now;
            self.smoke.add(now, elapsed * level / 100.0);
        }
    }

    /// What a fog machine or hazer puts out, from what the scenes and the Haze button gave it.
    pub(crate) fn smoke_out(&self, dim: f64) -> f64 {
        if self.smoke.cut.is_some() {
            return 0.0;
        }
        let dim = if self.output.haze { 100.0 } else { dim };
        self.smoke.timer.map_or(dim, |level| dim.max(level))
    }

    /// The console quits or restarts: fog and haze stop and stay stopped (D227).
    pub fn smoke_stop(&mut self) {
        self.output.haze = false;
        self.smoke.cut = Some(Cut::Quit);
    }

    /// Minutes of fog and haze in the last hour, and the show's limit (None: no limit).
    #[must_use]
    pub fn smoke_used(&self) -> (f64, Option<f64>) {
        (self.smoke.minutes(), self.show.smoke.fitted().per_hour)
    }

    /// True when the show has a hazer or fog machine and something drives it now.
    #[must_use]
    pub fn smoke_on(&self) -> bool {
        self.smoke.cut.is_none()
            && (self.output.haze || self.smoke.timer.is_some_and(|level| level > 0.0))
    }
}

#[cfg(test)]
#[path = "../../tests/lineup/fog.rs"]
mod tests;
