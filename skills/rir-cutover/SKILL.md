---
name: rir-cutover
description: "Prepare and execute an authorized rollout of a verified Rust replacement, including packaging, data compatibility, observability and rollback."
---

# Cut over with a reversible plan

Input: verification results and deployment constraints.
Output: `artifacts/cutover.md` and the rollout evidence actually obtained.

Prepare the artifact for the existing environment: binary names, configuration
precedence, OS/CPU/libc requirements, service unit, signals, file ownership,
credentials, and health/readiness behavior. Do not redesign deployment just
because the implementation language changed. Build from the recorded revision
and reproduce installation without relying on development tooling at runtime.

Separate implementation approval from publishing or production mutation.
Prepare a concrete rollout and rollback before any required approval; do not
pause reversible build and test work just because rollout will need approval.
Never delete the old source, deploy to production, rotate credentials, alter
DNS or publish a package on the assumption that a port request authorized it.

Record rollback triggers and compatibility constraints. Rolling back a binary
is insufficient if a new schema or background migration made old data
unreadable. Prefer expand/contract migrations where applicable; identify the
point after which restore or reconciliation is required. For ambiguous remote
writes, preserve recovery records and reconcile rather than blindly retrying.

If authorized, switch one bounded traffic slice or entry point, monitor the
same success/error/latency metrics used for the baseline, then widen scope.
Otherwise deliver the reviewed rollout plan and the locally verified artifact
with a clear pending status. Keep a record of changes, checks and operator
instructions that a new person can use without this conversation.

Completion: source revision, replacement revision, verification limits,
publication/deployment state and rollback readiness are explicit. A prepared
plan is not evidence that production has switched.
