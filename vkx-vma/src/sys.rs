#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(
    rustdoc::broken_intra_doc_links,
    reason = "doc comments are best effort, some links are broken and thats ok"
)]

type VkAllocationCallbacks = vkx::AllocationCallbacks;
// type VkBindBufferMemoryInfo = vkx::BindBufferMemoryInfo;
// type VkBindImageMemoryInfo = vkx::BindImageMemoryInfo;
type VkBool32 = vkx::Bool32;
type VkBuffer = vkx::Buffer;
// type VkBufferCopy = vkx::BufferCopy;
type VkBufferCreateInfo = vkx::BufferCreateInfo;
// type VkBufferMemoryRequirementsInfo2 = vkx::BufferMemoryRequirementsInfo2;
// type VkCommandBuffer = vkx::CommandBufferHandle;
type VkDevice = vkx::DeviceHandle;
// type VkDeviceBufferMemoryRequirements = vkx::DeviceBufferMemoryRequirements;
// type VkDeviceImageMemoryRequirements = vkx::DeviceImageMemoryRequirements;
type VkDeviceMemory = vkx::DeviceMemory;
type VkDeviceSize = vkx::DeviceSize;
type VkExternalMemoryHandleTypeFlagsKHR = vkx::ExternalMemoryHandleTypeFlagsKHR;
// type VkFlags = u32;
// type VkFormat = vkx::Format;
type VkImage = vkx::Image;
type VkImageCreateInfo = vkx::ImageCreateInfo;
// type VkImageLayout = vkx::ImageLayout;
// type VkImageMemoryRequirementsInfo2 = vkx::ImageMemoryRequirementsInfo2;
// type VkImageType = vkx::ImageType;
type VkInstance = vkx::InstanceHandle;
// type VkInternalAllocationType = vkx::InternalAllocationType;
// type VkMappedMemoryRange = vkx::MappedMemoryRange;
// type VkMemoryAllocateInfo = vkx::MemoryAllocateInfo;
// type VkMemoryMapFlags = vkx::MemoryMapFlags;
type VkMemoryPropertyFlags = vkx::MemoryPropertyFlags;
type VkMemoryRequirements = vkx::MemoryRequirements;
// type VkMemoryRequirements2 = vkx::MemoryRequirements2;
type VkPhysicalDevice = vkx::PhysicalDeviceHandle;
type VkPhysicalDeviceMemoryProperties = vkx::PhysicalDeviceMemoryProperties;
// type VkPhysicalDeviceMemoryProperties2 = vkx::PhysicalDeviceMemoryProperties2;
type VkPhysicalDeviceProperties = vkx::PhysicalDeviceProperties;
// type VkPhysicalDeviceProperties2 = vkx::PhysicalDeviceProperties2;
type VkResult = vkx::ResultCode;
// type VkSampleCountFlagBits = vkx::SampleCountFlags;
// type VkStructureType = vkx::StructureType;
// type VkSystemAllocationScope = vkx::SystemAllocationScope;

type PFN_vkAllocateMemory = Option<vkx::FnAllocateMemory>;
type PFN_vkBindBufferMemory = Option<vkx::FnBindBufferMemory>;
type PFN_vkBindBufferMemory2KHR = Option<vkx::FnBindBufferMemory2KHR>;
type PFN_vkBindImageMemory = Option<vkx::FnBindImageMemory>;
type PFN_vkBindImageMemory2KHR = Option<vkx::FnBindImageMemory2KHR>;
type PFN_vkCmdCopyBuffer = Option<vkx::FnCmdCopyBuffer>;
type PFN_vkCreateBuffer = Option<vkx::FnCreateBuffer>;
type PFN_vkCreateImage = Option<vkx::FnCreateImage>;
type PFN_vkDestroyBuffer = Option<vkx::FnDestroyBuffer>;
type PFN_vkDestroyImage = Option<vkx::FnDestroyImage>;
type PFN_vkFlushMappedMemoryRanges = Option<vkx::FnFlushMappedMemoryRanges>;
type PFN_vkFreeMemory = Option<vkx::FnFreeMemory>;
type PFN_vkGetBufferMemoryRequirements = Option<vkx::FnGetBufferMemoryRequirements>;
type PFN_vkGetBufferMemoryRequirements2KHR = Option<vkx::FnGetBufferMemoryRequirements2KHR>;
type PFN_vkGetDeviceBufferMemoryRequirementsKHR =
    Option<vkx::FnGetDeviceBufferMemoryRequirementsKHR>;
type PFN_vkGetDeviceImageMemoryRequirementsKHR = Option<vkx::FnGetDeviceImageMemoryRequirementsKHR>;
type PFN_vkGetDeviceProcAddr = Option<vkx::FnGetDeviceProcAddr>;
type PFN_vkGetImageMemoryRequirements = Option<vkx::FnGetImageMemoryRequirements>;
type PFN_vkGetImageMemoryRequirements2KHR = Option<vkx::FnGetImageMemoryRequirements2KHR>;
type PFN_vkGetInstanceProcAddr = Option<vkx::FnGetInstanceProcAddr>;
type PFN_vkGetPhysicalDeviceMemoryProperties = Option<vkx::FnGetPhysicalDeviceProperties>;
type PFN_vkGetPhysicalDeviceMemoryProperties2KHR =
    Option<vkx::FnGetPhysicalDeviceMemoryProperties2KHR>;
type PFN_vkGetPhysicalDeviceProperties = Option<vkx::FnGetPhysicalDeviceProperties>;
type PFN_vkGetPhysicalDeviceProperties2KHR = Option<vkx::FnGetPhysicalDeviceProperties2KHR>;
type PFN_vkInvalidateMappedMemoryRanges = Option<vkx::FnInvalidateMappedMemoryRanges>;
type PFN_vkMapMemory = Option<vkx::FnMapMemory>;
type PFN_vkUnmapMemory = Option<vkx::FnUnmapMemory>;

type AllocationCreateFlags = AllocationCreateFlagBits;
type AllocatorCreateFlags = AllocatorCreateFlagBits;
type DefragmentationFlags = DefragmentationFlagBits;
type PoolCreateFlags = PoolCreateFlagBits;
type VirtualAllocationCreateFlags = VirtualAllocationCreateFlagBits;
type VirtualBlockCreateFlags = VirtualBlockCreateFlagBits;

unsafe impl Send for Allocator {}
unsafe impl Send for Allocation {}
unsafe impl Send for DefragmentationContext {}
unsafe impl Send for Pool {}
unsafe impl Send for VirtualAllocation {}
unsafe impl Send for VirtualBlock {}

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
