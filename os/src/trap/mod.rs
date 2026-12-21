use core::arch::asm;
use crate::config::TRAMPOLINE;

mod context;
pub use context::{TrapContext, TaskContext};

unsafe extern "C" {
    fn __alltraps();
    fn __restore();
}

use riscv::register::{
    stvec, scause, stval, sepc,
    scause::{Trap, Exception, Interrupt},
    stvec::TrapMode,
};
use crate::syscall::syscall;
use crate::task::{
    current_user_token,
    current_trap_cx,
    suspend_current_and_run_next,
    exit_current_and_run_next,
};
use crate::timer::set_next_trigger;

pub fn init() {
    set_kernel_trap_entry();
}
fn set_kernel_trap_entry() {
    unsafe {
        stvec::write(trap_from_kernel as *const () as usize, TrapMode::Direct);
    }
}
fn set_user_trap_entry() {
    unsafe {
        stvec::write(TRAMPOLINE as *const () as usize, TrapMode::Direct);
    }
}

#[unsafe(no_mangle)]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            let cx = current_trap_cx();
            cx.sepc += 4;
            let result = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]);
            // exec replaces the address space containing the old trap context.
            current_trap_cx().x[10] = result as usize;
        }
        Trap::Exception(Exception::StoreFault) |
        Trap::Exception(Exception::StorePageFault) |
        Trap::Exception(Exception::InstructionFault) |
        Trap::Exception(Exception::InstructionPageFault) |
        Trap::Exception(Exception::LoadFault) |
        Trap::Exception(Exception::LoadPageFault) => {
            println!(
                "[kernel] {:?} in application, bad addr = {:#x}, bad instruction = {:#x}, core dumped.",
                scause.cause(), stval, current_trap_cx().sepc,
            );
            exit_current_and_run_next(-2);
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next(-3);
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            suspend_current_and_run_next();
        }
        _ => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", scause.cause(), stval);
        }
    }
    trap_return();
}

#[unsafe(no_mangle)]
pub fn trap_return() -> ! {
    set_user_trap_entry();
    let trap_cx_ptr = crate::config::TRAP_CONTEXT;
    let user_satp = current_user_token();
    let restore_va = __restore as *const () as usize - __alltraps as *const () as usize + crate::config::TRAMPOLINE;
    unsafe {
        asm!(
            "fence.i",
            "jr {restore_va}",
            restore_va = in(reg) restore_va,
            in("a0") trap_cx_ptr,
            in("a1") user_satp,
            options(noreturn)
        );
    }
}

#[unsafe(no_mangle)]
pub fn trap_from_kernel() -> ! {
    // 打印内核态异常关键寄存器：scause / sepc / stval
    let scause_val = scause::read();
    let sepc_val = sepc::read();
    let stval_val = stval::read();
    println!(
        ">>> kernel trap debug: scause={:#x}, sepc={:#x}, stval={:#x}",
        scause_val.bits(),
        sepc_val,
        stval_val
    );
    panic!("a trap from kernel!");
}

pub fn enable_timer_interrupt() {
    unsafe { riscv::register::sie::set_stimer() }
}
