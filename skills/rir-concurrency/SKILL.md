---
name: rir-concurrency
description: "Choose and verify synchronous, threaded or async execution for a Rust port, including cancellation, backpressure and shutdown."
---

# Concurrency and async

Read [the decision guide and tested examples](../../guides/rust/concurrency.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Read only when the source has concurrency or the target workload requires it.
Input: scheduling, ordering and resource constraints. Output: a concurrency
model plus tests for lifecycle and overload behavior.

Distinguish I/O waiting from CPU parallelism. Start with synchronous code when
it fits. Tokio is an I/O runtime, not a universal replacement for loops or CPU
parallel iterators; Rayon or scoped threads may fit compute work better.
Thread/task counts, queue capacity and downstream connections need bounds.

A Rust future is polled to make progress; creating one does not execute the
operation like every source language's async expression. Dropping a future can
cancel local waiting without undoing remote effects. Identify cancellation-safe
operations, persistence boundaries and ownership of in-flight work.

Avoid holding a synchronous lock across `.await`. Choose message passing when
one owner can serialize state transitions. Async locks still require reasoning
about contention, ordering and deadlocks. Detached tasks need an explicit owner,
error path and shutdown policy; compile-time Send/Sync bounds do not establish
business-level race freedom.

Test bounded overload, closed channels, partial responses, task failure,
cancellation during writes and shutdown with in-flight requests. Use controlled
clocks/signals where possible; sleep-based assertions can be flaky. Match the
original's externally promised ordering rather than its accidental schedule.

Use [Tokio's workload guidance](https://tokio.rs/tokio/tutorial) and
[shutdown guide](https://tokio.rs/tokio/topics/shutdown) for runtime-specific
choices. Shutdown needs a trigger, notification and completion tracking; record
which work is drained, cancelled or recoverable on restart.
