---
name: rir-performance
description: "Measure whether a Rust rewrite meets its stated performance and resource goals using comparable workloads rather than language assumptions."
---

# Performance evidence

Read [the decision guide and tested examples](../../guides/rust/performance.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Use when speed, latency, memory, startup or deployment size is a migration goal.
Input: source baseline, workload and acceptance thresholds.
Output: reproducible measurements in `artifacts/verification.md`.

Compare semantically equivalent behavior with the same data, concurrency,
resource limits and external service conditions. Use production-relevant build
settings for both implementations. Separate cold start, warm steady state,
cache hits/misses and error paths. Record hardware, toolchain, revision, input
size, repetitions and measurement method.

Choose a metric that answers the motivation: p95/p99 latency and throughput
under load, resident memory at representative scale, CPU, startup time or
artifact size. Report variability and failure rates, not just the best run.
A benchmark that silently drops work is not a speedup.

Profile before optimizing. Look for allocations, copies, contention, syscalls,
serialization and algorithmic differences. Prefer an obvious algorithm/data
structure fix before unsafe or elaborate lifetime engineering. Track whether
behavior changed along with the optimization.

Microbenchmarks help isolate a hot path, but whole-system claims require
whole-system measurements. Release profiles, LTO and allocator choices should
be justified and documented, not applied as a universal cargo-cult checklist.
Performance regression is actionable evidence; do not hide it because the
rewrite is otherwise idiomatic Rust.

A passing timing threshold on one machine is not proof for every supported
target. Record what remains unmeasured and preserve the measurement recipe.
