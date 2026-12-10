# rewrite-in-rust

A structured skill tree and local CLI for agent-assisted Rust migrations.
Analyze the source, capture its behavior, choose Rust boundaries, port in slices,
and verify the result. Rust is the implementation target; compatibility is an
observable outcome to test, not a consequence of successful compilation.

## Start

```sh
cargo run -- tree
cargo run -- guide python
cargo run -- guide tools
cargo run -- init --source ../existing-app --output ../existing-app-migration --from python
```

The destination must be new and separate from the source; its parent must exist.
Initialization copies the skill bundle, language guides and six artifact
starting points, plus `migration.json` and an `AGENTS.md` entrypoint. It never
executes, scans, uploads or changes the source code. Its source revision starts
unknown and its state is explicitly `not_started`.

Open the generated workspace in your coding agent and ask it to follow
`skills/rewrite-in-rust/SKILL.md` for the source named in `migration.json`.
The agent examines and implements the port; the CLI provides the workflow and
evidence structure. There is no hidden model API, paid service, background
agent, global skill installation, or automatic source-to-source compiler.

```sh
cargo run -- skill rir-characterize
cargo run -- validate
cargo run -- tree --json
```

Application commands support `--json` with a versioned `{schema_version, kind,
data}` envelope. Runtime errors use a JSON error document on stderr; Clap's
help/version and usage errors retain its standard output. `validate` checks the
bundled graph and references, not the correctness of a migration. `init` refuses
existing files/directories/symlinks. Preparation failures clean up temporary
files; a process crash during final installation may leave a partial destination.

Install with `cargo install --path . --locked`. The binary embeds its complete
bundle and does not need this checkout at runtime. Conventional Linux/macOS
Cargo builds need no Nix runtime. The Nix flake targets Linux x86_64/aarch64.

## Rust knowledge the agent uses

The [Rust library migration playbook](guides/rust/index.md) is the knowledge
entrypoint. It guides the agent while analyzing the source, writing ARF specs,
and implementing the port. Each topic explains a default approach, when to
choose differently, common translation mistakes, and checks that justify the
decision. Relevant topics include executable Rust examples and official sources.

```text
guides/
├── rust/
│   ├── index.md          # Decision map and applying guidance to ARF specs
│   ├── library-api.md    # Public API, constructors, traits, MSRV and features
│   ├── ownership.md      # Borrowing, owned values, lifetimes and domain types
│   ├── errors.md         # Typed failures, serialization and validated inputs
│   ├── concurrency.md    # Sync/async choices, bounded work and task lifecycle
│   ├── dependencies.md   # Crate selection, feature policy and packaging
│   ├── ffi.md            # Foreign boundaries, allocation and unsafe contracts
│   ├── testing.md        # Caller tests, parity, invariants and failure cases
│   └── performance.md    # Measurement and behavior-preserving optimization
├── tool-alternatives.md  # Familiar libraries/tools mapped to Rust candidates
└── languages/           # Semantic traps coming from each source language
```

The stage and practice skills link to the relevant guides. A library migration
starts with API design, ownership, errors and testing, then loads other topics
as needed. The agent records decisions against actual source evidence rather
than imposing one architecture or adding every suggested crate.

```sh
rewrite-in-rust guide rust
rewrite-in-rust guide library-api
rewrite-in-rust guide ownership
rewrite-in-rust guide dependencies
```

Other topic names are `errors`, `concurrency`, `ffi`, `testing`, `performance`,
and `tools`, plus the source-language names. Guides are embedded in the CLI and
copied into initialized workspaces, so the agent does not need this checkout.
The exact Rust code blocks are compiled and exercised as doctests during
`cargo test`; the invalid-lifetime example must fail to compile. Examples cover
both successful behavior and relevant failure cases. They are teaching examples,
not evidence that an arbitrary migrated library is correct.

## Generated workspace layout

For `--output ../existing-app-migration`, the generated directory looks like:

```text
existing-app-migration/
├── AGENTS.md                  # Entry instructions for your coding agent
├── migration.json             # Source location, language, initial state
├── .arf/
│   ├── roadmap.arf            # Ordered migration slices and dependencies
│   └── specs/
│       └── migration.arf      # Initial draft; agent replaces/splits as needed
├── artifacts/
│   ├── assessment.md          # Source inventory, baseline and constraints
│   ├── contracts.md           # Observable behavior to preserve
│   ├── design.md              # Rust architecture and dependency decisions
│   ├── progress.md            # Implementation results by spec
│   ├── verification.md        # Parity checks, results and remaining gaps
│   └── cutover.md             # Packaging, rollout and rollback
├── skills/                    # Workflow stages and Rust practice skills
├── skills.json                # Skill catalog and prerequisites
└── guides/
    ├── arf-format.md          # Shared specification and roadmap contract
    ├── tool-alternatives.md   # Rust options for familiar tools/libraries
    ├── languages/             # Guidance for the source language
    └── rust/                  # Decision guides and executable Rust examples
```

