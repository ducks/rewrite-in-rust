---
name: rir-ownership
description: "Resolve ownership, lifetime and data-model decisions while translating another language into idiomatic Rust."
---

# Ownership and data models

Read [the decision guide and tested examples](../../guides/rust/ownership.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Input: source object/data graph and the Rust boundary being designed.
Output: ownership choices and tests of the affected invariants.

Identify who owns each allocation and how long borrowers need it. Prefer
owned values at persistence, queue and thread boundaries; borrow locally where
that communicates intent. Avoid leaking memory or inventing `'static` lifetimes
to satisfy a signature. `Arc` shares ownership, not mutable access or thread
safety of arbitrary contents. Clone deliberately at small, meaningful boundaries.

Use structs for records, enums for finite alternatives, and newtypes where
units/IDs can be mixed accidentally. Missing, null and error are separate
concepts; don't collapse them into a single default. Keep dynamic values at
truly dynamic boundaries, not throughout a domain with known shapes.

Translate relationships by identity when ownership graphs are cyclic: IDs and
an arena/store may be clearer than nested reference-counted pointers. Prefer
explicit state transitions over flag combinations that permit invalid states.
Traits describe useful behavior boundaries; generics, `dyn Trait`, or an enum
are choices with different extension/dispatch costs, not a hierarchy of virtue.

Changing collection type can change visible ordering and duplicate behavior.
`HashMap` does not promise insertion order; choose sorting, `BTreeMap`, or an
order-preserving representation only according to the contract. Use `Path` and
`OsStr` where filesystem/process input need not be UTF-8. Check numeric units,
ranges and overflow policy before picking fixed-width types.

Consult the [ownership chapter](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
and [API guidelines](https://rust-lang.github.io/api-guidelines/) when a design
question needs depth. Keep public interfaces narrow enough to change internal
representation without forcing downstream rewrites.
