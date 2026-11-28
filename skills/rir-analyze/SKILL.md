---
name: rir-analyze
description: "Analyze an existing application before a Rust migration: interfaces, dependencies, state, deployment constraints and the smallest useful migration boundary."
---

# Analyze the source

Input: source tree and requested outcome. Output: `artifacts/assessment.md`.

Read manifests, launch scripts, public interfaces and tests before translating
files. Record the revision or other reproducible baseline, dirty changes, build
commands, target platforms, license notices, deployment model and unavailable
resources. Inspect code before executing build scripts from an unfamiliar repo;
source tests may access production credentials, install hooks or modify data.

Map actual behavior: CLI flags and exit codes, HTTP routes, exported symbols,
serialization, persisted schemas, queues, scheduled jobs, file permissions and
external systems. Trace one representative request from input to durable state
and output. Identify entry points hidden in plugins, generated code, shell
scripts, runtime reflection and dynamically loaded modules.

Make a dependency map of capabilities, not a list of package names. Classify
native libraries, platform APIs, proprietary SDKs and runtime plugins as retain,
replace, wrap or unresolved. Use [tool alternatives](../../guides/tool-alternatives.md)
as candidates, then inspect the exact upstream versions and licenses.

Record why Rust is wanted: distribution, memory safety, latency, CPU cost, or
maintainability. Name a measurable acceptance condition when one exists. Do not
promise a speedup based on language choice. Existing Rust or a small stable
wrapper may already satisfy a requested outcome; report the tradeoff.

Exit evidence: scoped interfaces, source baseline, environmental constraints,
known side effects and open questions. A missing integration environment can
block live validation without blocking pure logic work. Resolve questions that
would change public behavior before committing to that behavior.
