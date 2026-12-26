//! Hands a picture of the stage to egui, which calls it back when it draws the window.

use std::sync::{Arc, Mutex};

use eframe::egui::{PaintCallbackInfo, Vec2};
use eframe::egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};

use crate::viewer::{State, lock};
use crate::{Frame, wgpu};

pub(crate) struct StagePicture {
    pub state: Arc<Mutex<State>>,
    pub view: u64,
    pub frame: Frame,
    /// Its size in egui's points.
    pub size: Vec2,
}

impl CallbackTrait for StagePicture {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        _resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let State::Ready(running) = &mut *lock(&self.state) {
            let pixels = self.size * screen.pixels_per_point;
            running
                .studio
                .draw(self.view, &self.frame, [pixels.x, pixels.y]);
        }
        vec![]
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        _resources: &CallbackResources,
    ) {
        if let State::Ready(running) = &*lock(&self.state) {
            running.studio.show(self.view, pass);
        }
    }
}
