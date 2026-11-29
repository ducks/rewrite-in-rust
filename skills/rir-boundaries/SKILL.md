---
name: rir-boundaries
description: "Preserve CLI, HTTP, serialization, persistence and error contracts when implementing Rust replacements."
---

# Errors and external boundaries

Read [the decision guide and tested examples](../../guides/rust/errors.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Input: externally visible contracts and trust boundaries. Output: typed
adapters, error policy and compatibility tests.

Represent recoverable failures with `Result`; absence is `Option` only if it
is not a failure. Avoid panics for malformed input and expected environmental
errors. Distinguish a typed library error callers can act on from richer
application-level diagnostic context. Do not erase useful categories just to
return one string everywhere.

Map fields explicitly at serialization boundaries. Audit missing/null/default,
unknown fields, enum tags, timestamp formats, integer/floating representation,
byte encoding and stable ordering. Derived serializers do not automatically
match the source language. Preserve old schema versions until the migration
contract explicitly changes them.

For CLIs, preserve exit codes, stream separation, piping behavior, argument
parsing, prompts and noninteractive failure. Shell pipelines and Nushell
structured values need intentional adapters. JSON mode should not interleave
progress logs with a machine document. Sanitize provider-controlled terminal
text and redact secrets from both successful output and nested error chains.

For HTTP clients/servers, make authentication, redirects, TLS, timeouts, body
limits and retry behavior explicit. Use test-only endpoints rather than a
production flag that can leak credentials to arbitrary hosts. Preserve idempotency
and failure semantics; a timeout after sending a mutation is not proof of failure.

For durable files, identify atomic replacement, fsync needs, permissions, locks
and versioning from the source contract. A temporary file does not by itself
establish crash durability. Database transaction isolation and uniqueness
constraints are behavior, not mere implementation details.

Reference: [Serde's model](https://serde.rs/). Verify any wire-specific feature
against the chosen format crate and source fixtures rather than relying on the
generic serialization framework to decide semantics.
