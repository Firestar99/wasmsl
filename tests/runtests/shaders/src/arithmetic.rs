// #[unsafe(no_mangle)]
// pub extern "C" fn i64_add(a: i64, b: i64) -> i64 {
//     a + b
// }

use runtests_macros::shader;

#[shader]
pub fn i32_add(a: i32, b: i32) -> i32 {
    a + b
}

// pub fn test_bla(a: i32, b: i32) -> i32 {
//     a + b
// }

// pub struct test_bla();
//
// impl Fn() for test_bla {
//     extern "rust-call" fn call(&self, args: Args) -> Self::Output {
//         todo!()
//     }
// }
//
// pub fn test_bla_fn(a: i32, b: i32) -> i32 {
//     a + b
// }
//
// pub trait Bla {
//     fn bla();
// }
//
// impl Bla for test_bla {
//     fn bla() {
//         todo!()
//     }
// }
