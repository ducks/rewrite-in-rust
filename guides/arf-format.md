<!-- Contract snapshot from ducks/arf SPEC.md, planning schema version 2. -->

# ARF planning format, version 2

ARF is UTF-8 TOML for specifications and roadmaps. Version 2 replaces the old
unversioned reasoning record format. Canonical examples live in
`arf template spec` and
`arf template roadmap`. The Rust types and validator in
`arf` library implement this contract. No Git metadata is required.

## Storage

`.arf/specs/<name>.arf` contains one specification. `.arf/roadmap.arf` contains
one roadmap. Names contain 1–100 ASCII lowercase letters, digits, hyphens or
underscores, without extensions or path separators. A step's `spec` resolves
only inside `.arf/specs/`; no arbitrary file path is accepted.

## Specification

All fields in the template are required; unknown fields are rejected. The top
level has `schema_version = 2`, `status = "draft" | "ready"`, and nonempty strings
`what`, `why`, `how`, `backup`. Preserve the familiar ARF action, rationale,
approach and fallback fields. `context` contains:

- `scope`: nonempty array of included behaviors.
- `non_goals`: array of explicitly excluded behaviors (may be empty).
- `inputs`, `outputs`: nonempty descriptions of contracts and side effects.
- `acceptance`, `tests`: nonempty arrays of measurable criteria and checks.
- `evidence`: array of source paths/revisions, observations, or requirements.
- `risks`: array of compatibility, rollout, or implementation risks.
- `open_questions`: array of unresolved decisions or missing evidence.

Every array member must be nonempty. Ready specs require evidence and no open
questions. Readiness is an author's assertion, not proof of correctness;
validation cannot detect invented evidence or vague acceptance criteria.

## Roadmap

Required fields: `schema_version = 2`, `status`, nonempty `what` and `why`, and
one or more `[[steps]]`. Each step has a positive integer `order`, unique `spec`,
nonempty `summary`, and `depends_on` array of other step names. Each dependency
must exist, appear once, and have a strictly lower order. This rejects cycles
and self references. Equal orders are allowed for independent steps; array
order is not execution order. ARF does not execute any steps.

All referenced specs must exist and validate. A ready roadmap requires ready
specs. `arf check` also validates every spec in the directory, including those
not on the roadmap. `arf check --ready` requires every document to be ready.
Schemas are strict to catch misspelled fields; breaking changes require a new
version. JSON output uses an envelope `{ "schema_version": 2, "data": ... }`;
runtime errors use `{ "schema_version": 2, "error": "..." }` on stderr.

## Writing useful plans

Inspect the existing codebase and record source evidence before declaring a
plan ready. Split work by observable deliverable, with acceptance checks and
explicit dependency edges. Keep drafts honest about unknowns. A roadmap is an
implementation handoff, not a claim that its work has been completed.

## Rust migration handoff

Keep assessment, contract fixtures and test evidence in `artifacts/`. The
implementation plan lives in `.arf/specs/*.arf` and `.arf/roadmap.arf`; do not
maintain another dependency graph in progress notes. Each slice spec cites
source baseline, contract IDs, relevant files, validation commands and rollback
boundaries in its fields. Split the initial draft based on actual source
boundaries, not a fixed number of phases. Track execution results separately
in `artifacts/progress.md`; ARF readiness does not mean implementation is done.

Run `arf --project PATH check`, then `check --ready` when the handoff is ready.
The schema-2 ARF binary is required (older releases track reasoning instead).
Install the tested public revision:

```sh
cargo install --git https://github.com/ducks/arf --rev ec5e158e50d449ae954e44db856ec0cf67a00f1a --locked arf-cli
```

No sibling checkout is needed by this tool at build or runtime. If ARF is not
available, explicitly report its validation as not run.
