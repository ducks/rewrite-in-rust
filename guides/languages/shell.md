# Coming from Shell and Nushell

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| Text pipelines | Explicit streaming and process contracts | Broken pipe and partial input |
| Shell expansion and quoting | Command::arg without shell interpolation | Spaces, newlines, metacharacters |
| Exit status / pipefail | Explicit error propagation | Which stage determines status |
| Environment/cwd | Scoped configuration and paths | Unset vs empty, relative paths |
| Nushell records/tables | Typed JSON boundary or native wrapper | Data types, nulls, column shapes |
| External utilities | Retain a subprocess or select a Rust library | Flags, locale, output encoding |

List each external executable and observable dependency before replacing a
pipeline. Command does not expand globs, variables, pipes or redirection; that
is usually desirable but may change behavior. OsString/Path handle values that
are not UTF-8. Avoid routing secrets through process arguments.

A Nushell function may return structured values while an external Rust binary
returns bytes. Preserve the shell experience with a wrapper that invokes JSON
mode and parses it, or explicitly document the changed interface. Do not claim
that emitting pretty text is equivalent to a native table.

Credential files, permissions and ambiguous remote mutations matter even for
short scripts. Small wrappers may be worth retaining; binary distribution is a
reason to port, not evidence every shell utility needs replacement.

References: [std::process](https://doc.rust-lang.org/std/process/),
[Nushell external commands](https://www.nushell.sh/book/running_externals.html).
