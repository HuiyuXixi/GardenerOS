mod heap_allocator;
mod address;
mod frame_allocator;
mod page_table;
mod memory_set;

use address::{VPNRange, StepByOne};
pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};
pub use frame_allocator::{FrameTracker, frame_alloc};
use page_table::{PTEFlags, PageTable};
pub use page_table::PageTableEntry;
pub use memory_set::{MemorySet, MapPermission, KERNEL_SPACE};
pub use memory_set::remap_test;

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
}
