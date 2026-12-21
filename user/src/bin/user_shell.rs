#![no_std]
#![no_main]

extern crate alloc;

use alloc::string::String;
use user_lib::console::getchar;
use user_lib::{exec, fork, print, println, waitpid};

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Rust user shell");
    let mut line = String::new();
    print!(">> ");
    loop {
        let c = getchar();
        match c {
            b'\n' | b'\r' => {
                println!("");
                if !line.is_empty() {
                    line.push('\0');
                    let pid = fork();
                    if pid == 0 {
                        if exec(&line) == -1 {
                            println!("Error when executing!");
                            return -4;
                        }
                        unreachable!();
                    }
                    let mut exit_code = 0;
                    let exit_pid = waitpid(pid as usize, &mut exit_code);
                    assert_eq!(pid, exit_pid);
                    println!("Shell: Process {} exited with code {}", pid, exit_code);
                    line.clear();
                }
                print!(">> ");
            }
            0x08 | 0x7f => {
                if line.pop().is_some() {
                    print!("\x08 \x08");
                }
            }
            b' '..=b'~' => {
                print!("{}", c as char);
                line.push(c as char);
            }
            _ => {}
        }
    }
}
