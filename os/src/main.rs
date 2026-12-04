#![no_std]
#![no_main]
#[macro_use]
mod console;
mod lang_items;
mod sbi;
use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

unsafe extern "C" {
    fn sbss();
    fn ebss();
    fn stext();
    fn etext();
    fn srodata();
    fn erodata();
    fn sdata();
    fn edata();
    fn boot_stack();
    fn boot_stack_top();
}

fn clear_bss() {
    let sbss_ptr = sbss as usize;
    let ebss_ptr = ebss as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[unsafe(no_mangle)]
pub unsafe fn rust_main() -> ! {
    clear_bss();

    println!("Hello, world!");
    println!(".text [{:#x}, {:#x})", stext as usize, etext as usize);
    println!(".rodata [{:#x}, {:#x})", srodata as usize, erodata as usize);
    println!(".data [{:#x}, {:#x})", sdata as usize, edata as usize);
    println!(
        "boot_stack [{:#x}, {:#x})",
        boot_stack as usize, boot_stack_top as usize
    );
    println!(".bss [{:#x}, {:#x})", sbss as usize, ebss as usize);
    println!("Hello, world!");

    panic!("Shutdown machine!");
}
