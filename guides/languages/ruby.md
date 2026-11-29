# Coming from Ruby

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| Open classes/metaprogramming | Explicit extension points and registries | Generated methods and hooks |
| Symbols, hashes, nil | Typed keys and Option | Missing key vs nil and order |
| Exceptions/ensure | Result and cleanup guards | Errors during cleanup |
| Blocks/enumerators | Closures and iterators | Laziness and nonlocal control flow |
| String encodings | Bytes/UTF-8 plus explicit conversion | Invalid encodings and length |
| ActiveRecord callbacks | Explicit state/transaction boundaries | Callback order and rollback |

Framework conventions can be more important than source syntax. Trace route
resolution, implicit database queries, callbacks, default scopes, time-zone
configuration and serialization before choosing Rust replacements. An ORM is
not a promise that the same queries or transactions occur.

Characterize arbitrary-precision arithmetic, division, truthiness, coercion and
exception classes at public boundaries. Preserve essential dynamic plugin
behavior through an explicit contract or retain the Ruby boundary when required.

Reference: [Ruby documentation](https://docs.ruby-lang.org/en/).
For framework-heavy applications, migrate a bounded API/job first unless the
user's scope requires a full replacement and its dependencies are accounted for.
