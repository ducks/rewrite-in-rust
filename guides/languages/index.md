# Coming from another language

Use the guide for each relevant source boundary, not just the repository's
primary language. Record behavior changes in the contract ledger.

- [Python](python.md): dynamic data, numeric range, generators and native packages.
- [JavaScript / TypeScript](javascript.md): missing values, numbers, promises,
  object ordering and runtime validation.
- [Go](go.md): goroutine lifecycles, interfaces, slices, errors and cancellation.
- [C / C++](cpp.md): ownership, ABI, RAII, layouts and undefined behavior.
- [Java / C#](managed.md): object models, reflection, exceptions and task models.
- [Shell / Nushell](shell.md): process contracts, quoting and structured pipelines.
- [Ruby](ruby.md): dynamic dispatch, framework behavior, strings and transactions.

These are migration checklists, not exhaustive language tutorials. Pin the
source runtime version. Language/library behavior can vary by version or mode;
resolve ambiguous semantics through source tests and authoritative documentation.
See [tool alternatives](../tool-alternatives.md) for capability mappings.

Use the [Rust decision playbook](../rust/index.md) alongside these language
guides. The language guide identifies semantic traps; the Rust guides explain
the target design choices and provide executable examples.
