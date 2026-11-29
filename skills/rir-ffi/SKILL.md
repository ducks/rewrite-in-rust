---
name: rir-ffi
description: "Design and review native-library and unsafe boundaries needed during a Rust migration, with explicit ownership and ABI contracts."
---

# Unsafe and FFI boundaries

Read [the decision guide and tested examples](../../guides/rust/ffi.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Read only when retaining native code, an ABI, hardware access or a demonstrated
unsafe requirement. Input: foreign signatures and allocation/lifetime rules.
Output: minimal binding boundary, safety argument and boundary tests.

Consider a process boundary or an established binding before hand-writing an
ABI. Preserve the actual calling convention, integer width, layout, alignment,
nullability, ownership and error protocol. `repr(C)` is relevant to C layouts;
it does not make arbitrary Rust types or C++ classes interchangeable.

Document the safety preconditions at each unsafe operation. Convert raw pointers
and status codes into a small safe Rust API that enforces those preconditions.
Track who allocates/frees buffers, how callbacks outlive registrations, whether
foreign calls can reenter, and which threads may call them. No reference may
outlive or alias incompatibly with the foreign storage it describes.

Do not allow a panic or foreign exception to cross a boundary unless the exact
ABI/runtime contract supports that behavior and it is intentionally tested.
Treat foreign writes, returned lengths, string terminators and callbacks as
separate validation points. Unsafe Rust is not an escape hatch for borrow-checker
friction in otherwise safe application code.

Exercise invalid status returns, zero-length data, allocation failure where
practical, callback teardown and ownership transfer. Miri can help with supported
Rust paths but does not execute arbitrary native integrations; test those with
appropriate native tools as well. Avoid claiming a tool proves an interface safe.

Reference: [Rustonomicon FFI](https://doc.rust-lang.org/nomicon/ffi.html).
Validate bindings against the actual header/library version and shipped target,
not only the platform on which the port was developed.
