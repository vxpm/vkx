//! # vkx-vma
//! Auto-generated
//! [Vulkan Memory Allocator (VMA)](https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/index.html)
//! bindings for usage with [`vkx`]. For information on how to use VMA, take a look at
//! [the official docs](https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/index.html).
//!
//! Documentation of items in this crate comes straight from the library.

mod sys;

pub use sys::*;

impl VulkanFunctions {
    /// Creates a new [`VulkanFunctions`], extracting function pointers from the given instance and
    /// device. The version should match the loader version.
    pub fn new(version: vkx::Version, instance: &vkx::Instance, device: &vkx::Device) -> Self {
        macro_rules! get_instance {
            ($cmd:ident) => {
                unsafe {
                    std::mem::transmute::<Option<vkx::FnVoidFunction>, Option<_>>(
                        instance.get_cmd_ptr(vkx::InstanceCommand::$cmd),
                    )
                }
            };
        }

        macro_rules! get_device {
            ($cmd:ident) => {
                unsafe {
                    std::mem::transmute::<Option<vkx::FnVoidFunction>, Option<_>>(
                        device.get_cmd_ptr(vkx::DeviceCommand::$cmd),
                    )
                }
            };
        }

        let loader = vkx::get_loader_cmd_ptrs();
        Self {
            vk_get_instance_proc_addr: Some(loader.get_instance_proc_addr),
            vk_get_device_proc_addr: Some(loader.get_device_proc_addr),
            vk_get_physical_device_properties: get_instance!(vkGetPhysicalDeviceProperties),
            vk_get_physical_device_memory_properties: get_instance!(
                vkGetPhysicalDeviceMemoryProperties
            ),
            vk_allocate_memory: get_device!(vkAllocateMemory),
            vk_free_memory: get_device!(vkFreeMemory),
            vk_map_memory: get_device!(vkAllocateMemory),
            vk_unmap_memory: get_device!(vkUnmapMemory),
            vk_flush_mapped_memory_ranges: get_device!(vkFlushMappedMemoryRanges),
            vk_invalidate_mapped_memory_ranges: get_device!(vkInvalidateMappedMemoryRanges),
            vk_bind_buffer_memory: get_device!(vkBindBufferMemory),
            vk_bind_image_memory: get_device!(vkBindImageMemory),
            vk_get_buffer_memory_requirements: get_device!(vkGetBufferMemoryRequirements),
            vk_get_image_memory_requirements: get_device!(vkGetImageMemoryRequirements),
            vk_create_buffer: get_device!(vkCreateBuffer),
            vk_destroy_buffer: get_device!(vkDestroyBuffer),
            vk_create_image: get_device!(vkCreateImage),
            vk_destroy_image: get_device!(vkDestroyImage),
            vk_cmd_copy_buffer: get_device!(vkCmdCopyBuffer),
            vk_get_buffer_memory_requirements_2_khr: if version >= vkx::Version::V1_1 {
                get_device!(vkGetBufferMemoryRequirements2)
            } else {
                get_device!(vkGetBufferMemoryRequirements2KHR)
            },
            vk_get_image_memory_requirements_2_khr: if version >= vkx::Version::V1_1 {
                get_device!(vkGetImageMemoryRequirements2)
            } else {
                get_device!(vkGetImageMemoryRequirements2KHR)
            },
            vk_bind_buffer_memory_2_khr: if version >= vkx::Version::V1_1 {
                get_device!(vkBindBufferMemory2)
            } else {
                get_device!(vkBindBufferMemory2KHR)
            },
            vk_bind_image_memory_2_khr: if version >= vkx::Version::V1_1 {
                get_device!(vkBindImageMemory2)
            } else {
                get_device!(vkBindImageMemory2KHR)
            },
            vk_get_physical_device_memory_properties_2_khr: if version >= vkx::Version::V1_1 {
                get_instance!(vkGetPhysicalDeviceMemoryProperties2)
            } else {
                get_instance!(vkGetPhysicalDeviceMemoryProperties2KHR)
            },
            vk_get_device_buffer_memory_requirements: get_device!(
                vkGetDeviceBufferMemoryRequirements
            ),
            vk_get_device_image_memory_requirements: get_device!(
                vkGetDeviceImageMemoryRequirements
            ),
            vk_get_memory_win_32_handle_khr: std::ptr::null_mut(),
            vk_get_physical_device_properties_2_khr: if version >= vkx::Version::V1_1 {
                get_instance!(vkGetPhysicalDeviceProperties2)
            } else {
                get_instance!(vkGetPhysicalDeviceProperties2KHR)
            },
        }
    }
}
