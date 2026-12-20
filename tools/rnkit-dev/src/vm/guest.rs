use rust_native::{
    __private::vm_app::{self as guest, Node},
    View,
};

fn root() -> Node {
    app::app().into_node()
}

#[unsafe(no_mangle)]
pub extern "C" fn run_event(id: u64) -> u64 {
    guest::project(include_str!("project.txt"));
    guest::run_event(id, root, capture)
}
#[unsafe(no_mangle)]
pub extern "C" fn prepare_input(len: u32) -> u32 {
    guest::prepare_input(len)
}
#[unsafe(no_mangle)]
pub extern "C" fn input() -> u64 {
    guest::input()
}
#[unsafe(no_mangle)]
pub extern "C" fn prepare_state(len: u32) -> u32 {
    guest::prepare_state(len)
}
#[unsafe(no_mangle)]
pub extern "C" fn save_state() -> u64 {
    guest::save_state()
}
#[unsafe(no_mangle)]
pub extern "C" fn take_output() -> u64 {
    guest::take_output()
}
#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_system_tabs() {
    rust_native::__private::enable_system_tabs();
}
#[unsafe(no_mangle)]
pub extern "C" fn __rnkit_browser_history() {
    rust_native::__private::enable_browser_history();
}
