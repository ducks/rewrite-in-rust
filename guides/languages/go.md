# Coming from Go

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| Goroutines | Scoped threads or owned runtime tasks | Shutdown and leaked workers |
| Channels/select | Bounded channels and cancellation policy | Closed channel, backpressure |
| Interfaces and nil | Trait/enum/Option distinctions | Typed nil vs absent value |
| Slices sharing backing arrays | Borrowed slices or deliberate ownership | Mutating aliased subslices |
| error returns and defer | Result and drop guards | Cleanup order and context |
| map iteration | Explicit order where externally promised | Stable output requirements |

Go context cancellation must become an explicit Rust task/request lifecycle;
dropping a future does not undo a server mutation. GC removal changes resource
lifetimes and can expose cycles or long-lived buffers that the original hid.
Do not recreate goroutine-per-operation with unbounded Rust task spawning.

Go zero values and JSON omitempty tags can be part of a wire contract. Preserve
empty vs absent values with explicit serde settings and fixtures. A Go interface
set often maps well to traits, but domain alternatives may be clearer as enums.

Reference: [Go specification](https://go.dev/ref/spec),
[Tokio tutorial](https://tokio.rs/tokio/tutorial). Measure latency and memory
under the original workload; avoid claiming that changing GC models alone
establishes a performance win.
