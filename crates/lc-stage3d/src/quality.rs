//! How much detail a computer can draw in time.

use std::time::{Duration, Instant};

use crate::wgpu;

/// How much work goes into a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// For a separate graphics card, or a recent Mac.
    Full,
    /// For an older separate graphics card.
    Middle,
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
    /// How large a thing has to be in the picture to be drawn in detail, as pixels from its
    /// middle to its edge.
    pub detailed_from: f32,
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
            Self::Full => Some(Self::Middle),
            Self::Middle => Some(Self::Light),
            Self::Light => None,
        }
    }

    /// The average time between pictures from which this quality is too slow. The lightest one
    /// is kept for longer: after it comes the simple drawing.
    pub(crate) const fn slowest(self) -> Duration {
        Duration::from_millis(match self {
            Self::Full | Self::Middle => 50,
            Self::Light => 75,
        })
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
                detailed_from: 40.0,
            },
            Self::Middle => Effort {
                scale: 0.8,
                shadow_pixels: 1024,
                shadows: 7,
                lamps: 64,
                beam_steps: 10,
                shadow_samples: 12,
                detailed_from: 70.0,
            },
            Self::Light => Effort {
                scale: 0.75,
                shadow_pixels: 512,
                shadows: 5,
                lamps: 32,
                beam_steps: 6,
                shadow_samples: 10,
                detailed_from: 120.0,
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
    /// Pictures to judge by: one to two seconds of a moving stage.
    const PICTURES: u32 = 24;
    /// A longer wait is a window that was hidden or a file that was opened, not slow drawing.
    const PAUSE: Duration = Duration::from_secs(1);

    /// Counts a picture at `now`. `is_busy` tells that the one before really was drawn: a stage
    /// that stands still says nothing about speed. True when the last pictures took longer than
    /// `slowest` on average; then it starts counting again.
    pub fn is_too_slow(&mut self, now: Instant, is_busy: bool, slowest: Duration) -> bool {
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
        average > slowest
    }
}

#[cfg(test)]
#[path = "../tests/quality.rs"]
mod tests;
