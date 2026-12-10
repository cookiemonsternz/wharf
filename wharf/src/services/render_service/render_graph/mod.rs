use crate::*;

use super::super::render_service;

use render_service::VulkanContext;
use render_service::render_world::RenderWorld;

mod render_graph_pass;
use render_graph_pass::RenderGraphPass;
use vulkano::command_buffer::{
    AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
};
use vulkano::sync::{self, GpuFuture};

#[derive(Object)]
pub struct RenderGraph {
    passes: Vec<Box<dyn RenderGraphPass>>,
    id: Uuid,
}

impl RenderGraph {
    pub fn new() -> Self {
        Self {
            passes: Vec::new(),
            id: Uuid::new_v4(),
        }
    }

    /// Records all render passes into the cmd buffer
    /// In future will have dependency resolution etc
    pub fn record(
        &mut self,
        world: &RenderWorld,
        ctx: &VulkanContext,
        cmd: &mut AutoCommandBufferBuilder<PrimaryAutoCommandBuffer>,
    ) {
        for pass in self.passes.iter_mut() {
            pass.record(world, ctx, cmd);
        }
    }
}
