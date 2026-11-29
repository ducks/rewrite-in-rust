# Small worked migration

The source CLI counts exact strings from one JSON array on stdin. It returns
sorted `[label, count]` pairs and a trailing newline. Invalid JSON, non-string
labels, invalid UTF-8 and lone-surrogate strings exit 2 with `invalid input` on
stderr and empty stdout. Strings are not trimmed or case-folded.

Contract comparison parses JSON because whitespace and escape spelling are
not part of this example's API. Array ordering, values, stderr, exit status and
newline termination are part of it. The Rust implementation uses a BTreeMap;
a HashMap without a sorting step would fail the ordering contract. Python's
unbounded counts vs u64 are bounded by the input that can fit in this process's
memory; this is a small in-memory example, not an arbitrary-precision API claim.

Run `python3 examples/parity/compare.py` from the repository. It builds the Rust
example offline and compares fixed edge cases plus seeded generated cases.
It executes only the checked-in synthetic source. It does not claim that an
agent followed the skills successfully or that arbitrary ports preserve behavior.

A real migration also needs source revision, deployment constraints, measured
performance when required, and system-specific recovery/side-effect tests.
