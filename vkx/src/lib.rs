//! # vkx
//! Auto-generated Vulkan bindings with utilities and a loader. Unlike most Vulkan crates in Rust,
//! `vkx` does not parse `vk.xml` directly - it uses Khronos Group's [`vulkan-object`] Python library
//! instead.
//!
//! `vkx` tries to add as much documentation as possible to the generated code, reducing the need to
//! open Vulkan documentation to know some basics regarding an item. It also aliases every generated
//! item to their raw Vulkan API name, so searching `vkx`'s documentation for something like
//! `vkGetBufferDeviceAddressKHR` will get you to [`Device::get_buffer_device_address_khr`].
//!
//! `vkx` does not try to "rustify" the Vulkan API too much - arguments are kept as pointers, and
//! return values through out parameters are kept like that. It also does _not_ introduce lifetimes
//! into structures to add some pseudo-safety to structure chains. However, whenever something can
//! make ethe API nicer, clearly improving ergonomics, without introducing hidden costs, `vkx` will
//! not shy away from doing it.
//!
//! This version of `vkx` has been built against Vulkan
#![doc = concat!(include_str!("../version.md"), ".")]
//!
//! # Quickstart
//! Call [`setup`]: this will dynamically load the Vulkan library using [`libloading`] and build a
//! vtable with all global commands. From there, you can create an instance using either
//! [`create_instance`] (if you want to build vtables yourself) or (the recommended approach)
//! [`Instance::create`].
//!
//! ```rust
//! // always run setup before using vkx!
//! unsafe { vkx::setup().unwrap() };
//!
//! let app_info = vkx::ApplicationInfo {
//!     p_application_name: c"example".as_ptr(),
//!     application_version: vkx::Version::V1_0.get(),
//!     p_engine_name: c"vkx".as_ptr(),
//!     api_version: vkx::Version::V1_3.get(),
//!     ..Default::default()
//! };
//!
//! // note: you should check for validation layer support
//! let instance_layers = &[c"VK_LAYER_KHRONOS_validation".as_ptr()];
//! let instance = vkx::Instance::create(
//!     &vkx::InstanceCreateInfo {
//!         p_application_info: &app_info,
//!         enabled_layer_count: instance_layers.len() as u32,
//!         pp_enabled_layer_names: instance_layers.as_ptr(),
//!         ..Default::default()
//!     },
//!     std::ptr::null(),
//! )
//! .unwrap();
//!
//! // have fun with your instance
//! ```
//!
//! # Dispatchable handles
//! All dispatchable handles are suffixed with `Handle` to indicate they're just the vulkan handle
//! itself: [`InstanceHandle`], [`PhysicalDeviceHandle`], [`DeviceHandle`], [`QueueHandle`] and
//! [`CommandBufferHandle`].
//!
//! However, `vkx` also provides a loader for instance and device level commands that can be used
//! through the special dispatchable handle wrappers: [`Instance`], [`PhysicalDevice`], [`Device`],
//! [`Queue`] and [`CommandBuffer`].
//!
//! These special wrappers can only be created from special methods on their respective parents,
//! e.g. to create a [`Device`], use [`PhysicalDevice::create_device`]. The only exception is
//! [`Instance`] since it is the "entrypoint" and uses [`Instance::create`].
//!
//! The wrappers provide the following conveniences:
//! - They contain methods to allow executing related vulkan commands on them with a slightly nicer
//!   API than you'd get by just calling the function pointers.
//! - They are [`Send`], but not [`Sync`]: while only some of the handles actually need external
//!   synchronization for operations, all of them require it _at least_ for destruction.
//! - They are not [`Clone`]: helps ensuring proper synchronization (the `!Sync`ness of the handles
//!   would be quite useless if you could just clone them and [`Send`] to another thread).
//!
//! However, these wrappers do _not_ destroy themselves on drop - you still need to destroy them
//! properly when needed.
//!
//! # Special items
//! These items are not in the Vulkan API - they're purely `vkx` utilities:
//! - [`Version`]
//! - [`Extension`]
//! - [`SuccessCode`]
//! - [`ErrorCode`]
//! - [`GlobalCommand`]
//! - [`InstanceCommand`]
//! - [`DeviceCommand`]
//! - Dispatchable handle wrappers (mentioned before)
//!
//! # Safety
//! Almost everything is `unsafe`: the Vulkan library is dynamically loaded, so there's no guarantee
//! whatsoever about what it might do. In practice, however, it's just going to be a valid vulkan
//! implementation, and the safety precautions are now on you.
//!
//! In general, you're responsible for guaranteeing your usage of the Vulkan API is [valid] and not
//! undefined behaviour. You also need to ensure pointers and structure-chain lifetimes are correct,
//! and that dispatchable handles outlive their parents.
//!
//! Whenever safety is `vkx` specific, a safety doc comment will explicitly tell you.
//!
//! It's recommended to use the validation layer (`VK_LAYER_KHRONOS_validation`) during development,
//! and don't forget to use the Vulkan Configurator utility from the SDK too.
//!
//! # Windowing
//! `vkx` has support for [`raw_window_handle`] through the `window` module. Enable the `window`
//! feature flag to use it (it is enabled by default).
//!
//! # Memory Allocation
//! Consider using the [Vulkan Memory Allocator (VMA)] to handle memory allocation. The crate
//! `vkx-vma` contains auto-generated bindings to it using `vkx`.
//!
//! [`vulkan-object`]: https://github.com/KhronosGroup/vulkan-object
//! [valid]: https://docs.vulkan.org/guide/latest/validation_overview.html#_valid_usage_vu
//! [Vulkan Memory Allocator (VMA)]: https://gpuopen-librariesandsdks.github.io/VulkanMemoryAllocator/html/index.html

#![feature(doc_cfg)]

mod internal;
mod loader;
mod platform;

#[cfg(feature = "window")]
pub mod window;

// auto generated modules
mod commands;
mod consts;
mod consts_inner;
mod enums;
mod flags;
mod fn_ptrs;
mod handles;
mod structs;

pub use commands::*;
pub use consts::*;
pub use enums::*;
pub use flags::*;
pub use fn_ptrs::*;
pub use handles::*;
pub use internal::*;
pub use loader::*;
pub use structs::*;

pub use libloading;
