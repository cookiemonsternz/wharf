use std::sync::Arc;

use crate::*;
use service::Service;

mod presentation;
mod render_graph;
mod render_world;
mod vulkan_context;

use presentation::Presentation;
use render_graph::RenderGraph;
use vulkan_context::VulkanContext;
use vulkano::{
    buffer::{Buffer, BufferContents, BufferCreateInfo, BufferUsage, Subbuffer},
    command_buffer::{
        AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
        RenderPassBeginInfo, SubpassBeginInfo, SubpassContents, SubpassEndInfo,
    },
    image::view::{self, ImageView},
    memory::allocator::{AllocationCreateInfo, MemoryTypeFilter},
    pipeline::{
        GraphicsPipeline, PipelineLayout, PipelineShaderStageCreateInfo,
        graphics::{
            GraphicsPipelineCreateInfo,
            color_blend::{ColorBlendAttachmentState, ColorBlendState},
            input_assembly::InputAssemblyState,
            multisample::MultisampleState,
            rasterization::RasterizationState,
            vertex_input::{Vertex, VertexDefinition},
            viewport::{Viewport, ViewportState},
        },
        layout::{PipelineDescriptorSetLayoutCreateInfo, PipelineLayoutCreateInfo},
    },
    render_pass::{Framebuffer, FramebufferCreateInfo, RenderPass, Subpass},
    shader::ShaderModule,
};
use winit::{
    event_loop::{ActiveEventLoop, EventLoop},
    window::Window,
};

#[derive(Object)]
pub struct RenderService {
    context: VulkanContext,
    present: Presentation,
    window: Arc<Window>,
    graph: RenderGraph,
    recreate_swapchain: bool,
    id: Uuid,
}

impl RenderService {
    pub fn new(event_loop: &ActiveEventLoop, window: &Arc<Window>) -> Self {
        let context = VulkanContext::new(event_loop, window);
        let present = Presentation::new(&context, window);

        Self {
            context,
            present,
            window: window.clone(),
            graph: RenderGraph::new(),
            recreate_swapchain: false,
            id: Uuid::new_v4(),
        }
    }

    fn get_render_pass(&self) -> Arc<RenderPass> {
        vulkano::single_pass_renderpass!(
            self.context.device().clone(),
            attachments: {
                color: {
                    // Set the format the same as the swapchain.
                    format: self.present.swapchain().image_format(),
                    samples: 1,
                    load_op: Clear,
                    store_op: Store,
                },
            },
            pass: {
                color: [color],
                depth_stencil: {},
            },
        )
        .unwrap()
    }

