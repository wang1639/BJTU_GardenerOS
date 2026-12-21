use crate::task::{
    suspend_current_and_run_next,
    exit_current_and_run_next,
    current_task,
    current_user_token,
    add_task,
    TaskControlBlock,
};
use crate::loader::get_app_data_by_name;
use crate::mm::{translated_refmut, translated_str};
use crate::timer::get_time_ms;
use alloc::sync::Arc;

pub fn sys_exit(exit_code: i32) -> ! {
    println!("[kernel] Application exited with code {}", exit_code);
    exit_current_and_run_next(exit_code);
}

pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}

pub fn sys_get_time() -> isize {
    get_time_ms() as isize
}

pub fn sys_getpid() -> isize {
    current_task().unwrap().getpid() as isize
}

pub fn sys_fork() -> isize {
    let child = current_task().unwrap().fork();
    let pid = child.getpid();
    // The parent already advanced sepc past ecall before copying the trap context.
    child.inner_exclusive_access().get_trap_cx().x[10] = 0;
    add_task(child);
    pid as isize
}

pub fn sys_exec(path: *const u8) -> isize {
    let Some(path) = translated_str(current_user_token(), path) else {
        return -1;
    };
    let Some(data) = get_app_data_by_name(&path) else {
        return -1;
    };
    current_task().unwrap().exec(data);
    0
}

/// Return -1 for no matching child, or -2 if matching children are still running.
pub fn sys_waitpid(pid: isize, exit_code_ptr: *mut i32) -> isize {
    let task = current_task().unwrap();
    let mut inner = task.inner_exclusive_access();
    let matches_pid = |child: &Arc<TaskControlBlock>| pid == -1 || pid as usize == child.getpid();
    if !inner.children.iter().any(matches_pid) {
        return -1;
    }
    let Some(index) = inner.children.iter().position(|child| {
        matches_pid(child) && child.inner_exclusive_access().is_zombie()
    }) else {
        return -2;
    };
    let Some(exit_code) = translated_refmut(inner.get_user_token(), exit_code_ptr) else {
        return -1;
    };
    let child = inner.children.remove(index);
    assert_eq!(Arc::strong_count(&child), 1);
    *exit_code = child.inner_exclusive_access().exit_code;
    child.getpid() as isize
}
