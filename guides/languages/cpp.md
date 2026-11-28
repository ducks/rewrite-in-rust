# Coming from C and C++

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| Raw pointer ownership | Owned values and narrow unsafe interfaces | Lifetimes and double frees |
| RAII/destructors | Drop with explicit fallible cleanup methods | Destruction order and errors |
| Templates/virtual dispatch | Generics, traits or finite enums | ABI and extension points |
| Struct layout/packed data | Explicit wire parsing or justified repr | Padding, alignment, endianness |
| errno/status/exception | Typed error mapping | Failure category and cleanup |
| Shared mutable memory | Ownership and synchronization model | Races and callback reentrancy |

Do not preserve undefined behavior as a compatibility target. Identify the
intended contract and characterize deterministic outcomes that callers rely on.
Integer promotions, signed overflow, pointer arithmetic and unchecked buffer
lengths need an explicit policy, not a mechanical cast.

Keep existing native libraries behind small wrappers when replacing them would
expand scope. A C ABI can be a migration seam; C++ layouts and exceptions require
more careful bindings. Avoid placing Rust String, Vec or references directly
into an externally consumed C ABI. Preserve allocation/free ownership across
both sides.

Consult [unsafe/FFI](../../skills/rir-ffi/SKILL.md) and the
[Rust reference](https://doc.rust-lang.org/reference/). Validate the actual
compiler, headers, architecture and calling convention used in deployment.
