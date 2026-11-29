---
name: rir-design
description: "Plan a Rust migration using explicit ownership, compatibility boundaries, dependency choices and incremental vertical slices."
---

# Design the Rust implementation

Read [the decision guide and tested examples](../../guides/rust/library-api.md)
when applying this skill. Use its defaults as starting points and record source
evidence when choosing an exception.

Input: assessment and behavioral contracts. Output: `artifacts/design.md` and
ARF specs in `.arf/specs/` with `.arf/roadmap.arf` as the ordered slice plan.
Use [the ARF contract](../../guides/arf-format.md). Keep `artifacts/progress.md`
for execution results, not a competing plan.

Model the domain and ownership before picking frameworks. Use
[ownership and types](../rir-ownership/SKILL.md) for lifetimes and shared state;
[errors and boundaries](../rir-boundaries/SKILL.md) for public contracts.
Keep domain logic callable without the terminal, web server or credential store.
A single crate with modules is fine; introduce workspace crates when consumers,
build targets or public API boundaries justify them, not per source directory.

Choose sync vs async from the workload and existing concurrency contract.
Consult [concurrency](../rir-concurrency/SKILL.md) only if applicable. Identify
retained native interfaces through [unsafe/FFI](../rir-ffi/SKILL.md). Preserve
wire/storage representations at adapters even when internal types improve.

For every replacement dependency, record required features, runtime needs,
MSRV/toolchain, platform support, license, maintenance evidence and a fallback.
[Tool alternatives](../../guides/tool-alternatives.md) are starting points, not
one-to-one substitutions. Do not replace a mature library with an untested
custom implementation merely to reduce the dependency count.

Plan vertical slices with contract IDs, entry point, state owner, integration
seam, verification command and rollback boundary. Prefer a useful thin path
through input, domain, storage and output over translating all model classes
first. Preserve source availability until acceptance. Decide whether a parallel
binary, protocol adapter, FFI module or process boundary best fits the requested
scope. A rewrite need not preserve inheritance or source file layout.

Exit evidence: each slice has an observable acceptance condition, unresolved
compatibility decisions are visible, and the first slice can be implemented
without assuming a whole new platform or secretly changing behavior.

Replace the initial draft with source-backed specs for the chosen slices.
Include contract IDs, evidence and acceptance tests; leave unresolved decisions
in open questions. Validate references and dependency order with `arf check`.
Mark a handoff ready only when its material questions are resolved and run
`arf check --ready`; structural validation alone does not prove plan quality.

For a library rewrite, identify its consumers (Rust, foreign bindings or an ABI)
and design the public surface before the module layout. Read the
[crate decision guide](../../guides/rust/dependencies.md) for dependency and
feature choices. Make ownership, error categories, wire compatibility, MSRV and
supported targets explicit in the design and affected ARF specs.
