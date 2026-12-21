use alloc::vec::Vec;
use lazy_static::lazy_static;

pub fn get_num_app() -> usize {
    unsafe extern "C" { fn _num_app(); }
    unsafe { (_num_app as *const () as *const usize).read_volatile() }
}
pub fn get_app_data(app_id: usize) -> &'static [u8] {
    unsafe extern "C" { fn _num_app(); }
    let num_app_ptr = _num_app as *const () as *const usize;
    let num_app = get_num_app();
    let app_start = unsafe {
        core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1)
    };
    assert!(app_id < num_app);
    unsafe {
        core::slice::from_raw_parts(
            app_start[app_id] as *const u8,
            app_start[app_id + 1] - app_start[app_id]
        )
    }
}
lazy_static! {
    static ref APP_NAMES: Vec<&'static str> = {
        unsafe extern "C" { fn _app_names(); }
        let mut start = _app_names as *const () as *const u8;
        let mut names = Vec::with_capacity(get_num_app());
        unsafe {
            for _ in 0..get_num_app() {
                let mut len = 0;
                while start.add(len).read() != 0 {
                    len += 1;
                }
                let bytes = core::slice::from_raw_parts(start, len);
                names.push(core::str::from_utf8(bytes).unwrap());
                start = start.add(len + 1);
            }
        }
        names
    };
}

pub fn get_app_data_by_name(name: &str) -> Option<&'static [u8]> {
    APP_NAMES.iter().position(|app| *app == name).map(get_app_data)
}

pub fn list_apps() {
    println!("/**** APPS ****");
    for app in APP_NAMES.iter() {
        println!("{}", app);
    }
    println!("**************/");
}