    fn get_framebuffers(&self, render_pass: &Arc<RenderPass>) -> Vec<Arc<Framebuffer>> {
        self.present
            .swapchain_images()
            .iter()
            .map(|image| {
                let view = ImageView::new_default(image.clone()).unwrap();
                Framebuffer::new(
                    render_pass.clone(),
                    FramebufferCreateInfo {
                        attachments: vec![view],
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect()
    }

    fn get_pipeline(
        &self,
        vs: Arc<ShaderModule>,
        fs: Arc<ShaderModule>,
        render_pass: Arc<RenderPass>,
        viewport: Viewport,
    ) -> Arc<GraphicsPipeline> {
        let vs = vs.entry_point("main").unwrap();
        let fs = fs.entry_point("main").unwrap();

        let vertex_input_state = WharfVertex::per_vertex().definition(&vs).unwrap();

        let stages = [
            PipelineShaderStageCreateInfo::new(vs),
            PipelineShaderStageCreateInfo::new(fs),
        ];

        let layout = PipelineLayout::new(
            self.context.device().clone(),
            PipelineDescriptorSetLayoutCreateInfo::from_stages(&stages)
                .into_pipeline_layout_create_info(self.context.device().clone())
                .unwrap(),
        )
        .unwrap();

        let subpass = Subpass::from(render_pass, 0).unwrap();

        GraphicsPipeline::new(
            self.context.device().clone(),
            None,
            GraphicsPipelineCreateInfo {
                stages: stages.into_iter().collect(),
                vertex_input_state: Some(vertex_input_state),
                input_assembly_state: Some(InputAssemblyState::default()),
                viewport_state: Some(ViewportState {
                    viewports: [viewport].into_iter().collect(),
                    ..Default::default()
                }),
                rasterization_state: Some(RasterizationState::default()),
                multisample_state: Some(MultisampleState::default()),
                color_blend_state: Some(ColorBlendState::with_attachment_states(
                    subpass.num_color_attachments(),
                    ColorBlendAttachmentState::default(),
                )),
                subpass: Some(subpass.into()),
                ..GraphicsPipelineCreateInfo::layout(layout)
            },
        )
        .unwrap()
    }

    fn get_command_buffers(
        &self,
        pipeline: &Arc<GraphicsPipeline>,
        framebuffers: &Vec<Arc<Framebuffer>>,
        vertex_buffer: &Subbuffer<[WharfVertex]>,
    ) -> Vec<Arc<PrimaryAutoCommandBuffer>> {
        framebuffers
            .iter()
            .map(|framebuffer: &Arc<Framebuffer>| {
                let mut builder = AutoCommandBufferBuilder::primary(
                    self.context.command_buffer_allocator().clone(),
                    self.context.graphics_queue_index(),
                    CommandBufferUsage::MultipleSubmit,
                )
                .unwrap();

                unsafe {
                    builder
                        .begin_render_pass(
                            RenderPassBeginInfo {
                                clear_values: vec![Some([0.1, 0.1, 0.1, 0.1].into())],
                                ..RenderPassBeginInfo::framebuffer(framebuffer.clone())
                            },
                            SubpassBeginInfo {
                                contents: SubpassContents::Inline,
                                ..Default::default()
                            },
                        )
                        .unwrap()
                        .bind_pipeline_graphics(pipeline.clone())
                        .unwrap()
                        .bind_vertex_buffers(0, vertex_buffer.clone())
                        .unwrap()
                        .draw(vertex_buffer.len() as u32, 1, 0, 0)
                        .unwrap()
                        .end_render_pass(SubpassEndInfo::default())
                        .unwrap();
                }

                builder.build().unwrap()
            })
            .collect()
    }

    // pub fn test_render(&self) {
    //     mod vs {
    //         vulkano_shaders::shader! {
    //             ty: "vertex",
    //             src: "
    //                 #version 460

    //                 layout(location = 0) in vec2 position;

    //                 void main() {
    //                     gl_Position = vec4(position, 0.0, 1.0);
    //                 }
    //             ",
    //         }
    //     }

    //     mod fs {
    //         vulkano_shaders::shader! {
    //             ty: "fragment",
    //             src: "
    //                 #version 460

    //                 layout(location = 0) out vec4 f_color;

    //                 void main() {
    //                     f_color = vec4(1.0, 0.0, 0.0, 1.0);
    //                 }
    //             ",
    //         }
    //     }

    //     let vertex1 = MyVertex {
    //         position: [-0.5, -0.5],
    //     };
    //     let vertex2 = MyVertex {
    //         position: [0.0, 0.5],
    //     };
    //     let vertex3 = MyVertex {
    //         position: [0.5, -0.25],
    //     };

    //     let vertex_buffer = Buffer::from_iter(
    //         self.context.memory_allocator().clone(),
    //         BufferCreateInfo {
    //             usage: BufferUsage::VERTEX_BUFFER,
    //             ..Default::default()
    //         },
    //         AllocationCreateInfo {
    //             memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
    //                 | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
    //             ..Default::default()
    //         },
    //         vec![vertex1, vertex2, vertex3],
    //     )
    //     .unwrap();

    //     let vs = vs::load(self.context.device().clone()).expect("failed to create shader module");
    //     let fs = fs::load(self.context.device().clone()).expect("failed to create shader module");

    //     let render_pass = self.get_render_pass();
    //     let framebuffers = self.get_framebuffers(&render_pass);

    //     let mut viewport = Viewport {
    //         offset: [0.0, 0.0],
    //         extent: self.window.inner_size().into(),
    //         depth_range: 0.0..=1.0,
    //     };
    //     let pipeline = self.get_pipeline(
    //         vs.clone(),
    //         fs.clone(),
    //         render_pass.clone(),
    //         viewport.clone(),
    //     );

    //     let mut command_buffers =
    //         self.get_command_buffers(&pipeline, &framebuffers, &vertex_buffer);
    // }
}

impl Service for RenderService {}

#[derive(BufferContents, Vertex)]
#[repr(C)]
struct WharfVertex {
    #[format(R32G32_SFLOAT)]
    position: [f32; 2],
}
