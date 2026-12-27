# Contributing to nmea-0183-rs

## Getting started

```sh
git clone https://github.com/amoutiers/nmea-0183-rs
cd nmea-0183-rs
git config core.hooksPath .githooks   # enable pre-commit checks (fmt + clippy)
cargo test --all-features             # verify everything passes
```

## TDD workflow

Tests come first. Every change follows this cycle:

1. **Write a failing test** using a real fixture when available. Follow the [fixture guidance](#test-fixture-sources-in-order-of-preference) for synthetic cases and verify checksums.
2. **Watch it fail** — `cargo test --all-features` must show the new test failing for the right reason (missing struct, wrong value, etc.).
3. **Write the minimum code** to make it pass.
4. **Add a roundtrip test** — for every NMEA sentence: construct a struct, call `to_sentence()`, re-parse with `parse_frame()` + `Type::parse()`, assert fields match. This catches encode/decode asymmetry.
5. **Run the full suite** before committing:
   ```sh
   cargo fmt
   cargo clippy --all-features --all-targets -- -D warnings
   cargo test --all-features
   ```
   CI enforces all three — a commit that fails any of them blocks the publish workflow.

## Adding a standard NMEA sentence type

1. Create `src/nmea/sentences/xyz.rs` with struct + `parse()` + `NmeaEncodable` impl + `#[cfg(test)]` block
2. Add `xyz = []` to `[features]` in `Cargo.toml`, and add `"xyz"` to its category feature; `nmea` enables the category features
3. Add `#[cfg(feature = "xyz")] mod xyz;` and `#[cfg(feature = "xyz")] pub use xyz::*;` to `sentences/mod.rs`
4. Add `["xyz", Xyz, "XYZ"],` to the `standard:` section of the `nmea_sentences!` macro in `nmea/mod.rs`
5. Add `feature = "xyz"` to the `any(...)` gate in `lib.rs`
6. Create `tests/nmea/xyz.rs` with `dispatch`, `decode_encode`, and `roundtrip` tests
7. Register the test module in `tests/nmea.rs` with `#[path = "nmea/xyz.rs"] mod xyz;`

## Adding a proprietary NMEA sentence type

Proprietary sentences start with `$P` (e.g. `$PASHR`, `$PSKPDPT`). The frame parser
sets `talker = ""` and `sentence_type` = the full address, so there is no collision
with standard 3-char sentence types.

1. Create `src/nmea/sentences/pxyz.rs` — same pattern as standard, but:
   - Set `const SENTENCE_TYPE: &str = "PXYZ";` to the full wire address
   - Set `const PROPRIETARY: bool = true;`; `to_sentence(talker)` then ignores `talker`
   - In tests, call `value.to_sentence("ignored")` and assert that the output starts with `$PXYZ`
2. Add `pxyz = []` to `[features]` in `Cargo.toml`, and add `"pxyz"` to `nmea_proprietary`
3. Add `#[cfg(feature = "pxyz")] mod pxyz;` and `#[cfg(feature = "pxyz")] pub use pxyz::*;` to `sentences/mod.rs`
4. Add `["pxyz", Pxyz, "PXYZ"],` to the `proprietary:` section of the `nmea_sentences!` macro in `nmea/mod.rs`
5. Add `feature = "pxyz"` to the `any(...)` gate in `lib.rs`
6. Create `tests/nmea/pxyz.rs` with `dispatch`, `decode_encode`, and `roundtrip` tests
7. Register the test module in `tests/nmea.rs` with `#[path = "nmea/pxyz.rs"] mod pxyz;`

## What each sentence file must contain

**Unit tests** in `src/nmea/sentences/{type}.rs`:

```rust
#[cfg(test)] mod tests {
    // Required:
    //   {type}_empty           — parse sentence with all empty fields, assert all None
    //   {type}_encode_roundtrip — construct → to_sentence() → parse_frame → parse → assert_eq
    // At least one fixture test:
    //   {type}_{description}_{source} — parse a real sentence, assert key fields
}
```

**Integration tests** in `tests/nmea/{type}.rs`:

```rust
#![cfg(feature = "{type}")]
// Required:
//   dispatch      — NmeaSentence::parse() returns the correct variant
//   decode_encode — parse raw sentence → encode → re-parse → assert_eq
//   roundtrip     — construct struct → to_sentence() → parse → assert_eq
```

## Test naming conventions

- `{type}_empty` — all fields None (no source suffix)
- `{type}_encode_roundtrip` — construct → encode → re-parse → assert equal
- `{type}_{description}_signalk` — from SignalK fixtures
- `{type}_{description}_gpsd` — from GPSD fixtures
- `{type}_{description}_pynmeagps` — from pynmeagps fixtures
- `{type}_{description}_gonmea` — from go-nmea fixtures
- Source suffix is always at the end of the test name
- Tests within each `mod tests` block are sorted alphabetically

## Test fixture sources (in order of preference)

The paths below refer to optional local copies in the ignored `external_fixtures/` directory.

1. **SignalK** fixtures in `external_fixtures/signalk/` cover real device edge cases.
2. **GPSD** captures in `external_fixtures/gpsd/` include Humminbird, Saab and pypilot samples.
3. **pynmeagps** — `external_fixtures/pynmeagps/` — canonical field definitions for struct design
4. **go-nmea** — `external_fixtures/go-nmea/` — 80+ sentence types with test fixtures
5. **MarNav** test vectors are available in `external_fixtures/marnav/test_vectors.nmea`.
6. **Synthetic** fixtures may cover cases with no real sample. Use a documented wire format and the `_synthetic` suffix. To verify the checksum, XOR all bytes between `$`/`!` (exclusive) and `*` (exclusive) and format the result as two uppercase hexadecimal digits.

## Test rules

- Every sentence must have an `_empty` test and an `_encode_roundtrip` test
- End each fixture test name with its source, such as `_signalk`, `_gpsd`, `_pynmeagps`, `_gonmea`, `_marnav`, `_iec`, `_nmea_301` or `_synthetic`.
- Use `assert_eq!(original, parsed)` for roundtrip tests — not field-by-field comparison
- Use `expect("description")` instead of `unwrap()` (clippy enforces this)

## Code style

- Zero external dependencies — no `nom`, no proc-macro, no `syn`/`quote`, no `serde`
- No `unwrap()` in library code — `expect("description")` in tests only
- No `panic!`, `todo!`, or `#[allow(dead_code)]` in `src/`
- Rust edition 2024, MSRV 1.85.0
- AIS encoding is stateless: the crate constructs `!AIVDM`/`!AIVDO` lines, while callers own emission scheduling. See [SENTENCES.md](SENTENCES.md#ais) for protocol coverage.

## API policy

- Source-breaking changes are allowed across the public API. Remove obsolete compatibility aliases and adapters instead of maintaining historical signatures.
- Keep interfaces that serve distinct current use cases, including permissive and strict frame validation.

## Known design issues

- **`FieldWriter::f32` formatting** — `format!("{v}")` may drop trailing `.0` or leading zeros vs original wire format (checksums still match).

## Reporting issues

For bugs, open a GitHub issue with a minimal reproducible NMEA/AIS sentence.
Remove sensitive data and recompute the checksum if you edit the payload.
Report vulnerabilities privately as described in [SECURITY.md](https://github.com/amoutiers/nmea-0183-rs/blob/main/SECURITY.md).
