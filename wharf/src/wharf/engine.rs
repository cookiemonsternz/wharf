use std::sync::Arc;

use crate::{service::ServiceScheduler, services::render_service::RenderService, *};
use log::info;
use winit::{
    event_loop::{ActiveEventLoop, EventLoop},
    window::Window,
};

#[derive(Debug)]
pub struct Engine {
    pub window: Option<Arc<Window>>,
    pub services: ServiceScheduler,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            window: None,
            services: ServiceScheduler::new(),
        }
    }

    pub fn window(&self) -> Option<&Arc<Window>> {
        self.window.as_ref()
    }

    pub fn set_window(&mut self, window: Option<Arc<Window>>, event_loop: &ActiveEventLoop) {
        self.window = window;
        self.add_core_services(event_loop);
    }

    fn add_core_services(&mut self, event_loop: &ActiveEventLoop) {
        self.services.register(Box::new(RenderService::new(
            event_loop,
            self.window().expect("Window not initialised"),
        )));
    }

    pub fn event(&mut self, event: Event) {
        info!("Engine: {}", event);
    }

    pub fn tick(&mut self) {}

    fn fixed_update(&mut self) {}
    fn update(&mut self) {}
    fn pre_render(&mut self) {}
    fn render(&mut self) {}
    fn post_render(&mut self) {}
}
