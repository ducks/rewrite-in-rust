---
name: rewrite-in-rust
description: "Guide a behavior-preserving migration of an existing codebase to Rust, from source analysis through parity verification and cutover. Use for an actual port, not ordinary Rust maintenance."
---

# Rewrite in Rust

Start by reading the user's requested scope, repository instructions, Git state,
and any existing migration artifacts. Preserve ongoing work. If this bundle was
initialized by the CLI, `migration.json` identifies the source; `artifacts/`
contains the working evidence. Write specifications and the dependency roadmap
in `.arf/` using [ARF format](../../guides/arf-format.md). The initial ARF files
are drafts, not source findings. ARF uses an ordinary folder, never a dedicated
branch or worktree. Do not infer authority to deploy from authority
to implement. The tool creates a workspace, not a finished translation.

## Rust engineering decisions

Use the [Rust library migration playbook](../../guides/rust/index.md) as the
knowledge map. For a library, start with public API, ownership, errors and
caller-level testing; load concurrency, FFI and performance when relevant.
Apply the examples to the actual source contracts rather than copying their
simplifications into production. Record concrete signatures, invariants,
dependency decisions and verification in the ARF specs. Resolve Rust design
questions while planning, not only after implementation hits a compiler error.

## Route by evidence, not by elapsed steps

1. [Analyze](../rir-analyze/SKILL.md): establish scope, baseline and constraints.
2. [Characterize](../rir-characterize/SKILL.md): capture observable behavior.
3. [Design](../rir-design/SKILL.md): select Rust boundaries and migration slices.
4. [Port](../rir-port/SKILL.md): implement one end-to-end slice at a time.
5. [Verify](../rir-verify/SKILL.md): compare against the original and investigate
   differences, including failures and side effects.
6. [Cut over](../rir-cutover/SKILL.md): prepare packaging and rollback, then
   execute only the rollout already authorized by the user.

Resume at the earliest stage lacking evidence. Existing trustworthy artifacts
can satisfy a stage; do not force a new ceremony. For a small script, the
artifacts may be short. For mixed-language systems, route each boundary through
its own [language guide](../../guides/languages/index.md). Read only applicable
practice skills, linked by the stage skills, rather than the entire bundle.

The goal is the requested Rust implementation. Scope may include a full rewrite
or an incremental component replacement. Make a smaller-first recommendation
when evidence supports it without substituting your own goal for the user's.

## Planning handoff

If the user requests specs and a roadmap, complete analysis, characterization
and design to the depth needed for that handoff; do not start implementation.
Replace the initial migration draft with bounded specs and dependency-ordered
roadmap steps. Run `arf check` and, once ready, `arf check --ready`. Report any
unavailable validation or unresolved source questions. For a requested rewrite,
continue into implementation using those same plans.

## Completion contract

Record source revision, contract IDs covered, intentional differences, commands
actually executed, results, untested targets, and remaining risks. Compilation
is evidence of type correctness, not compatibility or performance. A missing
oracle is an explicit verification limit, not permission to invent its output.
A source defect can be fixed when authorized; document the resulting difference
instead of encoding a vulnerability merely to make a parity test green.

Proceed through reversible implementation and local testing without repeated
approval requests. Ask only for missing material requirements or actions outside
the authorized scope. Never copy private data into fixtures or send it to an
external model/service without authorization.
