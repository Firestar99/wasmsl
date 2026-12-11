mod to_array;
pub use to_array::*;

#[panic_handler]
#[cfg(target_arch = "wasm32")]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[link(wasm_import_module = "spirv")]
unsafe extern "C" {
    fn spv_read(offset: u32) -> u32;
    fn spv_write(offset: u32, value: u32);
}

pub trait Shader {
    const NAME: &str;
    type Arg: ToArgArray;
    type Ret: ToArgArray;
}
