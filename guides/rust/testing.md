# Test the library as a caller

## Default and exceptions

Put focused internal invariants in unit tests. Put compatibility and public API
behavior in `tests/` integration tests that import the library as an external
consumer. Put concise supported usage in rustdoc examples and run them. A test
that can only call private helpers may miss a broken public constructor.

Keep an independently recorded source oracle for migration parity. Test the old
and new APIs through thin adapters, comparing return values, errors, mutations,
ordering and resource lifecycle. Normalize only irrelevant representation
choices; do not sort results if order is part of the contract.

## Example: test a boundary and an invariant

```rust
#[derive(Debug, PartialEq)]
enum WindowError { ZeroSize }
fn windows(input: &[u8], size: usize) -> Result<Vec<&[u8]>, WindowError> {
    if size == 0 { return Err(WindowError::ZeroSize); }
    Ok(input.chunks(size).collect())
}
assert_eq!(windows(b"abcde", 2).unwrap(), vec![&b"ab"[..], &b"cd"[..], &b"e"[..]]);
assert_eq!(windows(b"abc", 0), Err(WindowError::ZeroSize));
assert!(windows(b"", 3).unwrap().is_empty());
for length in 0..32 {
    let input: Vec<u8> = (0..length).collect();
    for size in 1..10 {
        let parts = windows(&input, size).unwrap();
        assert!(parts.iter().all(|part| !part.is_empty() && part.len() <= size));
        assert_eq!(parts.concat(), input);
    }
}
```

This finite-domain check exercises an invariant beyond one fixture. It is not
proof for all inputs, nor a source parity test. Use a property-testing crate
when generators/shrinking add value, and retain regression cases for bugs found.
Do not generate expected output by calling the implementation under test.

## What to capture for a library rewrite

| Contract | Useful checks |
| --- | --- |
| Return data | Empty, singleton, duplicates, Unicode, numeric boundaries |
| Failure | Exact category, source exception mapping, partial state changes |
| Mutation | Aliases/caller views, order, transactional behavior on failure |
| Persistence | Old fixtures read correctly, version transitions, corrupt data |
| Resource lifetime | Drop, cancellation, callback unregister, close failures |
| Public API | Minimal consumer builds and documented examples |
| Features/platforms | Advertised feature combinations, MSRV and target matrix |

Introduce a fake at an actual I/O boundary, not a trait around every function.
Inject time/randomness when determinism matters. Test production adapters
separately against a controlled integration environment. Tests must not depend
on a user's credentials or make real purchases/messages.

## Verification commands and their meaning

Run `cargo test` (including doctests), `cargo fmt --check`, and applicable Clippy
checks. Build docs with warnings surfaced, then check supported features/targets.
Use `compile_fail` doctests for important invalid usages such as an escaping
borrow; keep them minimal so they fail for the intended reason. Inspect compiler
diagnostics when authoring them: any compilation failure can satisfy the test.

Fuzz parsers and unsafe inputs when the attack surface warrants it. Miri can
find classes of undefined behavior in supported executions; it cannot establish
whole-library correctness. Benchmarks answer performance questions, not parity.
Record commands, toolchain, cases, results and untested integrations in
`artifacts/verification.md`. Never label a stubbed integration “verified”.

Sources: [Rust testing](https://doc.rust-lang.org/book/ch11-03-test-organization.html),
[rustdoc tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html).
