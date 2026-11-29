# Coming from Java and C#

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| GC-owned object graph | Owners, IDs and scoped sharing | Identity, cycles, caches |
| Inheritance and interfaces | Composition, enums and behavior traits | Substitution and extension |
| null / nullable references | Explicit Option and validation | Missing/default/null fields |
| Exceptions/finally | Result plus guards | Cleanup and error translation |
| Reflection/annotations | Explicit registries or code generation | Plugin discovery and naming |
| Thread pools/tasks | Bounded threads or an async runtime | Cancellation and work completion |

Java and C# are not one runtime. Record the source runtime and inspect the
actual API semantics: task start, cancellation, collection order, decimal
arithmetic and serialization vary. Preserve decimal/currency precision rather
than replacing decimal types with f64. Test date/time and locale behavior.

DI containers and annotations may hide construction, routing and transactions.
Inventory their effects before replacing them with ordinary Rust functions.
Dynamic plugin loading may require retaining a service boundary or runtime;
traits alone do not reproduce reflection-based deployment.

Desktop and mobile applications need a UI/platform plan independently of moving
a core library to Rust. Retain an interoperability boundary when it lowers risk.

References: [Java specifications](https://docs.oracle.com/javase/specs/),
[C# language reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/).
