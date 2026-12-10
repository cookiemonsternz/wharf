use std::{default, sync::Arc};

use vulkano::{
    VulkanLibrary,
    command_buffer::allocator::{
        StandardCommandBufferAllocator, StandardCommandBufferAllocatorCreateInfo,
    },
    device::{
        Device, DeviceCreateInfo, DeviceExtensions, DeviceFeatures, Queue, QueueCreateInfo,
        QueueFlags, physical::PhysicalDevice,
    },
    instance::{Instance, InstanceCreateFlags, InstanceCreateInfo, InstanceExtensions},
    memory::allocator::StandardMemoryAllocator,
    swapchain::Surface,
};
use winit::{
    event_loop::{ActiveEventLoop, EventLoop},
    window::Window,
};

pub struct VulkanContext {
    instance: Arc<Instance>,
    physical_device: Arc<PhysicalDevice>,
    device: Arc<Device>,
    graphics_queue: Arc<Queue>,
    memory_allocator: Arc<StandardMemoryAllocator>,
    command_buffer_allocator: Arc<StandardCommandBufferAllocator>,
    surface: Arc<Surface>,
}

impl VulkanContext {
    pub fn new(event_loop: &ActiveEventLoop, window: &Arc<Window>) -> Self {
        // Create instance
        let instance_extensions =
            Surface::required_extensions(event_loop).expect("Could not find required extensions");
        let instance = Self::create_instance(instance_extensions);

        // Create surface
        let surface = Surface::from_window(instance.clone(), window.clone())
            .expect("Could not create surface");

        // Create physical device
        let device_extensions = DeviceExtensions {
            khr_swapchain: true,
            ..DeviceExtensions::empty()
        };
        let (physical_device, queue_family_index) =
            Self::create_physical_device(instance.clone(), surface.clone(), device_extensions);

        // Create device and queue
        let (device, graphics_queue) = Self::create_device(
            physical_device.clone(),
            queue_family_index,
            device_extensions,
        );

        // Create memory allocators
        let memory_allocator = Arc::new(StandardMemoryAllocator::new_default(device.clone()));
        let command_buffer_allocator = Arc::new(StandardCommandBufferAllocator::new(
            device.clone(),
            StandardCommandBufferAllocatorCreateInfo::default(),
        ));

        Self {
            instance,
            physical_device,
            device,
            graphics_queue,
            memory_allocator,
            command_buffer_allocator,
            surface,
        }
    }

    pub fn instance(&self) -> &Arc<Instance> {
        &self.instance
    }

    pub fn physical_device(&self) -> &Arc<PhysicalDevice> {
        &self.physical_device
    }

    pub fn device(&self) -> &Arc<Device> {
        &self.device
    }

    pub fn graphics_queue(&self) -> &Arc<Queue> {
        &self.graphics_queue
    }

    pub fn graphics_queue_index(&self) -> u32 {
        self.graphics_queue.queue_family_index()
    }

    pub fn memory_allocator(&self) -> &Arc<StandardMemoryAllocator> {
        &self.memory_allocator
    }

    pub fn command_buffer_allocator(&self) -> &Arc<StandardCommandBufferAllocator> {
        &self.command_buffer_allocator
    }

    pub fn surface(&self) -> &Arc<Surface> {
        &self.surface
    }

    fn create_instance(enabled_extensions: InstanceExtensions) -> Arc<Instance> {
        let library = VulkanLibrary::new().expect("No local Vulkan library/dll");
        Instance::new(
            library,
            InstanceCreateInfo {
                flags: InstanceCreateFlags::ENUMERATE_PORTABILITY,
                enabled_extensions,
                ..Default::default()
            },
        )
        .expect("Could not create Vulkan instance")
    }

    fn create_physical_device(
        instance: Arc<Instance>,
        surface: Arc<Surface>,
        enabled_extensions: DeviceExtensions,
    ) -> (Arc<PhysicalDevice>, u32) {
        instance
            .enumerate_physical_devices()
            .expect("Could not enumerate physical devices")
            .filter(|p| p.supported_extensions().contains(&enabled_extensions))
            .filter_map(|p| {
                p.queue_family_properties()
                    .iter()
                    .enumerate()
                    .position(|(i, q)| {
                        q.queue_flags.contains(QueueFlags::GRAPHICS)
                            && p.surface_support(i as u32, &surface).unwrap_or(false)
                    })
                    .map(|q| (p, q as u32))
            })
            .min_by_key(|(p, _)| match p.properties().device_type {
                vulkano::device::physical::PhysicalDeviceType::IntegratedGpu => 1,
                vulkano::device::physical::PhysicalDeviceType::DiscreteGpu => 0,
                vulkano::device::physical::PhysicalDeviceType::VirtualGpu => 2,
                vulkano::device::physical::PhysicalDeviceType::Cpu => 3,
                _ => 4,
            })
            .expect("No physical devices available")
    }

    fn get_graphics_queue_family_index(physical_device: Arc<PhysicalDevice>) -> u32 {
        physical_device
            .queue_family_properties()
            .iter()
            .position(|queue_family_properties| {
                queue_family_properties
                    .queue_flags
                    .contains(QueueFlags::GRAPHICS)
            })
            .expect("Could not find a graphical queue family") as u32
    }

    fn create_device(
        physical_device: Arc<PhysicalDevice>,
        queue_family_index: u32,
        enabled_extensions: DeviceExtensions,
    ) -> (Arc<Device>, Arc<Queue>) {
        let (device, mut queues) = Device::new(
            physical_device,
            DeviceCreateInfo {
                // here we pass the desired queue family to use by index
                queue_create_infos: vec![QueueCreateInfo {
                    queue_family_index,
                    ..Default::default()
                }],
                enabled_extensions,
                enabled_features: DeviceFeatures {
                    dynamic_rendering: true,
                    ..DeviceFeatures::empty()
                },
                ..Default::default()
            },
        )
        .expect("failed to create device");

        (device, queues.next().unwrap())
    }
}
