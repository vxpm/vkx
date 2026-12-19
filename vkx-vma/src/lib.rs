//! # vkx-vma
//! Auto-generated
//! [Vulkan Memory Allocator (VMA)](https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/index.html)
//! bindings for usage with [`vkx`]. For information on how to use VMA, take a look at
//! [the official docs](https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/index.html).
//!
//! Documentation of items in this crate comes straight from the library.
//!
//! # Convenience methods
//! Handles in this crate (e.g. [`Allocator`]) contain some convenience methods wrapping the free
//! functions. It's recommended you use them as they remove some of the boilerplate of the library.
//!
//! Not all functions have convenience methods yet.

mod sys;

use core::ffi;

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
            vk_map_memory: get_device!(vkMapMemory),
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

impl Allocator {
    /// Wrapper around [`create_allocator`] provided by `vkx-vma`.
    pub unsafe fn create(info: &AllocatorCreateInfo) -> Result<Self, vkx::ErrorCode> {
        let mut allocator = Allocator::default();
        let result = unsafe { create_allocator(info, &mut allocator) };
        result.split().map(|_| allocator)
    }

    /// Wrapper around [`destroy_allocator`] provided by `vkx-vma`.
    pub unsafe fn destroy(&self) {
        unsafe { destroy_allocator(self.clone()) };
    }

    /// Wrapper around [`create_buffer`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn create_buffer(
        &self,
        buffer_create_info: &vkx::BufferCreateInfo,
        allocation_create_info: &AllocationCreateInfo,
    ) -> Result<(vkx::Buffer, Allocation, AllocationInfo), vkx::ErrorCode> {
        let mut buffer = vkx::Buffer::default();
        let mut allocation = Allocation::default();
        let mut allocation_info = AllocationInfo::default();

        let result = unsafe {
            create_buffer(
                self.clone(),
                buffer_create_info,
                allocation_create_info,
                &mut buffer,
                &mut allocation,
                &mut allocation_info,
            )
        };

        result
            .split()
            .map(|_| (buffer, allocation, allocation_info))
    }

    /// Wrapper around [`create_image`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn create_image(
        &self,
        image_create_info: &vkx::ImageCreateInfo,
        allocation_create_info: &AllocationCreateInfo,
    ) -> Result<(vkx::Image, Allocation, AllocationInfo), vkx::ErrorCode> {
        let mut image = vkx::Image::default();
        let mut allocation = Allocation::default();
        let mut allocation_info = AllocationInfo::default();

        let result = unsafe {
            create_image(
                self.clone(),
                image_create_info,
                allocation_create_info,
                &mut image,
                &mut allocation,
                &mut allocation_info,
            )
        };

        result.split().map(|_| (image, allocation, allocation_info))
    }

    /// Wrapper around [`destroy_buffer`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn destroy_buffer(&self, buffer: vkx::Buffer, allocation: Allocation) {
        unsafe { destroy_buffer(self.clone(), buffer, allocation) };
    }

    /// Wrapper around [`destroy_buffer`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn destroy_image(&self, image: vkx::Image, allocation: Allocation) {
        unsafe { destroy_image(self.clone(), image, allocation) };
    }

    /// Wrapper around [`set_allocation_name`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn set_allocation_name(&self, allocation: &Allocation, name: &ffi::CStr) {
        unsafe { set_allocation_name(self.clone(), allocation.clone(), name.as_ptr()) };
    }

    /// Wrapper around [`map_memory`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn map_memory(
        &self,
        allocation: &Allocation,
    ) -> Result<*mut ffi::c_void, vkx::ErrorCode> {
        let mut ptr = std::ptr::null_mut();
        let result = unsafe { map_memory(self.clone(), allocation.clone(), &mut ptr) };
        result.split().map(|_| ptr)
    }

    /// Wrapper around [`unmap_memory`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn unmap_memory(&self, allocation: &Allocation) {
        unsafe { unmap_memory(self.clone(), allocation.clone()) };
    }

    /// Wrapper around [`flush_allocation`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn flush_allocation(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        size: vkx::DeviceSize,
    ) -> Result<(), vkx::ErrorCode> {
        unsafe { flush_allocation(self.clone(), allocation.clone(), offset, size) }
            .split()
            .map(|_| ())
    }

    /// Wrapper around [`invalidate_allocation`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn invalidate_allocation(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        size: vkx::DeviceSize,
    ) -> Result<(), vkx::ErrorCode> {
        unsafe { invalidate_allocation(self.clone(), allocation.clone(), offset, size) }
            .split()
            .map(|_| ())
    }

    /// Wrapper around [`copy_memory_to_allocation`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn copy_memory_to_allocation(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        src: *const ffi::c_void,
        size: vkx::DeviceSize,
    ) -> Result<(), vkx::ErrorCode> {
        unsafe { copy_memory_to_allocation(self.clone(), src, allocation.clone(), offset, size) }
            .split()
            .map(|_| ())
    }

    /// Wrapper around [`copy_memory_to_allocation`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn copy_slice_to_allocation(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        src: *const [u8],
    ) -> Result<(), vkx::ErrorCode> {
        unsafe {
            self.copy_memory_to_allocation(
                allocation,
                offset,
                src.cast(),
                src.len() as vkx::DeviceSize,
            )
        }
    }

    /// Wrapper around [`copy_allocation_to_memory`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn copy_allocation_to_memory(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        dst: *mut ffi::c_void,
        size: vkx::DeviceSize,
    ) -> Result<(), vkx::ErrorCode> {
        unsafe { copy_allocation_to_memory(self.clone(), allocation.clone(), offset, dst, size) }
            .split()
            .map(|_| ())
    }

    /// Wrapper around [`copy_allocation_to_memory`] provided by `vkx-vma`.
    #[inline(always)]
    pub unsafe fn copy_allocation_to_slice(
        &self,
        allocation: &Allocation,
        offset: vkx::DeviceSize,
        dst: *mut [u8],
    ) -> Result<(), vkx::ErrorCode> {
        unsafe {
            self.copy_allocation_to_memory(
                allocation,
                offset,
                dst.cast(),
                dst.len() as vkx::DeviceSize,
            )
        }
    }

    /// Wrapper around [`check_corruption`] provided by `vkx-vma`.
    pub unsafe fn check_corruption(&self, memory_type_bits: u32) -> Result<(), vkx::ErrorCode> {
        unsafe { check_corruption(self.clone(), memory_type_bits) }
            .split()
            .map(|_| ())
    }

    /// Wrapper around [`calculate_statistics`] provided by `vkx-vma`.
    pub unsafe fn calculate_statistics(&self) -> TotalStatistics {
        let mut statistics = TotalStatistics::default();
        unsafe { calculate_statistics(self.clone(), &mut statistics) };
        statistics
    }

    /// Wrapper around [`get_heap_budgets`] provided by `vkx-vma`.
    pub unsafe fn get_heap_budgets(&self) -> Budget {
        let mut budget = Budget::default();
        unsafe { get_heap_budgets(self.clone(), &mut budget) };
        budget
    }

    /// Wrapper around [`build_stats_string`] and [`free_stats_string`] provided by `vkx-vma`.
    pub unsafe fn build_stats_string(&self, detailed: bool) -> String {
        let mut cstr_ptr = Default::default();
        unsafe { build_stats_string(self.clone(), &mut cstr_ptr, detailed.into()) };

        let cstr = unsafe { ffi::CStr::from_ptr(cstr_ptr) };
        let string = cstr.to_string_lossy().into_owned();
        unsafe { free_stats_string(self.clone(), cstr_ptr) };

        string
    }
}
