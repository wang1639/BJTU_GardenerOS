use super::{TaskContext, TaskControlBlock, TaskStatus, __switch, manager::fetch_task};
use crate::sync::UPSafeCell;
use crate::trap::TrapContext;
use alloc::sync::Arc;
use lazy_static::lazy_static;

struct Processor {
    current: Option<Arc<TaskControlBlock>>,
    idle_task_cx: TaskContext,
}

impl Processor {
    fn new() -> Self {
        Self { current: None, idle_task_cx: TaskContext::zero_init() }
    }

    fn idle_task_cx_ptr(&mut self) -> *mut TaskContext {
        &raw mut self.idle_task_cx
    }
}

lazy_static! {
    static ref PROCESSOR: UPSafeCell<Processor> = unsafe { UPSafeCell::new(Processor::new()) };
}

pub fn run_tasks() -> ! {
    loop {
        if let Some(task) = fetch_task() {
            let mut inner = task.inner_exclusive_access();
            inner.task_status = TaskStatus::Running;
            let next_cx = &raw const inner.task_cx;
            drop(inner);

            let mut processor = PROCESSOR.exclusive_access();
            processor.current = Some(task);
            let idle_cx = processor.idle_task_cx_ptr();
            drop(processor);

            unsafe { __switch(idle_cx, next_cx) };
        }
    }
}

pub fn take_current_task() -> Option<Arc<TaskControlBlock>> {
    PROCESSOR.exclusive_access().current.take()
}

pub fn current_task() -> Option<Arc<TaskControlBlock>> {
    PROCESSOR.exclusive_access().current.clone()
}

pub fn current_user_token() -> usize {
    current_task().unwrap().inner_exclusive_access().get_user_token()
}

pub fn current_trap_cx() -> &'static mut TrapContext {
    current_task().unwrap().inner_exclusive_access().get_trap_cx()
}

pub fn schedule(current_cx: *mut TaskContext) {
    let idle_cx = PROCESSOR.exclusive_access().idle_task_cx_ptr();
    unsafe { __switch(current_cx, idle_cx) };
}