Initialization creates this directory and draft files. It does not create a
Git repository or a Cargo workspace. The original application stays at the
source path recorded in `migration.json`.

The agent fills in `artifacts/` from its source inspection, writes a spec for
each bounded migration slice in `.arf/specs/`, and connects those specs through
`.arf/roadmap.arf`. Specs describe scope, contracts, acceptance tests, evidence,
risks and fallback; the roadmap describes their dependency order. You provide
the goal and review the plan; the agent writes these documents.

If you request implementation, the agent creates Rust code under `rust/` by
default, choosing a single crate or Cargo workspace to fit the project. That
directory is not generated by `init`. Plans stay in `.arf/`; implementation and
verification results go in `artifacts/`. A planning-only request stops before
creating the Rust implementation.

## The skill tree

```text
rewrite-in-rust
  rir-analyze
    rir-characterize
      rir-design
        rir-port
          rir-verify
            rir-cutover

Conditional practice skills:
  rir-ownership     rir-boundaries     rir-concurrency
  rir-ffi           rir-performance
```

This is a progression of evidence, not a requirement to read every file or hold
six approval meetings. Stages can use existing evidence, and port/verify repeat
for each slice. Read relevant practice skills when the migration needs them.
Each skill defines inputs, decisions, outputs and exit evidence. Relationships
live in `skills.json`; local references are checked by both the CLI and a script.

The [language guides](guides/languages/index.md) cover Python, JS/TS, Go, C/C++,
Java/C#, shell/Nushell and Ruby. The [alternatives map](guides/tool-alternatives.md)
compares capabilities and semantic traps instead of promising drop-in crates.

The bundle keeps its relative directory layout when exported. Agents can read
it locally without installation; if installing into another skill system, copy
the complete skills and guides hierarchy so cross-references still resolve.
No tool-specific global setup is changed by this CLI.

## What good migration evidence looks like

The initialized `artifacts/` directory separates source assessment, behavior
contracts, architecture, slice progress, verification and cutover. Fill these
with source locations, actual test commands/results and unresolved questions.
The generator intentionally does not mark anything analyzed or verified.

See the [worked Python-to-Rust example](examples/parity/README.md), including
Unicode, malformed input and sorting tests. It demonstrates differential
verification, not an autonomous migration or a benchmark. Full UI rewrites,
proprietary SDKs and complex data migrations still need their own engineering.

## Development

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo run -- validate
python3 scripts/validate-skills.py
python3 examples/parity/compare.py
nix flake check
```

Tests cover bundle validity, dependency cycles, source preservation, invalid
output destinations, CLI guide access and executable Rust guidance. The separate
parity example checks the original and ported implementations. No tests need live
accounts or production systems. Skills are also checked with the skill-creator
frontmatter validator during development. That validates packaging; it does
not establish that an agent will follow every instruction correctly.

The first version remains a migration assistant's toolkit. It has not yet been
validated through an independent agent-led migration of a production codebase.
Original code, skill text and templates are MIT licensed. Nothing is published
automatically; local commits, merges and external publication remain distinct.

## ARF planning output

`init` now writes `.arf/roadmap.arf` and `.arf/specs/migration.arf` alongside the
skills and evidence templates. These are explicitly draft ARF schema 2 files.
Your agent inspects the source, then replaces them with concrete, bounded specs
and a dependency-ordered roadmap. Ask for a planning handoff to stop there, or
request implementation to continue through porting and verification.

ARF owns the planning contract; this tool bundles a documented snapshot in
[guides/arf-format.md](guides/arf-format.md). The Rust binary has no local path
dependency or automatic model calls. ARF validation is optional for using the
CLI, but requires the schema-2 implementation. Install the tested revision from
the public repository (older crates.io releases use a different format):

```sh
cargo install --git https://github.com/ducks/arf --rev ec5e158e50d449ae954e44db856ec0cf67a00f1a --locked arf-cli
```

Then validate the generated workspace:

```sh
arf --project ./migration check
# After the agent resolves questions and marks documents ready:
arf --project ./migration check --ready
```

Plans are ordinary files in the migration directory, suitable for committing
with the project. Neither tool creates a dedicated ARF branch or worktree.
Readiness is distinct from implementation status and correctness. Evidence and
execution results remain in `artifacts/`; `.arf/` is the authoritative plan.

To test compatibility against the pinned ARF binary, after building this tool:

```sh
cargo build --locked
python3 scripts/check-arf.py --arf "$(command -v arf)"
```

This integration check is local, performs no model calls, and leaves the source
untouched. No sibling checkout is required. If ARF is unavailable, continue
using the bundled format guide and explicitly report ARF validation as not run;
`rewrite-in-rust validate` checks the bundle, not generated ARF plans.
