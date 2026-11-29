# Agent guidance

This repository packages an agent workflow and Rust CLI, not an automatic
source translator. Keep initialization separate from claims of conversion.
Preserve the source and require evidence for compatibility/performance claims.

Start branches from main; do not stack branches unless requested. Merge with
--no-ff. Do not publish, deploy, or install global skills without authorization.

After changes, run cargo test, cargo fmt --check, Clippy, the CLI validate
command, and scripts/validate-skills.py. Run the parity example after changing
its contract or implementations. Do not add new blanket approval gates for
ordinary reversible implementation. Keep language guides decision-focused.
