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
output destinations and the executable parity example. No tests need live
accounts or production systems. Skills are also checked with the skill-creator
frontmatter validator during development. That validates packaging; it does
not establish that an agent will follow every instruction correctly.

The first version remains a migration assistant's toolkit. It has not yet been
validated through an independent agent-led migration of a production codebase.
Original code, skill text and templates are MIT licensed. Nothing is published
automatically; local commits, merges and external publication remain distinct.
