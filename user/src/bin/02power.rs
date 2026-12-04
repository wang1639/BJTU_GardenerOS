#![no_std]
#![no_main]
#![feature(linkage)]

use core::arch::asm;
use core::fmt::{self, Write};
use core::panic::PanicInfo;

const SYSCALL_WRITE: usize = 64;
const SYSCALL_EXIT: usize = 93;
const STDOUT: usize = 1;

fn syscall(id: usize, args: [usize;3]) -> isize {
    let mut ret: isize;
    unsafe {
        asm!("ecall",
            in("x10") args[0],
            in("x11") args[1],
            in("x12") args[2],
            in("x17") id,
            lateout("x10") ret
        );
    }
    ret
}

fn sys_write(fd: usize, buf:&[u8])->isize{
    syscall(SYSCALL_WRITE, [fd, buf.as_ptr() as usize, buf.len()])
}

fn sys_exit(code:i32)->isize{
    syscall(SYSCALL_EXIT,[code as usize,0,0])
}

struct Stdout;
impl Write for Stdout{
    fn write_str(&mut self, s:&str)->fmt::Result{
        sys_write(STDOUT, s.as_bytes());
        Ok(())
    }
}

fn print(args:fmt::Arguments){
    Stdout.write_fmt(args).unwrap();
}

macro_rules! println {
    ($fmt:literal $(,$($arg:tt)+)? )=>{
        print(format_args!(concat!($fmt,"\n") $(,$($arg)+)?));
    }
}

#[panic_handler]
fn panic_handler(info:&PanicInfo)->!{
    let msg = info.message().as_str().unwrap_or("(no message)");
    if let Some(loc)=info.location(){
        println!("Panicked at {}:{}, {}",loc.file(),loc.line(),msg);
    }else{
        println!("Panicked: {}",msg);
    }
    loop{}
}

extern "C"{
    fn start_bss();
    fn end_bss();
}

fn clear_bss(){
    let s = start_bss as usize;
    let e = end_bss as usize;
    (s..e).for_each(|a| unsafe{(a as *mut u8).write_volatile(0);});
}

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start()->!{
    clear_bss();
    sys_exit(main());
    panic!("unreachable after sys_exit!");
}

#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 {
    const SIZE: usize = 10;
    const P: u32 = 3;
    const STEP: usize = 100000;
    const MOD: u32 = 10007;
    let mut pow = [0u32; SIZE];
    let mut index: usize = 0;
    pow[index] = 1;
    for i in 1..=STEP {
        let last = pow[index];
        index = (index + 1) % SIZE;
        pow[index] = last * P % MOD;
        if i % 10000 == 0 {
            println!("{}^{}={}", P, i, pow[index]);
        }
    }
    println!("Test power OK!");
    0
}
