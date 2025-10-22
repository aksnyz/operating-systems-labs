#![no_std]
#![no_main]

use core::panic::PanicInfo;
#[unsafe (no_mangle)]
pub extern "C" fn _start() -> ! {
    // This function is called on boot. For now we just loop.
    loop {}
}
// Our own panic handler prints a message or halts execution.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

