# Coming from JavaScript and TypeScript

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| undefined vs null vs absent key | Explicit representation at serialization boundary | Omitted vs null output |
| Number and BigInt | Choose range/precision deliberately | Beyond 2^53, NaN, infinity |
| Objects and Maps | Typed structs plus explicit ordered collections | Numeric-looking property keys |
| Promises and event loop | Runtime and task ownership | Start timing and cancellation |
| Structural types/type assertions | Runtime validation plus typed results | Malformed external JSON |
| Exceptions | Result categories mapped to the public error contract | Rejection and partial writes |

Rust String is UTF-8; JavaScript string indexing uses UTF-16 code units. Test
emoji, combining characters and invalid surrogate handling at protocol boundaries.
Do not replace string length/index behavior silently. serde_json is not a drop-in
for every JSON.stringify edge case: omission, number formatting and special
values need fixtures.

An async Rust function produces a future; it needs polling. Replacing promises
without reasoning about when work starts can change ordering. Async also does
not mean CPU work is parallel.

For Node packages with native hot paths, napi-rs may let you preserve the public
JS API. Browser UI, DOM integration and bundling do not disappear when a core
moves to Rust/Wasm. An Electron rewrite also requires deliberate UI decisions.

References: [ECMAScript](https://tc39.es/ecma262/),
[napi-rs](https://github.com/napi-rs/napi-rs).
