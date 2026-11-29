---
name: rir-verify
description: "Verify a Rust port against the source behavior, with differential tests, failure cases, representative performance measurements and explicit evidence limits."
---

# Verify the port

Read [the decision guide and tested examples](../../guides/rust/testing.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Input: implemented slices and characterization harness.
Output: `artifacts/verification.md` with commands, results and contract coverage.

Run old and new implementations on the same synthetic cases in isolated state.
Compare all declared observables, including stdout/stderr separation, status,
ordering, mutations, permissions and recovery behavior. Diagnose mismatches;
do not rewrite expected values to agree with the port without a justified
contract change. Replay independently captured cases, not only cases generated
from the new implementation's assumptions.

Run Cargo formatting, applicable tests and Clippy for actual supported targets
and feature combinations. Record commands and versions. Optional tools have
specific uses: property tests for invariants and broad input ranges, fuzzing for
parsers/FFI, Miri for applicable unsafe paths, sanitizers for native integration.
No single check proves absence of memory errors or behavioral equivalence.
Do not impose heavyweight testing on a tiny reversible adapter without a risk
that the additional test would catch.

If performance is an acceptance condition, use [performance](../rir-performance/SKILL.md).
Compare equivalent workloads, optimized builds, warm/cold conditions and error
rates; retain raw benchmark setup. Do not present a debug-vs-release comparison
as a language result.

For stateful systems, verify old data can be read, schema/version transitions
are correct, concurrent operations preserve invariants, and a process crash
has a defined recovery path. Never replay real financial or messaging actions
as a test. Verify service behavior only within existing authorization.

Exit evidence: all in-scope contracts passed or have explicit accepted
exceptions, results are reproducible, and unknown targets/integrations are
listed. A migration can be implementation-complete but awaiting live validation;
report that accurately rather than marking it fully verified.
