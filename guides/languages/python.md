# Coming from Python

| Source habit | Rust decision | Parity probe |
| --- | --- | --- |
| Arbitrary-size integers | Checked fixed-width domain or big-integer crate | Values outside i64/u64 |
| None, missing keys, truthiness | Separate Option, explicit defaults and errors | Missing/null/zero/empty |
| Insertion-ordered dicts | Choose representation intentionally | Duplicate keys and iteration order |
| Exceptions/context managers | Result and resource guards | Cleanup after failures |
| Generators/iterators | Borrowed or owned iterators | Laziness and errors mid-stream |
| Mutable object graphs | Owned structs, IDs, limited shared ownership | Aliasing and identity |

Port the actual contract of parsing functions: Python's int parsing and Rust's
FromStr do not necessarily accept the same whitespace, signs or Unicode digits.
Likewise //, %, and rounding rules need explicit comparisons for negatives.
Strings and bytes are distinct in both languages, but indexing models differ.

For NumPy/Pandas/ML workloads, first identify which native kernels already do
the expensive work. A Rust rewrite around the same kernels is not automatically
faster. Consider retaining the Python integration through PyO3 when the package
ecosystem is the real dependency. Preserve packaging and interpreter constraints.

Source references: [Python language reference](https://docs.python.org/3/reference/),
[PyO3](https://github.com/PyO3/pyo3). Capture fixtures for exceptions, integer
bounds, dictionary ordering and iteration side effects before implementing.
