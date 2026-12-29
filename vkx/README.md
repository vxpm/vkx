# vkx
Auto-generated Vulkan bindings with utilities and a loader. Unlike most Vulkan crates in Rust,
`vkx` does not parse `vk.xml` directly - it uses Khronos Group's [`vulkan-object`] Python library
instead.

`vkx` tries to add as much documentation as possible to the generated code, reducing the need to
open Vulkan documentation to know some basics regarding an item. It also aliases every generated
item to their raw Vulkan API name, so searching `vkx`'s documentation for something like
`vkGetBufferDeviceAddressKHR` will get you to `Device::get_buffer_device_address_khr`.

`vkx` does not try to "rustify" the Vulkan API too much - arguments are kept as pointers, and
return values through out parameters are kept like that. It also does _not_ introduce lifetimes
into structures to add some pseudo-safety to structure chains. However, whenever something can
make the API nicer, clearly improving ergonomics, without introducing hidden costs, `vkx` will
not shy away from doing it.

See the crate's top level documentation for more information.
