# WASM Shading Language

WasmSL compiles Rust (future: C, C++, zig) via WebAssembly (Wasm) to Vulkan SPIR-V shaders, allowing you to write your shaders in a normal programming language of your choice.

I've been maintaining [Rust-GPU](https://github.com/Rust-GPU/rust-gpu) for 2.5 years, and there's certain architectural decisions that makes maintenance difficult and are a blocker for supporting many of Rust's features. WasmSL is a prototype to experiment with alternative compilation paths to compile Rust to shaders, that is designed from the ground up to fix many of the fundamental flaws that rust-gpu has. If it proves fruitful, it *may* replace rust-gpu in the future, but for now I'll keep maintaining rust-gpu.

## What works today

```rust
// limit: integer math only
let bla = [1, 2, 3, 4];

// limit: a few manually implemented intrinsics to read from or write to a single buffer at set = 0, binding = 0
// declaring other buffers or images is not yet possible
let a = unsafe { spv_read(0) };

// improvement: `.map()` on an array would fail on rust-gpu
let bla = bla.map(|i| i + a);

// improvement: Iterator traits work as long as LLVM doesn't generate any loops
let out = bla
    .iter()
    .copied()
    .filter(|&i| i > 5)
    .flat_map(|i| [0, 1, 2].map(|j| i as u64 + j))
    .sum::<u64>();

// improvement: transmuting bytes works, future bytemuck support is possible!
let foo_array = unsafe { core::mem::transmute::<_, [u32; 2]>(out) };

// limit: loops work only if LLVM unrolls them, for which a constant iteration count is required
for i in 0..foo_array.len() {
    unsafe {
        spv_write(1 + i as u32, foo_array[i]);
    }
}
```

Taken from [this example shader](examples/basic-compute/shader/src/lib.rs), compiled by running [this executable](examples/basic-compute/src/main.rs).

## Current Limitations
Limitations that the current implementation has and my roughly ordered todo list on what to improve next.

* no control flow, no `if`, `while` or `for`
  * llvm may unroll loops
  * llvm may optimize small `if`s to selects, which do work
* barely supports any SPIR-V intrinsics
  * current prototype is limited to loading and storing u32s in a storage buffer at set 0, binding 0
  * proper support should allow anyone to write inline SPIR-V assembly by "calling" an external function
  * need to build a SPIR-V assembler first, preferably in [rspirv2](https://github.com/Rust-GPU/rspirv2)
* wasm memory reads & writes are unsupported
  * llvm creates a "virtual" stack in wasm memory to pass large values between functions
  * emulating wasm memory correctly is infeasible, as it would require 1MiB of memory per thread
  * see [Simulating Memory](#simulating-memory) below
* tangled instructions / reconvergance
  * While wasm has structured control flow, unlike in SPIR-V, it has no semantic meaning. Compilers like rustc / clang / llvm have no reason to preserve the exact control flow of the source code, as required by SPIR-V. Thus, the structured control flow of wasm has no value to us.
  * Similar to rust-gpu, we can use a relooper with a minimal loops strategy and support tangled instructions on a best effort basis.





## How it works

The detailed compilation pipeline looks like this:
1. Rust / C is compiled to wasm using the standard tooling of their ecosystem.
2. WasmSL is invoked on the produced wasm binary.
3. Using the [waffle](https://github.com/bytecodealliance/waffle) library, the wasm is converted into an SSA-style IR.
4. 

First, Rust or any other language of your choice is compiled to web assembly (wasm) using the standard tooling of their ecosystem. Then WasmSL transpiles from wasm into a Vulkan SPIR-V shader, which you can use directly in your Vulkan App, or transpile further to wgsl for WebGPU, hlsl for DirectX, or msl for Metal.



// Todo: Move?
However, we can only transpile a limited subset of wasm, with limitations similar to that of normal shading languages or embedded device. You won't have access to a memory allocator, and the input language of your choice must support not being able to allocate memory.

There are 3 kinds of wasm instructions:
* **Compute: Trivial**. Your +-\*/ in both integer and float, comparisons and bit manipulations are mostly the same across every platform. **Trivial**, though some ops require extra care.
* **Memory Access: Difficult**. Read and write bytes at arbitrary locations in the linear memory (think `Vec<u8>`) wasm gives you. **Difficult**, as shaders don't have memory, only variablee / registers you can't index arbitrarily.
* **VM state manipulation: Impossible**. Manipulate the state of the wasm VM, such as allocating memory, growing it, creating function references, calling host functions and dynamic dispatch. **Impossible**, as shaders can't do any of that.


### Compared to Rust-GPU



### Simulating Memory
Limitations that are fundamental to the current architecture and can't be easily fixed without a fundamental rearchitecture. 

Most of these issues arrise from the simplicity of wasm, making it difficult to map to shader architectures, which it was never intended for.

* wasm doesn't have any provenance, meaning we can't reason with oob memory accesses being UB. You can barely reason about memory access to all, as the intention is for a wasm runtime to just allocate sufficient memory and execute the memory access.
* As discussed previously, 1MiB of memory per thread is too much for a GPU, we need to be selective on which memory regions we do map to registers, a so called mem2reg pass. This means we can't accurately simulate wasm.
  * you could put the wasm memory into a buffer, but that would require collaboration with your engine, and would be significantly slower as memory access is expensive

TODO: maybe replace with a section on memory emulation?