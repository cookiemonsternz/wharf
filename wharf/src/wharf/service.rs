use crate::*;
use std::fmt;

pub trait Service: Object {
    fn update(&mut self, delta: f64) {}
    fn fixed_update(&mut self) {}
    fn pre_render(&mut self) {}
    fn render(&mut self) {}
    fn post_render(&mut self) {}
    fn event(&mut self, event: &Event) -> bool {
        false
    }
}

impl PartialEq for dyn Service {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

#[derive(Object)]
pub struct ServiceScheduler {
    services: Vec<Box<dyn Service>>,
    id: Uuid,
}

impl fmt::Debug for ServiceScheduler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ServiceScheduler")
            .field("id", &self.id)
            .finish()
    }
}

impl ServiceScheduler {
    pub fn new() -> Self {
        Self {
            services: Vec::new(),
            id: Uuid::new_v4(),
        }
    }

    pub fn register(&mut self, service: Box<dyn Service>) {
        self.services.push(service);
    }

    pub fn deregister(&mut self, service: Box<dyn Service>) {
        let index = self
            .services
            .iter()
            .position(|x| x.as_ref() == service.as_ref())
            .expect("could not find service in registered services");
        self.services.remove(index);
    }

    pub fn event(&mut self, event: &Event) -> bool {
        for service in self.services.iter_mut().rev() {
            let handled = service.event(event);
            if handled {
                return true;
            }
        }
        return false;
    }
}
