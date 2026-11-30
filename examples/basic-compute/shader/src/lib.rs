#![no_std]

#[panic_handler]
#[cfg(target_arch = "wasm32")]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn bla() {
    let a = unsafe { spv_read(0) };
    let bla = array_bla(a);
    let out = bla
        .iter()
        .copied()
        .filter(|&i| i > 5)
        .flat_map(|i| [0, 1, 2].map(|j| i as u64 + j))
        // .filter(|&i| i > 5)
        .sum::<u64>();
    let foo_array = unsafe { core::mem::transmute::<_, [u32; 2]>(out) };
    for i in 0..foo_array.len() {
        unsafe {
            spv_write(1 + i as u32, foo_array[i]);
        }
    }
}

#[inline(never)]
#[unsafe(no_mangle)]
pub extern "C" fn compute(i: u32) -> u32 {
    (i - 2) * 5 + 2
}

#[link(wasm_import_module = "spirv")]
unsafe extern "C" {
    fn spv_read(offset: u32) -> u32;
    fn spv_write(offset: u32, value: u32);
}

fn array_bla(a: u32) -> [u32; 4] {
    let bla = [1, 2, 3, 4];
    bla.map(|i| i + a)
}
