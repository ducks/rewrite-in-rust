# Rust library migration playbook

Use this as a decision map while analyzing, specifying and implementing a port.
The source defines required behavior; Rust idioms define how to express it.
Do not preserve a poor internal design solely because it existed in the source.
Do preserve observable semantics unless the user authorizes a change.

| Decision in front of you | Read | Expected result in the spec/design |
| --- | --- | --- |
| What should callers see? | [Library API](library-api.md) | Public surface, invariants, compatibility and feature policy |
| Who owns this value? | [Ownership and types](ownership.md) | Ownership boundary and justified sharing/copies |
| How do failure and wire data work? | [Errors and serialization](errors.md) | Matchable failures, schema behavior, error tests |
| Do we need async or threads? | [Concurrency](concurrency.md) | Work bounds, task owner, cancellation and shutdown |
| Which dependency replaces this tool? | [Crate decisions](dependencies.md) | Required features, alternatives and verified tradeoffs |
| How do we retain a native API? | [Unsafe and FFI](ffi.md) | ABI, allocation ownership and safety preconditions |
| What evidence demonstrates compatibility? | [Library testing](testing.md) | Caller-level, differential and failure tests |
| Where should we optimize? | [Performance](performance.md) | Workload, measurement and semantics-preserving change |

Start library migrations with library API, ownership, errors and testing.
Load the remaining topics when the source requires them. Each guide gives a
preferred starting point, exceptions, executable examples where appropriate,
and translation mistakes. Consult the relevant source-language guide too.

## From advice to an ARF spec

Do not paste these guides into a plan. Apply them to concrete source findings.
For example, if a Python function mutates its input list, decide explicitly
whether the Rust API accepts `&mut [T]` or returns a new allocation; that choice
changes observable behavior. Cite the source function and its caller tests.
Record the chosen signature, mutation/ordering/error contracts, rejected
alternatives when material, and how the tests will expose a mismatch.

Use `.arf/specs/` for each implementable slice and `.arf/roadmap.arf` for their
dependencies. Put shared architecture decisions in `artifacts/design.md`.
Unresolved ABI, caller, or dependency constraints belong in open questions,
not in a guessed implementation. Ready means the plan is actionable, not that
implementation has happened. See [ARF format](../arf-format.md).

The fenced Rust examples in these guides are compiled and exercised by
`cargo test --doc` in this repository. They teach bounded decisions, not a full
production library. Passing examples do not verify an unrelated port.
