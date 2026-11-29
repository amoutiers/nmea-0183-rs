# Unwired sentence drafts

These files are reference implementations for NMEA sentence types awaiting integration. The crate build, test suite, and package exclude this directory.

For each sentence added to the crate, move its implementation from `sentences/` to `src/nmea/sentences/` and its tests from `tests/` to `tests/nmea/`. Adapt both to the current API, validate the fixtures, and follow [CONTRIBUTING.md](../CONTRIBUTING.md). Remove the draft pair in the same change.

## Qualification

Each draft pair, including the existing pairs, needs unit, mutation, and migration checks. Keep a complete checksum-bearing frame in the test file for the public dispatch check. Label fixtures according to their source and cover any field behavior the mutation run shows to be untested.

Run `python3 drafts/check.py --mutations` from the repository root with Python 3, Cargo, and cargo-mutants available. The command creates a temporary copy of the working tree's source and tests and performs three checks.

- Runs each draft's tests as Rust unit tests and checks its empty-field default.
- Moves and registers each pair in the temporary crate. It checks public dispatch and encoding with the draft features enabled, the fallback to `Unknown` with them disabled, and a standalone build for each feature.
- Runs cargo-mutants on the migrated sentence implementations. Review and report survivors, timeouts, and non-compiling mutants.

`python3 drafts/check.py` runs the unit and migration checks alone. Both commands leave the source checkout untouched. Hardware verification and category assignment remain part of an eventual integration. When integrating LCD, update the existing dead-code expectations on the i16 field helpers it now uses.

## Format sources and checks before integration

The 24 drafts below use the crate's lenient field parsing and encode individual sentences. They preserve the fragment and correlation fields so callers can assemble messages. Exact wire tests cover checksums, field order and padding, and a separate parse of the encoded sentence. Test comments identify published examples and synthetic fixtures. Hardware interoperability remains to be checked.

| Formatter | Definition used | Checks to carry forward |
| --- | --- | --- |
| AGL | [IEC 2024][iec24] §8.3.9 | Verify header entries and multi-source group association with an alert manager. The header is the first entry of the message. IEC 62923-1 defines functional grouping. |
| AKD | [IEC 2024][iec24] §8.3.11 | Verify acknowledgement against an actual ALA, including systems that omit the acknowledging device fields. |
| DCN | [IEC 2007][iec07] p. 37 | Check equipment-specific variants and empty fields against a Decca capture. The distance field is position uncertainty in nautical miles. |
| EPM | [IEC 2024][iec24] §8.3.32 | Check property identifiers against the equipment standard. Exercise ordering, reassembly and wire escape decoding if adding message-level support. The tests include both fragments of the published command example. |
| ETL | [IEC 2024][iec24] §8.3.34 | Verify the order and answer-back variants against a telegraph capture, including installations with several engines. |
| GDC | [IEC 2024][iec24] §8.3.39 | Verify signal tables and time conversion by constellation. The NavIC epoch note in the consulted copy names GL, while the talker list names GI. The draft keeps the epoch as seconds without converting it. |
| GXA | [NMEA historical formats][legacy] p. 5 | Confirm the satellite-number range and null-field behavior with a TRANSIT capture or an earlier edition. |
| HCR | [IEC 2024][iec24] §8.3.50 | Verify correlation with THS when the correction state changes. The draft encodes the correction with the specified one decimal place. |
| HSS | [IEC 2024][iec24] §8.3.57 | Confirm the measurement unit and range with the monitoring system documentation. The sentence definition does not specify a unit. |
| LR1 | [IEC 2024][iec24] §8.3.59 | Check identity fields and wire escapes in a transponder reply linked to LRF. |
| LR2 | [IEC 2024][iec24] §8.3.60 | Check T and N marker presence on equipment when course or speed is unavailable. The draft retains either transmitted marker when present. |
| LRF | [IEC 2024][iec24] §8.3.62 | Check alignment of requested functions with reply statuses using a complete exchange. |
| LRI | [IEC 2024][iec24] §8.3.63 | Check geographic and MMSI queries on a transponder. Response policy and sequence matching with LRF are message-level behavior. |
| NSR | [IEC 2024][iec24] §8.3.74 | Check mode and integrity codes and timing against the integrated navigation system that supplies the report. |
| OLN | [NMEA historical formats][legacy] p. 8 | Verify how a receiver represents an unavailable pair. The draft keeps three positional pair slots. |
| POS | [IEC 2024][iec24] §8.3.76 | Check equipment-specific transmission cadence and both the configuration and report flows, including the common reference point. |
| RRT | [IEC 2024][iec24] §8.3.85 | Check the ECDIS exchange for alternate routes, file-transfer errors and application rejection. The tests include the published empty monitored-route response layout. |
| SEL | [IEC 2024][iec24] §8.3.89 | Confirm the meaning of a null sensor SFI. Note 2 of the consulted copy uses alert terminology. |
| SLM | [IEC 2024][iec24] §8.3.91 | Check equipment-provided submode text and the location description required for code O. |
| SM1 | [IEC 2024][iec24] §8.3.92 | Verify link to SMB on a receiver and cover the all-ships address as well as NAVAREA/METAREA. |
| SM2 | [IEC 2024][iec24] §8.3.93 | Verify link to SMB. The GMDSS and SafetyNET references govern interpretation of coastal area and subject codes. |
| SM4 | [IEC 2024][iec24] §8.3.95 | Verify link to SMB and incomplete address fields on a receiver. Whole-degree coordinates encode with zero minutes and fixed width. |
| TRF | [NMEA historical formats][legacy] p. 14 | Confirm ranges and null fields using a receiver capture, including how integral Doppler and iteration counts are written. |
| WAT | [IEC 2024][iec24] §8.3.123 and annex E | Confirm both installation-defined location codes and the section, detector and fault variants against equipment output. |

The historical SM3 draft follows [IEC 2024][iec24] §8.3.94. Its earlier fixture omitted the status field and used a longitude without the required zero-minute suffix. The current synthetic fixture uses the circular address from the clause.

ASD remains open. [IEC 2000][iec00], introduction note 1, records its removal and refers to HTC and HTD. An ASD field layout is still needed.

[iec24]: https://previewnorm.com/iec/IEC%2061162-1-2024%20PDF.pdf
[iec07]: https://law.resource.org/pub/us/cfr/ibr/inc/iec/iec.61162-1.2007.pdf
[iec00]: https://cdn.standards.iteh.ai/samples/9743/629ff5de76d84273b12d1b1dbb7525e6/IEC-61162-1-2000.pdf
[legacy]: https://larsi.org/electronics/GPS/download/NMEAobsolete.pdf
