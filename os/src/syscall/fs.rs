use crate::mm::{translated_byte_buffer, translated_refmut};
use crate::sbi::console_getchar;
use crate::task::{current_user_token, suspend_current_and_run_next};
const FD_STDIN: usize = 0;
const FD_STDOUT: usize = 1;

pub fn sys_read(fd: usize, buf: *mut u8, len: usize) -> isize {
    if fd != FD_STDIN || len != 1 {
        return -1;
    }
    let Some(byte) = translated_refmut(current_user_token(), buf) else {
        return -1;
    };
    loop {
        let ch = console_getchar();
        if ch <= u8::MAX as usize && ch != 0 {
            *byte = ch as u8;
            return 1;
        }
        suspend_current_and_run_next();
    }
}

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDOUT => {
            let buffers = translated_byte_buffer(current_user_token(), buf, len);
            for buffer in buffers {
                print!("{}", core::str::from_utf8(buffer).unwrap());
            }
            len as isize
        },
        _ => {
            panic!("Unsupported fd in sys_write!");
        }
    }
}
