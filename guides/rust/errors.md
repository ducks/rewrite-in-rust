# Errors and serialization contracts

## Default and exceptions

A library returns typed errors callers can distinguish, with useful causes.
`thiserror` reduces boilerplate; a manual `Display`/`Error` implementation is
fine for a small dependency-free core. Keep `anyhow`-style application context
at an application boundary unless opaque errors are an intentional library
contract. Never print, exit or decide a retry policy for the caller by default.

Use `?` to propagate expected failures. Reserve panics for violated programmer
contracts that are explicitly documented; invalid external input is normally a
`Result`. Do not turn parse failures into default values or missing records.
Avoid secret values in `Display`, derived `Debug` and chained causes.

## Example: distinguish format failure from a domain violation

```rust
#[derive(Debug, thiserror::Error)]
enum CountError {
    #[error("count is not an unsigned integer")]
    Parse(#[source] std::num::ParseIntError),
    #[error("count must be positive")]
    Zero,
}
fn parse_count(text: &str) -> Result<u32, CountError> {
    let value = text.parse::<u32>().map_err(CountError::Parse)?;
    if value == 0 { return Err(CountError::Zero); }
    Ok(value)
}
assert_eq!(parse_count("3").unwrap(), 3);
assert!(matches!(parse_count("0"), Err(CountError::Zero)));
assert!(matches!(parse_count("nope"), Err(CountError::Parse(_))));
```

Whitespace and accepted numeric spellings remain contract decisions; do not add
`trim()` without checking the source. A wrapped cause may contain sensitive
input even if the top-level message does not; inspect the complete error chain.

## Example: separate wire representation from domain invariants

```rust
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRange { start: u32, end: u32 }
#[derive(Debug, PartialEq)]
struct Range { start: u32, end: u32 }
impl TryFrom<WireRange> for Range {
    type Error = &'static str;
    fn try_from(raw: WireRange) -> Result<Self, Self::Error> {
        if raw.start > raw.end { return Err("reversed range"); }
        Ok(Self { start: raw.start, end: raw.end })
    }
}
let raw: WireRange = serde_json::from_str(r#"{"start":2,"end":5}"#).unwrap();
assert_eq!(Range::try_from(raw).unwrap(), Range { start: 2, end: 5 });
let raw: WireRange = serde_json::from_str(r#"{"start":5,"end":2}"#).unwrap();
assert!(Range::try_from(raw).is_err());
assert!(serde_json::from_str::<WireRange>(r#"{"start":2}"#).is_err());
assert!(serde_json::from_str::<WireRange>(r#"{"start":2,"end":5,"typo":0}"#).is_err());
```

Here strict unknown-field rejection is intentional. If the existing protocol
allows additive fields, this attribute would break compatibility: omit it and
test that behavior instead. Deriving `Deserialize` directly on a validated domain
type can bypass its constructor; decode a DTO then perform checked conversion.

## Migration traps and checks

Missing, explicit null and an empty value may have different meanings. A plain
`Option<T>` field commonly maps both missing and null to absence; use an explicit
presence representation or custom decoding if the distinction is observable.
Check enum tags, field casing, integer ranges, floating-point special values,
timezones and byte encodings. A serialize/deserialize roundtrip can pass while
both sides disagree with the old wire format: test captured synthetic fixtures.

Sources: [Serde attributes](https://serde.rs/attributes.html),
[thiserror](https://github.com/dtolnay/thiserror).
