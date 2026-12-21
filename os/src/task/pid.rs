use crate::config::{KERNEL_STACK_SIZE, PAGE_SIZE, TRAMPOLINE};
use crate::mm::{KERNEL_SPACE, MapPermission, VirtAddr};
use crate::sync::UPSafeCell;
use alloc::vec::Vec;
use lazy_static::lazy_static;

pub struct PidHandle(pub usize);

struct PidAllocator {
    current: usize,
    recycled: Vec<usize>,
}

impl PidAllocator {
    fn new() -> Self {
        Self { current: 0, recycled: Vec::new() }
    }

    fn alloc(&mut self) -> PidHandle {
        if let Some(pid) = self.recycled.pop() {
            PidHandle(pid)
        } else {
            let pid = self.current;
            self.current += 1;
            PidHandle(pid)
        }
    }

    fn dealloc(&mut self, pid: usize) {
        assert!(pid < self.current);
        assert!(!self.recycled.contains(&pid), "pid {} has been deallocated", pid);
        self.recycled.push(pid);
    }
}

lazy_static! {
    static ref PID_ALLOCATOR: UPSafeCell<PidAllocator> =
        unsafe { UPSafeCell::new(PidAllocator::new()) };
}

pub fn pid_alloc() -> PidHandle {
    PID_ALLOCATOR.exclusive_access().alloc()
}

impl Drop for PidHandle {
    fn drop(&mut self) {
        PID_ALLOCATOR.exclusive_access().dealloc(self.0);
    }
}

pub struct KernelStack {
    pid: usize,
}

/// Return the bottom and top of the stack, with a guard page between stacks.
fn kernel_stack_position(pid: usize) -> (usize, usize) {
    let top = TRAMPOLINE - pid * (KERNEL_STACK_SIZE + PAGE_SIZE);
    (top - KERNEL_STACK_SIZE, top)
}

impl KernelStack {
    pub fn new(pid: &PidHandle) -> Self {
        let (bottom, top) = kernel_stack_position(pid.0);
        KERNEL_SPACE.exclusive_access().insert_framed_area(
            bottom.into(),
            top.into(),
            MapPermission::R | MapPermission::W,
        );
        Self { pid: pid.0 }
    }

    #[allow(dead_code)]
    pub fn push_on_top<T>(&self, value: T) -> *mut T {
        let ptr = (self.get_top() - core::mem::size_of::<T>()) as *mut T;
        unsafe { ptr.write(value) };
        ptr
    }

    pub fn get_top(&self) -> usize {
        kernel_stack_position(self.pid).1
    }
}

impl Drop for KernelStack {
    fn drop(&mut self) {
        let (bottom, _) = kernel_stack_position(self.pid);
        KERNEL_SPACE.exclusive_access().remove_area_with_start_vpn(VirtAddr::from(bottom).floor());
    }
}
