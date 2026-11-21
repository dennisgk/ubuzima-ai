# Local exception boundary patch

Upstream: utilityai/llama-cpp-rs, llama-cpp-2 0.1.161 (MIT OR Apache-2.0).
The upstream Rust source is preserved except for the mtmd evaluation call and error variant.
`mtmd-guard.cpp` catches C++ exceptions before they cross Rust's C ABI and abort the process.
Its declarations match the locked sys crate's mtmd-helper.h; update together with that dependency.
The test throws a real C++ exception through this boundary. The sys crate/CUDA implementation is unchanged.
