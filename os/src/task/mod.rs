mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use crate::loader::get_app_data_by_name;
use crate::trap::TaskContext;
use alloc::sync::Arc;
use lazy_static::lazy_static;
use pid::{KernelStack, PidHandle, pid_alloc};
use processor::{schedule, take_current_task};
use switch::__switch;
pub use task::{TaskControlBlock, TaskStatus};

pub use manager::add_task;
pub use processor::{current_task, current_trap_cx, current_user_token, run_tasks};

lazy_static! {
    static ref INITPROC: Arc<TaskControlBlock> = Arc::new(
        TaskControlBlock::new(get_app_data_by_name("initproc").unwrap())
    );
}

pub fn add_initproc() {
    add_task(INITPROC.clone());
}

pub fn suspend_current_and_run_next() {
    let task = take_current_task().unwrap();
    let mut inner = task.inner_exclusive_access();
    inner.task_status = TaskStatus::Ready;
    let task_cx = &raw mut inner.task_cx;
    drop(inner);

    add_task(task);
    schedule(task_cx);
}

pub fn exit_current_and_run_next(exit_code: i32) -> ! {
    let task = take_current_task().unwrap();
    if Arc::ptr_eq(&task, &INITPROC) {
        panic!("initproc exited with code {}", exit_code);
    }
    let mut inner = task.inner_exclusive_access();
    inner.task_status = TaskStatus::Zombie;
    inner.exit_code = exit_code;
    {
        let mut init = INITPROC.inner_exclusive_access();
        for child in inner.children.drain(..) {
            child.inner_exclusive_access().parent = Some(Arc::downgrade(&INITPROC));
            init.children.push(child);
        }
    }
    inner.memory_set.recycle_data_pages();
    drop(inner);
    drop(task);

    let mut unused = TaskContext::zero_init();
    schedule(&raw mut unused);
    unreachable!("a zombie process was scheduled");
}
