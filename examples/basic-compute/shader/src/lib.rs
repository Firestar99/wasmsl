#![no_std]

#[panic_handler]
#[cfg(target_arch = "wasm32")]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn bla(i: i32) -> i32 {
    let bla = compute(i);
    bla
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn compute(i: i32) -> i32 {
    (i - 2) * 5 + 2
}
