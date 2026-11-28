---
name: rir-characterize
description: "Build a behavior inventory and executable characterization tests for a source application before replacing it with Rust."
---

# Characterize observable behavior

Input: assessment and runnable original where available.
Output: `artifacts/contracts.md` plus synthetic fixtures and an oracle runner.

Give each behavior a stable ID. Record input, observable output, status/exit,
state change, source evidence, failure cases and a comparison rule. Select
comparisons deliberately: exact bytes for protocols that require them; parsed
JSON only when key order/formatting are not part of the contract. Do not sort
arrays or remove fields just to hide differences. Record each normalization and
why it is allowed.

Capture empty input, boundary sizes, invalid data, Unicode, missing vs null,
ordering, time zones, errors, retries, timeouts, cancellation and partial writes
where the source exposes them. Trace environmental dependencies such as locale,
working directory, permissions, clock, RNG and concurrent scheduling. Control
these in a test harness rather than producing unstable golden files.

Use synthetic data and a loopback fake or transactionally isolated test system
for effects. Never run both implementations against production writes as a
comparison technique. Record response and state, including the case where a
remote write succeeds but its response is lost. Mock agreement proves the
assumed contract, not the provider's current live implementation.

For unavailable originals, distinguish source-derived expectations, documented
contracts and observations. Capture tests against those expectations and state
that differential parity remains unverified. Avoid weakening the contract to
fit whichever Rust code was easiest to write.

Exit evidence: the important behaviors have reproducible observations or
explicit uncertainty, and expected divergences are separate from accidental
regressions. Route numeric/string mismatches through the relevant
[language guide](../../guides/languages/index.md).
