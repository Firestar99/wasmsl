#![no_std]

#[panic_handler]
#[cfg(target_arch = "wasm32")]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn bla(a: i32) -> i32 {
    let bla = array_bla(a);
    bla.iter()
        .copied()
        .filter(|&i| i > 5)
        .flat_map(|i| [0, 1, 2].map(|j| i + j))
        // .filter(|&i| i > 5)
        .sum()
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn compute(i: i32) -> i32 {
    (i - 2) * 5 + 2
}

fn array_bla(a: i32) -> [i32; 4] {
    let bla = [1, 2, 3, 4];
    bla.map(|i| i + a)
}
