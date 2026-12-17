# WASM Shading Language

WasmSL compiles Rust (future: C, C++, zig) via WebAssembly (Wasm) to Vulkan SPIR-V shaders, allowing you to write your shaders in a normal programming language of your choice.

Why Wasm? It serves as a decoupling layer between the programming language and WasmSL, which simplified maintenance significantly. [Rust-GPU](https://github.com/Rust-GPU/rust-gpu) is bound to a specific nightly version and needs constant updating to newer nightlies as the internal APIs change, whereas WasmSL is able to compile your Rust code on any toolchain, even stable. It also enables supporting other programming languages like C and zig, widening the userbase and the support this project may receive. 

Why develop this over continuing [Rust-GPU](https://github.com/Rust-GPU/rust-gpu)? I've been maintaining it for 2.5 years, and there's certain architectural decisions that makes maintenance difficult and are a blocker for supporting many of Rust's features. WasmSL is a prototype to experiment with alternative compilation paths to compile Rust to SPIR-V, that is designed from the ground up to fix many of the fundamental flaws that rust-gpu has. If it proves fruitful, it *may* replace rust-gpu in the future, but for now I'll keep maintaining rust-gpu.





## What works today

```rust
// limit: integer math only
let bla = [1, 2, 3, 4];

// limit: a few manually implemented intrinsics to read from or write to a single buffer at set = 0, binding = 0
// declaring other buffers or images is not yet possible
let a = unsafe { spv_read(0) };

// improvement: `.map()` on an array would fail on rust-gpu
let bla = bla.map(|i| i + a);

// improvement: Iterator traits fail on rust-gpu, work in WasmSL as long as LLVM doesn't generate any loops
let out = bla
    .iter()
    .copied()
    .filter(|&i| i > 5)
    .flat_map(|i| [0, 1, 2].map(|j| i as u64 + j))
    .sum::<u64>();

// improvement: transmuting bytes works, using bytemuck / zerocopy would be possible!
let foo_array = unsafe { core::mem::transmute::<_, [u32; 2]>(out) };

// limit: loops work only if LLVM unrolls them, for which a constant iteration count is required
for i in 0..foo_array.len() {
    unsafe {
        spv_write(1 + i as u32, foo_array[i]);
    }
}
```

Taken from [this example shader](examples/basic-compute/shader/src/lib.rs), compiled by running [this executable](examples/basic-compute/src/main.rs).





## How to use

> [!WARNING]
> API subject to change

Add the crate `wasmsl` as a git dependency:
```toml
wasmsl = { git = "https://github.com/Firestar99/wasmsl.git", branch = "vertical_slice" }
```

Then copy the following snippet into your build script or executable ([taken from this example](examples/basic-compute/src/lib.rs)):
```rust
let shader_crate = "basic-compute-shader";
let mut compiler = wasmsl::Compiler::new(wasmsl::CargoSource::new(shader_crate));
compiler.add_entry_point("bla");
let entry_points: Vec<wasmsl::SpirvModule> = compiler.compile()?;
```

And do whatever you want with the modules, like writing them to a file:
```rust
let module = ...;
let mut bytes = Vec::new();
module.module.write_bytes(&mut bytes)?;
std::fs::write(format!("./{}.spv", module.name), bytes)?;
```



## Current Limitations
Limitations that the current implementation has and my roughly ordered todo list on what to improve next.

* no control flow, no `if`, `while` or `for`
  * llvm may unroll loops and your code works
  * llvm may optimize small `if`s to selects and your code works
* barely supports any SPIR-V intrinsics
  * current prototype is limited to loading and storing u32s in a storage buffer at set 0, binding 0
  * proper support should allow anyone to write inline SPIR-V assembly by "calling" an external function
  * need to build a SPIR-V assembler first, preferably in [rspirv2](https://github.com/Rust-GPU/rspirv2)
* wasm memory reads & writes are unsupported
  * llvm may create a "virtual stack" in wasm memory to pass large values between functions
* reconvergence & tangled instructions
  * While wasm has structured control flow, unlike in SPIR-V, it has no semantic meaning. Compilers like rustc / clang / llvm have no reason to preserve the exact control flow of the source code, as required by SPIR-V. Thus, the structured control flow of wasm has no value to us.
  * Similar to rust-gpu, we can use a relooper with a minimal loops strategy and support tangled instructions on a best effort basis.





## How it works

The compilation pipeline looks like this:
1. You compile Rust / C to wasm using the standard tooling of their ecosystem, e.g. `cargo build --target wasm32-unknown-unknown` for Rust.
2. You invoke WasmSL on the produced wasm binary.
3. The wasm stack-based IR is converted into an SSA-style IR using the [`waffle`](https://crates.io/crates/waffle) external library, vendored in [./waffle](./waffle).
4. The newly developed [`waffle2clif`](./waffle2clif) crate semantically translates from waffle IR to [cranelift IR](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift). ([wasmtime](https://github.com/bytecodealliance/wasmtime/) also has their own wasm to cranelift translator in the internal [wasmtime-cranelift](https://github.com/bytecodealliance/wasmtime/blob/main/crates/cranelift/src/translate/code_translator.rs) crate, but it's very wasmtime specific, making it difficult to reuse.)
5. You select the entry point functions to compile to shaders.
6. The entry point functions are exhaustively inlined and optimized by the cranelift compiler. (Exhaustive inlining is required to work around SPIR-V limitations on function arguments, and graphics drivers do it anyway. Function calls to intrinsics are kept around, to be rewritten during lowering.)
7. The entry point functions are lowered to SPIR-V with a custom SPIR-V cranelift backend, modded directly into the [`codegen-cranelift`](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift/codegen/) crate vendored at [./wasmtime/cranelift/codegen](./wasmtime/cranelift/codegen/src/isa/spirv). Unfortunately, cranelift isn't really build for out-of-tree codegen backends, so we need to vendor the entire wasmtime repository, which contains the cranelift compiler.
8. A SPIR-V Module with all required declarations is wrapped around the SPIR-V we just emitted, following the required [logical layout](https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html#LogicalLayout) to create a valid SPIR-V Module. While most of the emitted code stays within the function, constants (Future: Capabilities and Buffer declarations) must be extracted, deduplicated and put elsewhere in the Module.



While it is possible to write an accurate wasm runtime that runs on the GPU, it is highly impractical. To accurately run a wasm virtual machine, one wouldn't just need a compiler, but it would also require an entire runtime around it, only to run your wasm significantly slower than your CPU could. Instead, WasmSL chooses to be much closer to an actual shader language, in that it takes in wasm and outputs a normal SPIR-V module that can be used anywhere, no special runtime needed. This however means that we can only support a subset of all possible wasm operations, which you can roughly group in 3 different categories:
* **Compute: Trivial**. Your +-\*/ in both integer and float, comparisons and bit manipulations. They're all mostly the same across every platform, though some ops require extra care (like what's `1u32 << 33`? Wasm defines it as `1 << (33 mod 32)`, but in SPIR-V that shift would be UB and require explicit masking of the shift amount).
* **Memory Access: Hard**. Wasm allows you to read and write bytes at arbitrary unaligned locations in the "wasm linear memory", which works like a `Vec<u8>`. We can emulate some of it correctly, see the next section on [What even is Memory?](#what-even-is-memory)
* **VM state manipulation: Impossible**. Manipulate the state of the wasm VM, such as allocating memory, growing it, creating function references, calling host functions and dynamic dispatch.

In practise this means WasmSL's limitations are pretty similar to the limitations of your usual shader language: no memory allocation, no dynamic dispatch, no recursion.



### What even is Memory?

> [!IMPORTANT]
> Memory is not yet implemented, but I still want to provide a rough outline of my thoughts.

Wasm views memory as "linear memory", which you can think of as a `Vec<u8>` you can read and write at arbitrary locations. As already established, we don't support growing memory as that would require a runtime to run our shaders, so we only have to worry about it's initial size and contents. 

If you investigate a wasm blob generated by Rust via LLVM that actually uses memory (having an `assert!` does it), you'll notice that it's initial size is 1MiB. So running 1024 threads would require 1GiB of memory, and to fill a GPU we want to run a couple of thousands of threads, making any attempt at accurately simulating wasm infeasible. Not to mention that 1MiB doesn't even fit in most GPU's registers, meaning it would have to go into main memory with huge access latencies. 

And most of that megabyte would just go unused. If we look into wasm blobs generated by LLVM, we'll notice that it's using memory in two ways: 
* **Constants**: While most constants use the wasm constant instructions to create them on the fly, strings and other slices are placed in the wasm memory as initial contents of the memory. If you have an assert in Rust, you'll find that it's message and backtrace is contained within those initial memory constants as constant strings.
* **virtual Stack**: This is not like the stack the wasm operations use to express what to compute, the virtual stack is more like the conventional stack you see in compiled languages. Wasm doesn't have any special operations to manage the stack, instead LLVM and others can make their own "virtual" stack within wasm memory. You'll usually see an accompanying global "stack pointer" starting off at 1MiB that functions using the stack decrement right after entering the function to allocate stack space. And then do memory operations relative to the stack pointer. 

So while we cannot emulate the entirety of wasm memory, we could emulate only sections of it that we deem relevant. That requires WasmSL to specialize for what LLVM or other wasm codegens emit, and comes at the expense that missing a relevant section would lead to an undetectable miscompilation and potential UB.

Constants are easy to figure out the relevant sections, since the wasm blob provides us with their initial data that must have a set size. For the virtual stack we really only need to figure out it's maximum size. Since we already exhaustively inline all functions, we really just need to figure out the lowest value (since the stack grows downwards) that our stack pointer global can reach within our program. This hinges on there being no dynamic stack allocations like C's `alloca` (and no recursions), making all stack pointer decrements constants we can accumulate.

To emulate these two memory regions, we can use integer arrays in SPIR-V that are sufficiently sized. Every memory access would have to go through a series of branches that determines in which memory region the offset falls, to then access those arrays. If we want to report accidentally missing a memory region, we'd need to insert even more branches to check for that.

All this sure does sound expensive, but it's probably less expensive than you think. We know the initial value for the stack pointer global, we know all the increments and decrements of the stack pointer are by some constant, and we know that most memory accesses are a constant offset from the stack pointer. Meaning that most memory access offsets are actually constants, and all the branches we just made can be const-evaluated away. But there are cases where the offset into memory is not constant, like when you index an array in C with an index that's not a constant and does not come from an unrolled loop. Now we know that the array must be contiguous in memory, so it must be contained within a single memory region, and we should be able to remove the branches there as well. However, that requires range analysis of values, something cranelift is unfortunately lacking in. We can still hope for the compiler in the graphics driver to optimize this, as most of them are based on LLVM or similarly capable. 

TODO: How to handle misaligned memory access?
