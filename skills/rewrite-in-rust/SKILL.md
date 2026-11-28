---
name: rewrite-in-rust
description: "Guide a behavior-preserving migration of an existing codebase to Rust, from source analysis through parity verification and cutover. Use for an actual port, not ordinary Rust maintenance."
---

# Rewrite in Rust

Start by reading the user's requested scope, repository instructions, Git state,
and any existing migration artifacts. Preserve ongoing work. If this bundle was
initialized by the CLI, `migration.json` identifies the source; `artifacts/`
contains the working evidence. Do not infer authority to deploy from authority
to implement. The tool creates a workspace, not a finished translation.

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
