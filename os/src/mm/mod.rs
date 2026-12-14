mod heap_allocator;
mod page_table;
mod address;

pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};
use page_table::PTEFlags;
pub use page_table::PageTableEntry;

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
}
