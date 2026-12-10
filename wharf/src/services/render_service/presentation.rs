use std::sync::Arc;

use vulkano::{
    device::Device,
    image::{Image, ImageUsage},
    swapchain::{Surface, Swapchain, SwapchainCreateInfo},
};
use winit::window::Window;

use crate::services::render_service::vulkan_context::VulkanContext;

pub struct Presentation {
    swapchain: Arc<Swapchain>,
    swapchain_images: Vec<Arc<Image>>,
}

impl Presentation {
    pub fn new(context: &VulkanContext, window: &Arc<Window>) -> Self {
        let capabilities = context
            .physical_device()
            .surface_capabilities(context.surface(), Default::default())
            .expect("Failed to get surface capabilites");

        let dimensions = window.inner_size();
        let composite_alpha = capabilities
            .supported_composite_alpha
            .into_iter()
            .next()
            .unwrap();
        let image_format = context
            .physical_device()
            .surface_formats(context.surface(), Default::default())
            .unwrap()[0]
            .0;

        let (mut swapchain, swapchain_images) = Swapchain::new(
            context.device().clone(),
            context.surface().clone(),
            SwapchainCreateInfo {
                min_image_count: capabilities.min_image_count + 1,
                image_format,
                image_extent: dimensions.into(),
                image_usage: ImageUsage::COLOR_ATTACHMENT,
                composite_alpha,
                ..Default::default()
            },
        )
        .expect("Could not create swapchain");

        Self {
            swapchain,
            swapchain_images,
        }
    }

    pub fn recreate(&mut self, window: &Arc<Window>) {
        let new_dimensions = window.inner_size();
        let (new_swapchain, new_images) = Swapchain::recreate(
            self.swapchain(),
            SwapchainCreateInfo {
                image_extent: new_dimensions.into(),
                ..Default::default()
            },
        )
        .expect("Failed to recreate swapchain");

        self.swapchain = new_swapchain;
        self.swapchain_images = new_images;
    }

    pub fn swapchain(&self) -> &Arc<Swapchain> {
        &self.swapchain
    }

    pub fn swapchain_images(&self) -> &Vec<Arc<Image>> {
        &self.swapchain_images
    }
}
