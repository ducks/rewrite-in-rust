# Ownership, lifetimes and domain types

## Default and exceptions

Borrow data for a local read (`&str`, `&[T]`), use `&mut T` for exclusive mutation,
and take owned values when the callee retains or transfers them. Return a
borrowed view only when its lifetime naturally follows an input or `self`.
Return owned results when callers need independence from the original buffer.
Start with `String` and `Vec<T>` for stored data; introduce `Cow` only when both
borrowed and owned paths are useful enough to justify the extra API complexity.

A clone at a queue or cache boundary can be the clearest ownership decision.
Do not clone every value to silence errors, or spread lifetime parameters across
the entire model just to avoid a small allocation. Prefer IDs into an owning
store for graphs; use `Rc`/`Weak` for deliberately shared single-thread ownership
and `Arc` for shared cross-thread ownership. Neither makes mutation correct.

## Example: borrowing a view versus storing it

```rust
fn first_field(line: &str) -> &str {
    line.split(',').next().unwrap_or("")
}
#[derive(Default)]
struct Catalog { names: Vec<String> }
impl Catalog {
    fn remember(&mut self, name: &str) { self.names.push(name.to_owned()); }
    fn names(&self) -> &[String] { &self.names }
}
let mut catalog = Catalog::default();
{
    let line = String::from("artist,album");
    assert_eq!(first_field(&line), "artist");
    catalog.remember(first_field(&line));
}
assert_eq!(catalog.names(), &["artist"]); // The input buffer is gone.
```

The borrowed helper allocates nothing; the store deliberately owns a copy.
Do not invent a `'static` lifetime to retain a reference into a temporary:

```compile_fail
fn broken_name() -> &'static str {
    let name = String::from("artist");
    &name
}
```

## Model alternatives, units and absence explicitly

Use enums for mutually exclusive states; avoid independent flags that permit
impossible combinations. Use newtypes to distinguish IDs or units with the same
representation. `Option<T>` expresses absence, `Result<T, E>` expresses failure;
`Result<Option<T>, E>` is appropriate when lookup can both miss and fail.

```rust
#[derive(Debug, PartialEq)]
enum Lookup<T> { Found(T), Missing }
#[derive(Debug, PartialEq)]
struct TrackId(u64);
fn lookup(id: TrackId) -> Lookup<&'static str> {
    match id.0 { 1 => Lookup::Found("intro"), _ => Lookup::Missing }
}
assert_eq!(lookup(TrackId(1)), Lookup::Found("intro"));
assert_eq!(lookup(TrackId(2)), Lookup::Missing);
```

Use `Option` instead of a custom two-variant enum when the domain adds no meaning;
the example illustrates representation, not a reason to wrap every lookup.

## Translation mistakes and checks

Rust strings are UTF-8; byte offsets are not character indices. Use `Path`/`OsStr`
for OS paths and arguments instead of forcing valid Unicode. Check whether source
integers were arbitrary precision, and specify overflow behavior. A `HashMap`
does not preserve insertion order; a sorted map changes insertion-order behavior
too. Test duplicate keys, empty values, Unicode, numeric boundaries, mutation
and whether results remain valid after input buffers are released.

Sources: [borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html),
[collections](https://doc.rust-lang.org/std/collections/).
