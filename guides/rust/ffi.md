# Native and foreign-language boundaries

## Default and exceptions

Prefer an existing maintained binding or a process boundary when it meets the
contract. Write unsafe glue only for a concrete ABI/native need, not to make a
borrow error disappear. Keep unsafe code in a small module with a safe API whose
implementation establishes every precondition before calling it.

For a Python/Node library, decide whether the Rust code replaces the whole
package or only its core. Preserve import names, argument handling, exception
mapping and distribution where required. An FFI binding that works on one
machine is not a replacement for the package's supported platform matrix.

## Example: a borrowing C-string boundary

```rust
use std::ffi::{CStr, CString, c_char};

// Rust model of a synchronous foreign reader, not a real native integration.
unsafe fn reader_length(ptr: *const c_char) -> usize {
    // SAFETY: caller promises a live NUL-terminated allocation for this call.
    unsafe { CStr::from_ptr(ptr) }.to_bytes().len()
}
fn checked_length(bytes: &[u8]) -> Result<usize, std::ffi::NulError> {
    let value = CString::new(bytes)?;
    // SAFETY: value owns a NUL-terminated allocation and outlives this call;
    // the reader does not retain the pointer or mutate the allocation.
    Ok(unsafe { reader_length(value.as_ptr()) })
}
assert_eq!(checked_length(b"abc").unwrap(), 3);
assert_eq!(checked_length(b"").unwrap(), 0);
assert!(checked_length(b"a\0b").is_err());
```

This verifies the Rust-side lifetime and interior-NUL policy. It does not test
any real C implementation. If native code retains the pointer, this wrapper is
wrong: use an owning handle with explicit release/registration lifetime instead.
Never return the pointer obtained from a temporary `CString`.

## Boundary checklist driven by the actual header

- Match calling convention, integer widths, layout and alignment. Use `repr(C)`
  for compatible C data layouts; Rust `String`/`Vec` are not C ABI containers.
- Define pointer nullability, buffer lengths and whether a length includes a
  terminator. Rust references have stricter validity and aliasing requirements
  than arbitrary pointers; validate what can be checked before constructing one.
- Pair allocations with the allocating library's release function. Implement
  `Drop` only when the wrapper truly owns the resource, and do not double-free
  a borrowed handle. Account for error paths and partial initialization.
- Track callback registration, teardown, reentrancy and calling threads. Do not
  add unsafe `Send`/`Sync` implementations just to satisfy an executor.
- Keep panics and foreign exceptions inside their agreed ABI boundaries. An
  abort-on-panic profile is not a substitute for a documented failure policy;
  `catch_unwind` does not catch all foreign failures or aborting panics.
- Check every unsafe block against documented preconditions. A comment saying
  “safe because FFI” is not an argument.

## Tests and limits

Exercise zero-length input, invalid status returns, teardown and ownership
transfer. Use Miri for supported Rust unsafe paths and native tooling for real
integrations; neither replaces review of the ABI. Run integration tests with
the actual library version, linkage and supported targets before claiming parity.

Sources: [Rustonomicon FFI](https://doc.rust-lang.org/nomicon/ffi.html),
[CString](https://doc.rust-lang.org/std/ffi/struct.CString.html).
