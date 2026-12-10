use crate::*;
use service::Service;

mod egui_context;

#[derive(Object)]
pub struct EguiService {
    id: Uuid,
}

impl Service for EguiService {}

impl EguiService {
    pub fn new() -> Self {
        Self { id: Uuid::new_v4() }
    }
}
