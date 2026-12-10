use crate::*;

use super::super::super::render_service;

use render_service::VulkanContext;
use render_service::render_world::RenderWorld;
use vulkano::command_buffer::{AutoCommandBufferBuilder, PrimaryAutoCommandBuffer};

pub trait RenderGraphPass: Object {
    fn record(
        &self,
        world: &RenderWorld,
        ctx: &VulkanContext,
        cmd: &mut AutoCommandBufferBuilder<PrimaryAutoCommandBuffer>,
    );
}
