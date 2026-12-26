//! How much detail a computer can draw in time.

use std::time::{Duration, Instant};

use crate::wgpu;

/// How much work goes into a picture. The models are the same in both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// For a separate graphics card, or a recent Mac.
    Full,
    /// For the graphics inside a processor and for a Raspberry Pi.
    Light,
}

/// What a quality comes down to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Effort {
    /// Pixels drawn for each pixel on screen, along one side.
    pub scale: f32,
    /// Width and height of one shadow picture.
    pub shadow_pixels: u32,
    /// Lamps with their own shadows, the work light included.
    pub shadows: u32,
    /// Lamps that light the things around them.
    pub lamps: usize,
    /// Samples along a beam, and samples for the edge of a shadow.
    pub beam_steps: u32,
    pub shadow_samples: u32,
}

impl Quality {
    /// The quality to begin with on this graphics card, or None when it is too slow for a
    /// realistic picture: drawing on the processor, or an old OpenGL driver.
    #[must_use]
    pub fn for_card(card: &wgpu::AdapterInfo) -> Option<Self> {
        if card.backend == wgpu::Backend::Gl {
            return None;
        }
        match card.device_type {
            wgpu::DeviceType::DiscreteGpu => Some(Self::Full),
            // Apple's own chips are fast enough for everything.
            wgpu::DeviceType::IntegratedGpu if card.backend == wgpu::Backend::Metal => {
                Some(Self::Full)
            }
            wgpu::DeviceType::IntegratedGpu | wgpu::DeviceType::VirtualGpu => Some(Self::Light),
            wgpu::DeviceType::Cpu | wgpu::DeviceType::Other => None,
        }
    }

    /// The next lighter quality, or None when this is the lightest.
    pub(crate) const fn lighter(self) -> Option<Self> {
        match self {
            Self::Full => Some(Self::Light),
            Self::Light => None,
        }
    }

    pub(crate) const fn effort(self) -> Effort {
        match self {
            Self::Full => Effort {
                scale: 1.0,
                shadow_pixels: 1024,
                shadows: 13,
                lamps: 96,
                beam_steps: 12,
                shadow_samples: 24,
            },
            Self::Light => Effort {
                scale: 0.75,
                shadow_pixels: 512,
                shadows: 5,
                lamps: 32,
                beam_steps: 6,
                shadow_samples: 10,
            },
        }
    }
}

/// Watches how fast pictures follow each other.
#[derive(Debug, Default)]
pub(crate) struct Pace {
    last: Option<Instant>,
    pictures: u32,
    taken: Duration,
}

impl Pace {
    /// Pictures to judge by: about two seconds of a moving stage.
    const PICTURES: u32 = 40;
    /// The app asks for a picture every 33 ms; slower than this on average looks jerky.
    const SLOWEST: Duration = Duration::from_millis(75);
    /// A longer wait is a window that was hidden or a file that was opened, not slow drawing.
    const PAUSE: Duration = Duration::from_secs(1);

    /// Counts a picture at `now`. `is_busy` tells that the one before really was drawn: a stage
    /// that stands still says nothing about speed. True when the last pictures took too long;
    /// then it starts counting again.
    pub fn is_too_slow(&mut self, now: Instant, is_busy: bool) -> bool {
        let Some(last) = self.last.replace(now) else {
            return false;
        };
        let taken = now.duration_since(last);
        if !is_busy || taken > Self::PAUSE {
            return false;
        }
        self.pictures += 1;
        self.taken += taken;
        if self.pictures < Self::PICTURES {
            return false;
        }
        let average = self.taken / self.pictures;
        (self.pictures, self.taken) = (0, Duration::ZERO);
        average > Self::SLOWEST
    }
}

#[cfg(test)]
#[path = "../tests/quality.rs"]
mod tests;
