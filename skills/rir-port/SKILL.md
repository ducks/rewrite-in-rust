---
name: rir-port
description: "Implement a scoped Rust migration slice while preserving observable behavior and documenting source-language semantic differences."
---

# Port a vertical slice

Input: slice plan and its contract IDs. Output: working Rust code plus recorded
verification and remaining gaps in `artifacts/progress.md`.

Read the relevant [source-language guide](../../guides/languages/index.md).
Use the [Rust playbook](../../guides/rust/index.md) for the decision at hand;
its code examples are tested patterns, not a replacement for source contracts.
Start with the smallest runnable slice. Preserve boundary behavior while using
Rust types and ownership internally. Do not mechanically reproduce class trees,
global mutable state or dynamic dictionaries when a simpler model fits.

Compile early, then exercise the actual public entry point. Keep the original
runner alongside the Rust runner for contract tests. Build scripts and code
generation must be reproducible in a clean checkout; do not depend on a local
private path that disappears in CI. Pin the chosen toolchain/MSRV deliberately
and commit lockfiles where the project's packaging policy calls for them.

Use [ownership](../rir-ownership/SKILL.md) for borrow-checker friction and
[boundaries](../rir-boundaries/SKILL.md) for errors, serialization and CLI/API
contracts. Adding `clone`, `Arc<Mutex<_>>`, `unsafe`, or a boxed trait solely to
silence a diagnostic needs a concrete design reason. A cheap clone can be the
clearest correct ownership boundary; avoiding all allocations is not a goal.

Keep compatibility fixes separate from discretionary product changes. If a
newly discovered semantic difference invalidates the plan, update its contract
and record the decision. Do not stub a required command with a success message
or drop an integration while claiming the slice is complete.

Exit evidence: the slice runs end to end against its declared contracts, errors
are exercised, and unimplemented behavior is visibly excluded rather than
pretending success. Proceed to [verification](../rir-verify/SKILL.md), then
repeat for the next slice; no new permission round is needed for ordinary
implementation within the authorized task.
