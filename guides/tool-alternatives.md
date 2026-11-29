# Common tools and Rust alternatives

Reviewed 2026-11-28. These are capability candidates, not equivalent APIs or
blanket dependency recommendations. Verify current releases, licenses, supported
targets, MSRV, runtime requirements and necessary features when selecting one.
Do not add the entire table to Cargo.toml.

| Existing capability / examples | Rust starting points | What must be checked |
| --- | --- | --- |
| argparse, Click, Commander, Cobra | [Clap](https://github.com/clap-rs/clap) | Flags, defaults, help, exits and prompts |
| requests, HTTPX, fetch, axios | [Reqwest](https://github.com/seanmonstar/reqwest) | TLS backend, redirects, proxies, cookie/session behavior |
| Express, FastAPI, Gin routing | [Axum](https://github.com/tokio-rs/axum) | Middleware order, extraction/errors, streaming and shutdown |
| JSON/dataclass/object mapping | [Serde](https://serde.rs/) and format-specific crates | Missing/null, tags, numbers, field names and unknown fields |
| Application exception context | [anyhow](https://github.com/dtolnay/anyhow) | Useful diagnostics without leaking private payloads |
| Public/library error categories | [thiserror](https://github.com/dtolnay/thiserror) or manual error types | Stable categories callers can match |
| asyncio, Node I/O loop, service goroutines | [Tokio](https://tokio.rs/tokio/tutorial) when async is needed | Cancellation, task ownership, queue and connection bounds |
| Parallel CPU maps / worker pools | [Rayon](https://github.com/rayon-rs/rayon), scoped std threads | Ordering, work granularity and CPU oversubscription |
| SQL drivers/query helpers | [SQLx](https://github.com/transact-rs/sqlx) | Query checking setup, schema cache, transactions, async needs |
| Embedded SQLite access | [rusqlite](https://github.com/rusqlite/rusqlite) | Native/bundled SQLite, locking and transaction semantics |
| Regular expressions | [regex](https://github.com/rust-lang/regex) | Syntax differences; do not assume backreferences/lookaround |
| Hypothesis/QuickCheck-style invariants | [proptest](https://github.com/proptest-rs/proptest) | Generators must cover the real contract and minimize failures |
| Python extension/native core | [PyO3](https://github.com/PyO3/pyo3) | Python ABI, interpreter lifecycle and packaging |
| Node native extension | [napi-rs](https://github.com/napi-rs/napi-rs) | Node-API versions, async ownership and distribution |
| subprocess / child_process / os.exec | [std::process](https://doc.rust-lang.org/std/process/) | No implicit shell expansion; bounded output and process cleanup |
| Files, paths, locks and containers | [Rust std](https://doc.rust-lang.org/std/) first | Platform semantics, atomicity, permissions and iteration order |

## No automatic replacement

A framework-heavy ORM, browser UI, scientific stack, proprietary SDK or dynamic
plugin ecosystem may have no direct Rust equivalent for the features you use.
Record that gap. Options include retaining the existing boundary, wrapping a
native library, moving only a core module, or implementing a smaller explicitly
scoped feature set. A library with a similar name is not evidence of parity.

For each selected tool, write one decision row in the design artifact: required
capability, candidate/version, evidence URL/date, missing behavior, integration
cost and why it fits. Inspect generated/build-time code and runtime services as
part of the dependency decision. Performance and reliability claims need tests
against your workload rather than popularity or rewrite announcements.
