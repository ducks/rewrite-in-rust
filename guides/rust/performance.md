# Performance with a behavior contract

## Default and exceptions

Choose a simple data structure and correct algorithm first. Profile the actual
workload before adding shared caches, unsafe code, custom allocators or elaborate
borrowing. Prefer eliminating unnecessary work over changing syntax. An iterator
chain is not automatically faster than a loop, and a clone is not automatically
a problem. Account for public API ergonomics when optimizing ownership.

Measure comparable release configurations, input distributions and external
service conditions. Library measurements need representative callers; a tight
microbenchmark can hide allocations, contention and integration overhead.

## Example: avoid an intermediate collection without changing selection

```rust
fn count_nonempty(lines: &[String]) -> usize {
    lines.iter().filter(|line| !line.is_empty()).count()
}
fn reference_count(lines: &[String]) -> usize {
    let selected: Vec<&String> = lines.iter()
        .filter(|line| !line.is_empty()).collect();
    selected.len()
}
for input in [vec![], vec![""], vec!["a", "", " ", "é"]] {
    let owned: Vec<String> = input.into_iter().map(str::to_owned).collect();
    assert_eq!(count_nonempty(&owned), reference_count(&owned));
}
```

The two paths use the same predicate; whitespace-only strings remain nonempty.
The direct count avoids the temporary vector. This example checks behavior,
not speed; do not report a performance win without measuring the real workload.

## Decision triggers

- Borrow returned views when callers already retain the source; use owned output
  when a view would keep a huge backing buffer alive unnecessarily.
- Reserve capacity from a trustworthy bound when profiling shows allocation
  churn. Do not reserve unbounded attacker-controlled lengths before validation.
- Stream large data when the contract permits it. Streaming changes when errors
  surface and whether earlier output can already have escaped.
- Cache only with an invalidation policy, bounded memory and consistency model.
  A fast stale answer may violate the source contract.
- Parallelize sufficiently coarse independent work, preserving ordering where
  required. Bound threads and coordinate with the caller's own concurrency.
- Apply LTO, codegen or allocator changes after measuring deployment constraints;
  they trade build time, size and runtime behavior in workload-dependent ways.

## A benchmark record worth trusting

Record source and Rust revisions, compiler/profile, hardware, dataset/seed,
input size, concurrency, repetitions and raw results. Separate cold startup
from warm operation. Choose the relevant metric: throughput, latency
percentiles, memory, allocation count or artifact size. Report variability and
failure rates; do not compare only the best samples.

Retain parity tests while optimizing. Investigate overflow, changed sorting,
dropped errors and skipped validation before celebrating a faster result.
For arbitrary-size source integers, checked fixed-width arithmetic may reject
inputs previously accepted; select a numeric representation from the contract.

Sources: [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html),
[std iterators](https://doc.rust-lang.org/std/iter/trait.Iterator.html).
