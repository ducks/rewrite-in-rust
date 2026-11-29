# Design the library callers should use

## Default and exceptions

Start with one library crate and private modules organized by domain. Re-export
only the types callers need. Split workspace crates for actual consumers,
platform boundaries or dependency isolation, not for every source folder.
Keep configuration, terminal rendering, environment lookup and process exit out
of the core. Accept dependencies or explicit options at its boundary.

Keep fields private when construction must enforce an invariant. Use `TryFrom`
for fallible conversions and `From` only for infallible ones. Prefer named
constructors to positional boolean flags. Add a builder when optional settings
make construction genuinely hard to read; do not require one for two arguments.

Use a concrete type or enum for a closed set of choices. Introduce traits for
real caller extension or substitutable implementations. Choose generics for
static dispatch, `dyn Trait` for runtime heterogeneity. A trait on every struct
creates a maintenance burden without necessarily improving testing.

## Example: checked construction without exposing representation

```rust
mod library {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct BatchSize(u16);

    #[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
    #[error("batch size must be positive")]
    pub struct InvalidBatchSize;

    impl TryFrom<u16> for BatchSize {
        type Error = InvalidBatchSize;
        fn try_from(value: u16) -> Result<Self, Self::Error> {
            if value == 0 { Err(InvalidBatchSize) } else { Ok(Self(value)) }
        }
    }
    impl BatchSize {
        pub fn get(self) -> u16 { self.0 }
    }
}
use library::BatchSize;
assert!(BatchSize::try_from(0).is_err());
assert_eq!(BatchSize::try_from(16).unwrap().get(), 16);
```

A wrapper at the old API boundary may need to translate this error into the
source library's exception/status format. Internal invariants must not silently
narrow a previously accepted public range.

## Example: use an existing trait at a real I/O boundary

```rust
use std::io::{self, Write};
fn write_line<W: Write + ?Sized>(out: &mut W, line: &str) -> io::Result<()> {
    out.write_all(line.as_bytes())?;
    out.write_all(b"\n")
}
let mut output = Vec::new();
write_line(&mut output, "hello").unwrap();
assert_eq!(output, b"hello\n");

struct Closed;
impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
assert_eq!(write_line(&mut Closed, "hello").unwrap_err().kind(),
           io::ErrorKind::BrokenPipe);
let erased: &mut dyn Write = &mut output;
write_line(erased, "again").unwrap();
assert_eq!(output, b"hello\nagain\n");
```

The caller supplies storage; the library neither prints nor exits. The existing
`Write` trait supports a buffer, file, or test adapter without inventing another
abstraction. `?Sized` also permits a trait-object caller. A write failure may
leave partial output: this function does not promise atomicity or durability.
If those are required, design a transactional storage boundary and test it.

## Compatibility decisions to record

- Identify consumers: Rust callers, Python/Node bindings, a C ABI, or a process.
  A Rust-native signature does not preserve a foreign-language package API.
- Document mutation, ordering, allocation, fallibility and thread-safety promises.
  Deriving `Clone`, `Copy`, `Default` or `Debug` is an API decision; secrets may
  need a redacted `Debug`, and a valid default may not exist.
- Record edition and minimum supported Rust version (MSRV). Test the stated
  MSRV and supported targets; a successful build on your machine is insufficient.
- Keep optional integration dependencies behind deliberate features. Test default,
  minimal and supported combinations. Cargo features should add capabilities;
  avoid mutually exclusive modes that break when downstream users unify features.
- Treat public dependencies and trait bounds as compatibility commitments.
  `#[non_exhaustive]` can reserve future variants/fields but changes how callers
  construct and match the type; apply it intentionally, not to every type.
- Expose documented errors and runnable usage examples. Document panics if an
  operation can panic, and safety obligations for unsafe public functions.

## Translation mistakes

Do not turn every class into a trait, inherit via nested structs mechanically,
or put all former global state in an `Arc<Mutex<App>>`. Do not hide network I/O
inside a seemingly pure accessor. Do not use `pub` everywhere to make modules
compile; decide the supported public surface first.

## Checks and sources

Exercise the public API from integration tests, which act as external callers.
Build rustdoc and run doctests. Use [library testing](testing.md) for a caller
fixture and [crate decisions](dependencies.md) before expanding dependencies.
The [Rust API guidelines](https://rust-lang.github.io/api-guidelines/) provide
an API review checklist; apply it to the actual compatibility requirements.
