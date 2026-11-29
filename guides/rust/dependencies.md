# Select crates by contract

## Default: use the smallest adequate boundary

Check `std` first for paths, collections, threads, processes and I/O. Use an
established crate when it provides a substantial capability; do not implement
crypto, TLS, a full parser or an async runtime to avoid one dependency. Equally,
a pure transformation library does not need a web framework or runtime.

The [tool alternatives map](../tool-alternatives.md) connects source ecosystems
to Rust candidates. These are choices to investigate, not an installation list:

| Need | Useful starting point | Decision that matters for a library |
| --- | --- | --- |
| Serialization | Serde plus the required format crate | Wire compatibility; optional integration versus public type dependency |
| Matchable library failures | Manual error enum or thiserror | Stable categories, causes and privacy; application context is separate |
| Error context in a binary | anyhow | Preserve typed boundaries before erasing categories at the application |
| HTTP client | Reqwest | Sync/async API, runtime, TLS roots/backend, proxies, redirect and retry policies |
| Async I/O coordination | Tokio when the integration needs it | Runtime requirements, features, cancellation and task ownership |
| Parallel CPU work | Scoped std threads or Rayon | Work granularity, ordering and caller thread-pool budget |
| SQLite | rusqlite | Connection ownership, transaction behavior and bundled/native build needs |
| Async SQL across databases | SQLx | Runtime/driver features, offline query metadata and schema management |
| Pattern matching | regex | Syntax, Unicode and capture behavior; no assumed backreference support |
| Python or Node interoperability | PyO3 or napi-rs | Existing package API, interpreter/Node ABI, wheels/native distribution |
| Property checks | proptest or deterministic domain enumeration | Domain-valid generators and failures that shrink to useful cases |

See the linked alternatives map for official upstream sources. Verify the exact
version's documentation during the migration; this table does not pin versions
or imply every feature is supported on every target.

## A dependency decision the agent should actually write

For each significant choice, record in `artifacts/design.md`:

1. Source capability and observable semantics needed by callers.
2. Candidate/version and required features; why `std` is insufficient if relevant.
3. Known gaps and the adapter/tests needed to bridge them.
4. MSRV, targets, license, native/toolchain needs and runtime requirements.
5. Whether its types leak through your public API and the resulting coupling.
6. Source URL/date and commands used to check the supported build combinations.

For example, a synchronous SQLite library need not gain an async runtime merely
because SQLx supports SQL. Compare its transaction and distribution constraints
with rusqlite and the source driver before selecting either. Conversely, wrapping
a blocking database call in an async function does not make the call nonblocking.

## Features and packaging

Enable only needed features, but do not blindly turn off defaults: inspect what
TLS, encoding or platform behavior disappears. Test configurations consumers
actually use, including `--no-default-features` when supported. `--all-features`
is not a substitute for checking the minimum advertised configuration.

The library crate should declare compatible version requirements and a real
MSRV. A repository lockfile makes its own builds reproducible; it does not force
downstream library users to resolve the same dependency versions. Test consumer
builds and avoid relying on incidental transitive dependencies.

Before claiming package readiness, use `cargo package --list` and an appropriate
local package build to detect omitted assets or local path dependencies. Inspect
build scripts, generated bindings and native library discovery. Do not publish
as a verification step.

## Anti-patterns

Do not choose a crate solely by familiar naming, popularity or a benchmark from
a different workload. Do not recreate the source ecosystem's entire framework
stack when callers need one function. Do not expose third-party concrete types
by accident, or duplicate a mature dependency with custom code whose behavior
you have not tested.

Sources: [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html),
[version resolution](https://doc.rust-lang.org/cargo/reference/resolver.html).
