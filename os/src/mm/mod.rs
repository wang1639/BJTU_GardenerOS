mod heap_allocator;
mod address;
mod frame_allocator;
mod page_table;
mod memory_set;

#[allow(unused)]
pub use heap_allocator::{init_heap,heap_test};
pub use address::{PhysAddr,VirtAddr,PhysPageNum,VirtPageNum,VPNRange,StepByOne};
#[allow(unused)]
pub use frame_allocator::{FrameTracker,frame_alloc,init_frame_allocator,frame_allocator_test};
pub use page_table::{PageTableEntry, translated_byte_buffer, translated_refmut, translated_str};
pub use memory_set::{MemorySet,KERNEL_SPACE,MapPermission,remap_test};

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}
