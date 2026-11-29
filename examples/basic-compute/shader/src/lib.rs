#![no_std]

#[panic_handler]
#[cfg(target_arch = "wasm32")]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn bla(i: i32) -> i32 {
    let bla = (i - 2) * 5 + 2;
    bla
}
