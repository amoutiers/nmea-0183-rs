# Changelog

All notable changes to nmea-0183-rs are documented here.

## [0.10.0] - 2027-01-01

### Added

- SM1 carries SafetyNET headers addressed to all ships or to a NAVAREA/METAREA.
- SM2 carries SafetyNET coastal warning headers, with the coastal area and subject letters.
- SM3 carries SafetyNET headers for a circular area, given by its centre and its radius in nautical miles.
- SM4 carries SafetyNET headers for a rectangular area, given by its southwest corner and its extents in degrees.
- GBS reads and writes the system and signal identifiers added by NMEA 4.10. With both absent, encoding retains the eight-field layout.
- AIR reads and writes the interrogation channel and the three response slots. With all four absent, encoding retains the eight-field layout.

NMEA sentence coverage increases from 145 to 149 formatters.

### Changed

These changes break the public API:

- `Acn`, `Alf`, `Arc` and `AlcEntry` store `instance` as `Option<u32>`: alert instances go up to 999999.
- `Gsa::prns` is `[Option<u32>; 12]`, so that extended Galileo and BeiDou identifiers are kept.
- `Gmp::northing` and `Gmp::easting` are `Option<f64>`: `f32` lost up to half a metre on UTM coordinates.
- `Abm::mmsi` is `Option<String>`, which keeps leading zeros and ten-digit values.
- `TlbTarget::number` is `Option<u16>` and accepts decimal notation such as `2.0`.
- `Gbs` has two new fields, `system_id` and `signal_id`, and `Air` has four, `channel` and the response slots. Exhaustive literals need them or `..Default::default()`.
- `StaticDataReport::PartB` and `ClassBStaticPartB` have a new field, `mothership_mmsi`.
- TTD is encoded with a real talker, such as `RA`. The `**` talker is now rejected: it is a placeholder in manuals, not an address.

### Fixed

- TTD sentences from any talker are decoded as `NmeaSentence::Ttd` instead of `Unknown`.
- AIS Type 5 messages of 420 or 422 bits are decoded: many transmitters send them instead of the standard 424 bits.
- AIS Type 1, 2 and 3 messages of 163 bits are decoded, without their communication state.
- AIS Type 24 part B from an auxiliary craft (MMSI starting with 98) gives the MMSI of its mother ship instead of false dimensions.
- A course between 359.95 and 360 degrees is encoded as 0 in AIS messages instead of being rejected.
- Ashtech `$PASHR` sentences other than attitude, such as `$PASHR,POS`, are returned as `Unknown` instead of an attitude with wrong values.
- TXT can be encoded again when its text contains commas.
- `decimal_to_ddmm` carries minutes that round to 60 into the degrees, instead of returning a value the encoder rejects.
- Fixed-width fields are padded with zeros when encoding ALC, GGA, GMP, GNS, GSA, GSV, HRM, TLL, TTM, TXT, VSD and ZDA.
- The documented codes of ACN, ALA, ALF, ARC, DOR, DSE, FIR and PHTRO now match the values found on the wire.

## [0.9.16] - 2026-12-31

### Added

- NRM reads and writes NAVTEX receiver masks, preserving both hexadecimal masks.
- NRX carries received maritime safety information fragments and their reception metadata.
- SMB carries SafetyNET message body fragments and preserves wire escapes.
- SMV carries SafetyNET distress relay details, including vessel identification, position and status.

NMEA sentence coverage increases from 141 to 145 formatters.

## [0.9.15] - 2026-12-28

### Added

- LR3 (AIS long-range reply sentence 3) carries the destination, ETA, draught, ship and cargo details, and number of people on board.
- MLA (GLONASS almanac data) preserves orbital parameters and time corrections as hexadecimal fields.
- TRL (AIS transmitter non-functioning log) records when the transmitter switched off and back on, along with a reason code.
- TUT (Transmission of multi-language text) preserves the fragment numbers, translation code and hexadecimal text for reassembly by the caller.

### Changed

- GFA reads and writes the optional GIR support flag, GIR sequence number and 3D protection level. With all three absent, encoding retains the nine-field layout. Existing exhaustive `Gfa` literals need the new fields or `..Default::default()`.

NMEA sentence coverage increases from 137 to 141 formatters.

## [0.9.14] - 2026-12-27

### Added

- GXA (TRANSIT position) carries the time and position of a fix at a waypoint and its satellite number.
- HCR (Heading correction report) carries the true heading, mode, correction state and signed correction.
- HSS (Hull stress surveillance) carries a measurement point, measured value and validity flag.
- LCD (Loran-C signal data) carries signal-to-noise and envelope-to-cycle measurements for the master and five secondary stations.

NMEA sentence coverage increases from 133 to 137 formatters.

## [0.9.13] - 2026-12-24

### Added

- LR1 (AIS long-range reply 1) carries the vessel identity and interrogation sequence.
- LR2 (AIS long-range reply 2) carries the timestamp, position, course and speed.
- LRF (AIS long-range function) carries requested functions and their corresponding reply status codes.
- LRI (AIS long-range interrogation) carries a destination MMSI or a geographic query rectangle.

NMEA sentence coverage increases from 129 to 133 formatters.

## [0.9.12] - 2026-12-20

### Added

- ETL (Engine telegraph operation status) carries orders and answer-backs with the telegraph positions, operating location and engine number.
- GDC (GNSS differential correction) carries a satellite's correction, epoch, signal identifier and response sequence fields.
- GEN (Generic binary information) carries indexed hexadecimal words and preserves null word positions.
- GLC (Loran-C position) carries the chain identifier, master arrival time and secondary-station time differences.
- Add `NmeaFrameRef`, `parse_frame_into`, and `encode_frame_into` for processing frames with reusable buffers, including `parse_frame_strict_into` and `encode_frame_strict_into` for strict validation.
- Add `NmeaSentence::parse_ref` and `AisParser::decode_ref` for borrowed frames, plus `NmeaSentence::to_sentence_into` and `to_sentence_strict_into` for encoding into a reusable string.

### Changed

- Write typed NMEA sentences directly to the output buffer without building an intermediate list of fields.
- Speed up dispatch for standard NMEA sentences by matching their three-byte formatter codes as integers.
- Reduce temporary allocations in AIS decoding with a packed bit buffer and borrow single-fragment payloads from the input.

NMEA sentence coverage increases from 125 to 129 formatters.

## [0.9.11] - 2026-12-13

### Added

- DCN (Decca position) carries chain identifiers, lines of position and fix uncertainty.
- DDC (Display dimming control) carries brightness, palette and preset settings, with support for the legacy four-field format.
- EPM (Long equipment property value) carries property-value fragments with their sequence fields for assembly by callers.
- EPV (Equipment property value) carries a configuration command or status report with its numeric property identifier.

NMEA sentence coverage increases from 121 to 125 formatters.

## [0.9.10] - 2026-12-06

### Added

- ACA (AIS channel assignment) carries AIS regional channel assignments and the sequence number linking them to ACS. Available through `nmea`, `ais`, and `aca`.
- AGL (Alert group list) carries functional alert group entries with source IDs and fragment numbers. Callers handle multipart assembly.
- AKD (Acknowledge detail alarm condition) carries the ALA alarm identifiers and optional information about the acknowledging device. AGL and AKD are available through `safety_alarms` and their individual features.
- CUR (Water current layer) carries the direction, speed and reference for a water current layer. Available through `environment` and `cur`.

NMEA sentence coverage increases from 117 to 121 formatters.

## [0.9.9] - 2026-11-29

### Added

- ABK (AIS addressed and binary broadcast acknowledgement) carries the target MMSI, radio channel, message and sequence identifiers, and acknowledgement code.
- ACS (AIS channel management information source) carries the linked assignment sequence, source MMSI, and UTC receipt date and time.
- AIR (AIS interrogation request) carries the MMSIs, requested message identifiers, and optional subsections for up to two stations.
- SSD (AIS ship static data) carries the ship name, call sign, dimensions, equipment status, and source identifier.
- All four support parsing and encoding through `NmeaSentence` and are available via `nmea`, `ais`, and their individual features.

NMEA sentence coverage: 113 → 117 types.

## [0.9.8] - 2026-11-26

### Added

- HTC (Heading/track control command) covers rudder, heading, and track commands. Legacy frames can omit the trailing status flag.
- HTD (Heading/track control data) reports the controller settings, steering limits, and vessel heading.
- PRC (Propulsion remote control status) reports lever position, RPM and pitch demand, and the engine or shaft identifier.
- TRC (Thruster control data) covers RPM, pitch, and azimuth demand, operating location, and sentence status.
- The four formatters are available through `steering` and their individual features `htc`, `htd`, `prc`, and `trc`.

### Fixed

- Compile the bounded test helper only when its callers are enabled, avoiding unused-code warnings in isolated feature tests.
- Remove the duplicate homepage URL from the manifest to avoid Cargo's redundant metadata warning.

NMEA sentence coverage: 109 → 113 types.

## [0.9.7] - 2026-11-12

### Added
- HRM (Heel angle, roll period and roll amplitude measurement device): heel, roll, peak hold, reset time, and alert threshold measurements. Available with `hrm` and `heading`.
- NAK (Negative acknowledgement): affected talker and formatter, identifier, reason code, and descriptive text. Available with `nak` and `safety_alarms`.
- ROR (Rudder order status): rudder orders and statuses, including center and bow rudder fields from IEC 61162-1:2024. Available with `ror` and `steering`.
- SPW (Security password sentence): protected formatter, identifier, password level, and password. Passwords are transmitted in plaintext. Available with `spw` and `communication`.

### Changed
- Include integration tests in the published crate so they can be run from the downloaded package.
- `parse_frame()` rejects non-ASCII data fields with the new `FrameError::NonAsciiData`, including Unicode trailing whitespace previously removed by trimming. Existing tag, checksum and address errors retain priority. Compatible ASCII parsing, literal `^HH` escapes, tag blocks and strict API diagnostics are unchanged.

NMEA sentence coverage: 105 → 109 types.

## [0.9.6] - 2026-10-31

### Added
- ALM (GPS almanac data): message counters, satellite PRN, GPS week, and hexadecimal almanac payloads preserved verbatim. Available with `alm` and `satellites`.
- FSI (Frequency set information): transmit and receive frequencies, operating mode, power level, and sentence status.
- MSK (MSK receiver interface): beacon frequency and bit rate, selection modes, MSS status interval, and optional channel and status.
- MSS (MSK receiver signal status): fractional signal strength and signal-to-noise ratio, beacon frequency and bit rate, and optional channel.
- FSI, MSK, and MSS are available individually and through `communication`. All four additions are enabled by `nmea`.

NMEA sentence coverage: 101 → 105 types.

## [0.9.5] - 2026-10-25

### Added
- STN (Multiple data ID): data identifier, preserved as text including leading zeros. Available with `stn` and the new `vessel_systems` category.
- XTR (Cross-track error, dead reckoning): cross-track error, steering direction, and distance unit.
- ZDL (Time and distance to variable point): time, distance in nautical miles, and point type.
- ZFO (UTC and time from origin waypoint): observation time, elapsed time, and origin waypoint identifier.
- XTR, ZDL, and ZFO are available individually and through `waypoints_routes`. All four additions are enabled by `nmea`.

NMEA sentence coverage: 97 → 101 types.

## [0.9.4] - 2026-10-17

### Added
- DSI (DSC transponder initiate): vessel MMSI, course and type, geographic area, command/data pairs, and expansion indicator.
- DSR (DSC transponder response): vessel MMSI, symbol/information pairs, and expansion indicator.
- HMR (Heading Monitor Receive): two sensor IDs, heading difference and limit, sensor statuses, headings, deviations, and magnetic variation.
- HMS (Heading Monitor Set): two sensor IDs and their maximum permitted heading difference.

NMEA sentence coverage: 93 → 97 types.

## [0.9.3] - 2026-10-09

### Added
- GFA (GNSS fix accuracy and integrity): UTC fix time, protection levels, error-ellipse and altitude statistics, selected accuracy, and integrity status.
- GMP (GNSS map projection fix data): UTC time, projection and zone, northing/easting, constellation mode, satellite count, HDOP, altitude, geoid separation, and DGPS age and station ID.
- TRD (Thruster response data): thruster identifier, RPM response and mode, pitch response and mode, and azimuth response.
- VER (Version): multipart equipment identity, manufacturer, serial number, model, software and hardware revisions, and sequence identifier.

NMEA sentence coverage: 89 → 93 types.

## [0.9.2] - 2026-10-03

### Added
- WNC (Distance, Waypoint to Waypoint): distances in nautical miles and kilometres between the origin and destination waypoints. Available with the `wnc` feature and through `waypoints_routes`.
- ZTG (UTC and Time to Destination Waypoint): observation time, predicted time to go, and the destination waypoint. Available with the `ztg` feature and through `waypoints_routes`.

NMEA sentence coverage: 87 → 89 types.

## [0.9.1] - 2026-09-24

### Added
- GRS (GNSS Range Residuals) sentence type: time, calculation mode, twelve satellite residuals, GNSS system identifier, and signal identifier.
- RMA (Recommended Minimum Specific LORAN-C Data) sentence type: status, position, LORAN-C time differences, speed, course, and magnetic variation.

NMEA sentence coverage: 85 → 87 types.

## [0.9.0] — 2026-09-21

### Added
- Added opt-in strict frame validation and encoding APIs while preserving the existing compatibility APIs.
- Added detailed `AisParser::decode()` outcomes with ignored, pending and message states, plus typed `AisDecodeError` diagnostics. `FragmentCollector::process()` reports reassembly errors.
- Added `NmeaFrame::to_sentence()` to retain frame addresses, fields, and tag data when re-encoding unknown sentences, with normalized checksums and CRLF.
- Added `Default` for NMEA and ABM/BBM sentence structs and their field groups, compatible/strict encoding on `NmeaSentence` and `AisSentence`, and strict encoding on ABM/BBM.

### Changed
- **Breaking:** `nmea` now enables only the 69 standard NMEA formatters. Enable the new `nmea_proprietary` feature for all 16 proprietary formatters. The former `positioning` and `speed` groups are replaced by category-aligned features documented in `SENTENCES.md`.
- **Breaking:** removed historical API adapters. `AisParser::decode()` returns `Result<AisDecodeOutcome, AisDecodeError>`; `FragmentCollector::process()` returns `Result<Option<AisPayload>, AisDecodeError>`. The `decode_detailed()` and `process_checked()` names are removed. Match explicit outcomes and errors instead of relying on a silent `Option` projection.
- Removed the unused `EncodeError::MissingFrameContext` variant.
- **Breaking:** NMEA and ABM/BBM sentence parsers return `Self` instead of `Option<Self>`. Remove outer `expect`, `?`, or `Some` matches; optional field values and lenient parsing are unchanged.
- **Breaking:** received position timestamps and `ClassAPosition`/`ClassBPosition` timestamps use `PositionTimestamp`, preserving wire states 60/61/62/63. Migrate `Some(n)` to `Exact(n)` and `None` to `NotAvailable`; calendar seconds in Types 4/11 are unchanged. Import the enum from `ais::messages`; the historical transmit-module reexport is removed.
- **Breaking:** `NmeaSentence::Unknown` and `AisSentence::Unknown` include owned `prefix`, `talker` and `tag_block` fields. They can encode without the original frame and ignore the supplied talker. Update manual constructors and exhaustive field patterns; see the README migration guide.
- NMEA encoding now rejects supplied NaN and infinite numeric values with `EncodeError::NonFiniteNumber` instead of silently emitting an empty field. Use `None` for absent values; coordinate errors remain `InvalidCoordinate`.
- `encode_frame()` now rejects combined addresses shorter than the frame parser accepts (three bytes, or four for proprietary addresses) with `EncodeError::InvalidAddressLength`. These are behavioral changes without changes to existing signatures.
- Renamed the crate from `nmea-kit` to `nmea-0183-rs`; Rust imports now use `nmea_0183_rs`.
- `Vsd.persons` is now `Option<u16>` so valid counts through 8191 are preserved. This is a source-breaking API change: callers with existing `Option<u8>` values can migrate with `.map(u16::from)`.
- Multi-character indicator fields, including ABM/BBM channels, now decode to `None` instead of using only their first character.

### Fixed
- Align complete AIS Types 12/14/21 messages to byte boundaries before armoring. Variable-length text payloads and checksums may change; public method signatures are unchanged.
- Preserve empty waypoint positions and all following identifiers when parsing RTE routes.
- Reject multi-character DSC and XDR indicators instead of truncating them, while retaining the existing tolerance for surrounding spaces in DSC indicators.
- Correct AIS course units, aid-to-navigation codes, Class B descriptions, safety-message fragmentation, and GSA/GSV indicator parsing documentation.
- Strict frame validation rejects invalid tag-block characters with `ComplianceError::InvalidTagBlockCharacter`, matching frame re-encoding.
- Reject duplicate AIS fragments with a conflicting fragment total and discard only the affected assembly.
- Reject non-alphanumeric address characters during encoding to prevent NMEA sentence injection through `talker` or `sentence_type`; preserve the `!**TTD` address.
- Keep interleaved AIS VDM and VDO fragment assemblies separate, reject reserved AIS course values, preserve partial ALC/DSE/TLB groups, and format Kenwood coordinates through the common NMEA coordinate writers.
- Reject DDMM coordinates with invalid degree or minute components during encoding.

## [0.8.7] — 2026-09-20

### Added
- PKLSH (Kenwood Short Position Report, long format) sentence type — position, UTC time, validity, FleetSync fleet, and unit identifiers.
- PKNDS (Kenwood GPS Data, normal format) sentence type — time, validity, position, speed, course, date, variation, unit identifier, status, and extension.

NMEA sentence coverage: 78 → 80 types.

## [0.8.6] — 2026-09-15

### Added
- PKLDS (Kenwood GPS Data, long format) sentence type — time, validity, position, speed, course, date, variation, FleetSync identifiers, status, and extension.
- PKLID (Kenwood Unit Identification, long format) sentence type — protocol version, FleetSync identifiers, status, and extension.

NMEA sentence coverage: 76 → 78 types.

## [0.8.5] — 2026-09-12

### Added
- PCDIN (SeaSmart.Net NMEA 2000 Protocol) sentence type — PGN, timestamp, source address, and raw data payload.
- PRDID (Vessel Pitch, Roll and Heading) sentence type — pitch, roll, and true heading.

NMEA sentence coverage: 74 → 76 types.

## [0.8.4] — 2026-09-08

### Added
- PGRMT (Garmin Sensor Status) sentence type — product information, sensor checks, temperature, and configuration status.
- PHTRO (Vessel Pitch and Roll) sentence type — pitch, bow direction, roll, and port direction.
- TLB (Target Label) sentence type — variable target number and label pairs.
- TTD (Tracked Target Data) sentence type — encapsulated multi-fragment target payloads and fill bits.

### Changed
- TTD now uses the `!**TTD` encapsulation format and participates in typed NMEA dispatch.

NMEA sentence coverage: 70 → 74 types.

## [0.8.3] — 2026-08-31

### Added
- EVE (General Event Message) sentence type — event time, tag code, and message text.
- FIR (Fire Detection) sentence type — fire type, time, system and detector identifiers, condition, acknowledgement state, and message text.

NMEA sentence coverage: 68 → 70 types.

## [0.8.2] — 2026-08-19

### Added
- DSC (Digital Selective Calling) sentence type — format, address, category, command, position, MMSI, distress, acknowledgement, and expansion fields.
- DSE (DSC Extended) sentence type — sentence sequence, acknowledgement, MMSI, and variable code/data pairs.

NMEA sentence coverage: 66 → 68 types.

## [0.8.1] — 2026-08-15

### Added
- AIS transponder-message encoding for `!AIVDM` and `!AIVDO`: Types 1/2/3, 5, 18, and 24. The encoder validates bit-field values and AIS text, adds the checksum, and fragments payloads at 60 armor characters.
- AIS transponder-message encoding for Types 4, 9, 11, 12, 14, 19, 21, and 27, including Type 12/14 safety-text fragmentation and explicit manual, dead-reckoning, and inoperative position-timestamp states.
- Typed AIS decoding for Types 10, 16, 17, 20, 22, 23, 25, and 26. Existing decoders now preserve the non-reserved protocol metadata that was previously discarded.
- ALF (Alert) sentence type — alert fragments, message identifier, category, priority, state, alert metadata, and text.
- DOR (Door Status Detection) sentence type — door type, identifiers, status, switch setting, and message text.

NMEA sentence coverage: 64 → 66 types.

## [0.8.0] — 2026-07-27

### Changed (breaking)
- `encode_frame()` now returns `Result<String, EncodeError>` and validates the prefix, the address (ASCII, non-empty type), and every field (no `,`, `*`, `\r`, `\n`, non-ASCII)
- `NmeaEncodable::to_sentence()` and `encode()` now return `Result<_, EncodeError>`; same for XDR `to_sentences()`, AIS ABM/BBM, and NMEA VSD
- Invalid coordinate magnitudes (NaN, infinite, negative) now produce an explicit `EncodeError::InvalidCoordinate` instead of malformed wire output. This also removes a debug-build panic in `FieldWriter`
- The IEC 61162-450 tag block checksum is now validated when present; invalid checksums are rejected (`FrameError::BadTagChecksum`), and `NmeaFrame::tag_block` no longer includes the `*hh` suffix
- AIS reserved values now decode to `None`: Type 9 timestamp 61-63, Types 4/11 hour 25-31, minute 61-63, second 61-63, month 13-15, and heading 360-510 (Types 1/2/3/18/19)
- `Vsd` moved from `nmea_kit::ais::sentences::Vsd` to `nmea_kit::nmea::sentences::Vsd`
- `AisSentence::Vsd` was removed; dispatch `$--VSD` with `NmeaSentence::parse()` and match `NmeaSentence::Vsd`
- Feature `vsd` is now an NMEA feature; the `ais` umbrella feature enables ABM/BBM application sentences plus AIS VDM/VDO decoding

### Fixed
- Single-fragment AIS frames now enforce the 256-character payload limit (DoS hardening)
- Field-less proprietary (`$PABC*10`) and talkerless (`$RMC*5C`) frames are no longer rejected as `TooShort`
- A tag block without a following sentence now returns `TooShort` instead of `Empty`
- XDR rejects `NaN`/`inf` values like every other sentence type
- Proprietary dispatch no longer triggers on hand-built frames with a non-empty talker
- `AisPayload::channel` is `'A'`/`'B'` as documented when the numeric channel syntax (`1`/`2`) is used
- NMEA and AIS application dispatchers reject frames with the wrong wire prefix

### Documentation
- README feature examples now target `nmea-kit` 0.8.
- Proprietary-sentence contribution and release instructions match `NmeaEncodable`.

### Migration
- `let s = x.to_sentence("GP");` → `let s = x.to_sentence("GP")?;` (or `.expect("...")`)
- `encode_frame(...)` → `encode_frame(...)?`
- If you parse `frame.tag_block` yourself, the `*hh` checksum suffix is no longer present

## [0.7.6] — 2026-07-26

### Added
- ALA (System Faults and Alarms) sentence type — alarm source, condition, acknowledgement state, and message
- ALC (Cyclic Alert List) sentence type — fragment metadata and alert entries

NMEA sentence coverage: 61 → 63 types.

## [0.7.5] — 2026-07-25

### Added
- ALR (Set Alarm State) sentence type — alarm time, identifier, condition, acknowledgement state, and description
- ARC (Alert Response Command) sentence type — alert time, manufacturer, identifier, instance, and refused command

NMEA sentence coverage: 59 → 61 types.

## [0.7.4] — 2026-07-12

### Added
- ABM (AIS Addressed Binary Message) sentence type — fragment metadata, destination MMSI, channel, VDL message number, payload, and fill bits
- BBM (AIS Broadcast Binary Message) sentence type — fragment metadata, channel, VDL message number, payload, and fill bits
- VSD (AIS Voyage Static Data) sentence type — ship type, draught, persons on board, destination, ETA, navigation status, and regional field

### Changed
- CI now checks every feature independently without default features.

### Fixed
- AIS armor extractors now return `None` for overflowing offsets instead of panicking.
- AIS armor decoding rejects invalid fill-bit counts.
- AIS fragment reassembly rejects invalid channels instead of combining them with channel A fragments.
- Fixed the README link to AIS message type coverage.

Sentence coverage: 59 NMEA sentence types + 3 AIS application-layer sentences.

## [0.7.3] — 2026-06-27

### Added
- ACN (Alert Command) sentence type — alert time, manufacturer, identifier, instance, command, and state

### Fixed
- Single-feature unit test runs no longer require unrelated RMC or PSKPDPT features.

NMEA sentence coverage: 58 → 59 types.

## [0.7.2] — 2026-06-20

### Added
- HSC (Heading Steering Command) sentence type — commanded heading true and magnetic, with optional status
- OSD (Own Ship Data) sentence type — heading, course, speed, set and drift with reference indicators

NMEA sentence coverage: 56 → 58 types.

## [0.7.1] — 2026-06-13

### Added
- MTA (Mean Temperature of Air) sentence type — air temperature with unit indicator
- VPW (Speed Measured Parallel to Wind) sentence type — speed parallel to wind (VMG to wind), in knots and m/s

NMEA sentence coverage: 54 → 56 types.

## [0.7.0] - 2026-06-01

### Breaking
- `FieldReader` / `FieldWriter` are no longer part of the public API (now `pub(crate)`) — they were unintended glob-re-export leakage.
- `FrameError` has a new variant `NonAsciiAddress` — exhaustive matches on `FrameError` must be updated.
- `Gsv.signal_id`: `Option<u8>` → `Option<char>` (hex signal IDs were silently dropped).
- `Rmc`: new field `nav_status: Option<char>` (NMEA 4.1).
- `Gsa`: new field `system_id: Option<char>` (NMEA 4.11).
- `Rmb.dest_lat`/`dest_lon`, `Bwc.lat`/`lon`, `Bwr.lat`/`lon`, `Bec.lat`/`lon`: `Option<f32>` → `Option<f64>` (coordinate precision).
- `NmeaEncodable`: removed `PROPRIETARY_ID` and `to_proprietary_sentence()`; added `const PROPRIETARY: bool`. Proprietary types now set `SENTENCE_TYPE` to the full address. Migrate `x.to_proprietary_sentence()` → `x.to_sentence("")`.
- `Pskpdpt.range_scale`: `Option<u32>` → `Option<f32>` (fractional range scales were silently dropped).

### Fixed
- `parse_frame` no longer panics on a non-ASCII address; returns `FrameError::NonAsciiAddress`.
- `parse_frame` now rejects malformed checksums (wrong length, non-hex characters); lowercase hex checksums (e.g. `*0e`) remain valid.
- `FieldReader`: `"NaN"` / `"inf"` / `"-inf"` float fields now yield `None` instead of `Some(NaN)` / `Some(inf)`.
- `FieldWriter`: non-finite float values emit an empty field (not `"NaN"`); `-0.0` normalizes to `"0"`.
- AIS Type 27 latitude/longitude were scaled by 10 instead of 600 (1/10 minute) — positions were corrupted/dropped.
- AIS Type 24 Part B `callsign` and `ship_type` were read at the wrong bit offsets (garbage output).
- AIS Type 9 `dte`/`assigned`/`raim` flags were read at the wrong bit offsets.
- AIS 6-bit armor gap characters (`0x58`–`0x5F`) are now rejected; `extract_i32` no longer overflows at `len == 32`.
- AIS fragment reassembly: concurrent multi-part messages on channels A and B with the same sequence ID no longer collide; duplicate continuation fragments are now silently ignored instead of discarding the in-progress assembly.
- AIS payloads with an out-of-range `fill_bits` value (> 5) are now rejected instead of being coerced to 0.
- AIS AtoN and safety-message names now preserve leading spaces; only trailing 6-bit padding (`@`) is stripped.
- GSV hex signal IDs and the RMC/GSA NMEA 4.x trailing fields were silently dropped on parse and lost on re-encode.
- `TXT` sentences whose free-text payload contains commas are now fully preserved on parse.
- Position sentences now encode coordinates with zero-padded degrees (`00454.5784`, not `454.5784`).
- Coordinate encoder now always emits a decimal point for whole-number values (`0.0` → `"0000.0"`, not `"0000"`), fixing compatibility with strict NMEA parsers.
- GSV `has_signal_id` heuristic no longer fires on an empty trailing field produced by a stray trailing comma.
- Removed the last panic-family macro (`unreachable!`) from library code.

### Changed
- `unsafe_code` is now `forbid` at the crate level; `panic!` / `expect` / `todo!` / `unreachable!` are denied in non-test builds. These invariants were already respected; they are now enforced by the compiler.

### Note
- NMEA sentence coverage is **54** (51 standard + 3 proprietary). Earlier changelog running tallies under-counted by 2; this is the authoritative total.

## [0.6.2] — 2026-05-28

### Added
- BEC (Bearing and Distance to Waypoint, Dead Reckoning) sentence type — UTC time, lat/lon, true and magnetic bearing, distance in nautical miles, waypoint identifier
- RTE (Routes) sentence type — sentence count, sequence number, mode (complete/working), route name, variable-length list of waypoint identifiers

NMEA sentence coverage expanded from 50 to 52 types.

## [0.6.1] — 2026-05-20

### Added
- ACK (Acknowledge Alarm) sentence type — alert identifier
- HBT (Heartbeat Supervision) sentence type — repeat interval, equipment operation status, sequential message identifier

NMEA sentence coverage expanded from 48 to 50 types.

## [0.6.0] — 2026-05-12

### Added
- VWT (True Wind Speed and Angle) sentence type — true wind angle (port/starboard), speed in knots, m/s, and km/h
- WCV (Waypoint Closure Velocity) sentence type — closure velocity in knots, waypoint identifier, mode indicator

NMEA sentence coverage expanded from 46 to 48 types.

## [0.5.10] — 2026-05-07

### Added
- TLL (Target Latitude and Longitude) sentence type — target number, lat/lon in DDMM format, name, UTC time, status (lost/acquiring/tracking), reference target flag
- TTM (Tracked Target Message) sentence type — target number, range, bearing, speed, course, CPA distance/time, speed units, name, status, acquisition type

NMEA sentence coverage expanded from 44 to 46 types.

## [0.5.9] — 2026-05-05

### Added
- AAM (Waypoint Arrival Alarm) sentence type — arrival circle entered, perpendicular passed, circle radius + unit, waypoint ID
- BWW (Bearing, Waypoint to Waypoint) sentence type — true/magnetic bearings + origin/destination waypoint IDs

NMEA sentence coverage expanded from 42 to 44 types.

## [0.5.8] — 2026-05-03

### Added
- BOD (Bearing Origin to Destination) sentence type — true/magnetic bearings + origin/destination waypoint IDs
- RSD (Radar System Data) sentence type — VRM, bearing lines, cursor position, range scale and display rotation

NMEA sentence coverage expanded from 40 to 42 types.

## [0.5.7] — 2026-05-01

### Added
- WPL (Waypoint Location) sentence type — waypoint lat/lon + identifier
- BWR (Bearing & Distance to Waypoint — Rhumb Line) sentence type — rhumb-line counterpart to the existing great-circle BWC
- `FieldReader::u16` / `i16` / `i32` and matching `FieldWriter::u16` / `i16` / `i32` methods, removing the need to round-trip through `f32` or manual `String::parse` for sentences with these ranges.

### Changed
- Deduplicated the three identical `#[cfg(any(feature = "..."))]` blocks in `src/lib.rs` into a single `nmea_item!` declarative macro. Adding a new sentence now requires editing one feature list, not three.
- `NmeaEncodable::SENTENCE_TYPE` and `PROPRIETARY_ID` are now `&'static str` (previously `&str` with elided lifetime). All impl sites use string literals so no downstream changes are needed.

NMEA sentence coverage expanded from 38 to 40 types.

## [0.5.6] — 2026-04-23

### Added
- VWR (Relative Wind Speed and Angle) sentence type — wind angle, L/R indicator, speed in knots/m/s/km·h
- DTM (Datum Reference) sentence type — local datum code, subdivision, lat/lon/altitude offsets, reference datum

### Fixed
- Bad checksum in DTM pynmeagps fixture (`*4F` → `*6F`) — would have caused DTM integration tests to fail on first run after the sentence was wired in.

NMEA sentence coverage expanded from 36 to 38 types.

## [0.5.5] — 2026-04-19

### Added
- MDA (Meteorological Composite) sentence type — barometric pressure, air/water temperature, humidity, dew point, wind direction and speed
- BWC (Bearing & Distance to Waypoint, Great Circle) sentence type

NMEA sentence coverage expanded from 34 to 36 types.

### Fixed
- `rpm` and `vdr` features were missing from the three `any(...)` cfg gates in `src/lib.rs`, making standalone `--features rpm` or `--features vdr` builds fail to expose `NmeaSentence` and `NmeaEncodable`

## [0.5.4] — 2026-04-19

### Changed
- Maintenance republish of 0.5.3 with no source changes.

## [0.5.3] — 2026-04-18

### Added
- RPM (Revolutions) sentence type
- VDR (Set and Drift) sentence type

## [0.5.2] — 2026-04-15

### Added
- APB (Autopilot Sentence B) sentence type
- XTE (Cross-Track Error, Measured) sentence type

## [0.5.1] — 2026-04-13

### Added
- GSA (GPS DOP and Active Satellites) sentence type
- GSV (Satellites in View) sentence type

NMEA sentence coverage expanded from 30 to 32 types.

## [0.5.0] — 2026-04-12

### Added
- Proprietary sentence support — `parse_frame` now detects `$P...` addresses per NMEA 0183, setting `talker = ""` and `sentence_type` to the full address (e.g. `"PASHR"`, `"PSKPDPT"`). Standard and proprietary dispatch paths are separate, preventing collisions.
- `NmeaEncodable::PROPRIETARY_ID` constant and `to_proprietary_sentence()` method
- Two-path `nmea_sentences!` macro (`standard:` / `proprietary:` sections)
- PASHR — Roll, Pitch, Heading (Ashtech/Trimble proprietary)
- PGRME — Garmin Estimated Position Error (proprietary)
- PSKPDPT — Skipper Depth (proprietary)
- `FragmentCollector` payload size limits: `MAX_PAYLOAD_SIZE = 256` chars and `MAX_FRAGMENTS = 5`, grounded in ITU-R M.1371-5 (1152-bit / 5-slot TDMA ceiling)

### Fixed
- Removed `unwrap()` in RTE waypoint parsing loop (replaced with `while let`)

### Changed
- CONTRIBUTING.md documents proprietary sentence workflow

NMEA sentence coverage expanded from 27 to 30 types (27 standard + 3 proprietary).

## [0.4.0] — 2026-04-11

### Added
- AIS Type 6 — Addressed Binary Message
- AIS Type 7 / 13 — Binary / Safety Acknowledge
- AIS Type 8 — Binary Broadcast Message
- AIS Type 9 — Standard SAR Aircraft Position Report
- AIS Type 11 — UTC/Date Response
- AIS Type 12 — Addressed Safety-Related Message
- AIS Type 15 — Interrogation

AIS coverage expanded from 9 to 16 message types.

## [0.3.1] — 2026-04-11

### Added
- THS (True Heading and Status) sentence type
- TXT (Text Transmission) sentence type
- `ddmm_to_decimal` / `decimal_to_ddmm` coordinate conversion helpers
- CONTRIBUTING.md, CHANGELOG.md, `.githooks/pre-commit`

## [0.3.0] — 2026-04-10

### Added
- AIS message types 4 (Base Station Report) and 27 (Long Range / Satellite AIS)
- Shared bit-extraction helpers extracted to `ais/messages/utils.rs`
- AIS message type coverage added to SENTENCES.md and README.md

### Changed
- Tests reorganized into `tests/nmea/` and `tests/ais/` subdirectories

## [0.2.3] — 2026-04-09

### Added
- RSA (Rudder Sensor Angle) and VLW (Distance Traveled through Water) sentence types

### Changed
- Dispatch macro refactored; integration tests cleaned up

## [0.2.2] — 2026-04-09

### Fixed
- Review findings: doc corrections, test naming, minor API clean-up

## [0.2.1] — 2026-04-09

### Added
- MTW (Mean Temperature of Water) sentence type
- VBW (Dual Ground/Water Speed) sentence type

## [0.2.0] — 2026-04-09

### Changed
- Introduced `NmeaEncodable` trait with a `to_sentence()` default method — replaces the previous per-struct boilerplate

## [0.1.5] — 2026-04-08

### Added
- XDR (Transducer Measurement) sentence type with `to_sentences()` for multi-transducer payloads

## [0.1.4] — 2026-04-08

### Added
- DBK (Depth Below Keel) sentence type
- ZDA (Time & Date) sentence type

## [0.1.3] — 2026-04-08

### Fixed
- `lib.rs` feature gates, test naming conventions, Wire-format doc corrections

## [0.1.2] — 2026-04-07

### Added
- GBS (GPS Satellite Fault Detection) sentence type
- GST (GPS Pseudorange Noise Statistics) sentence type

## [0.1.1] — 2026-04-07

### Added
- ROT (Rate of Turn) sentence type
- RMB (Recommended Minimum Navigation Information) sentence type
- Revamped integration test structure

## [0.1.0] — 2026-04-07

### Added
- Initial release
- NMEA 0183 bidirectional parser/encoder: 18 sentence types (DBT, DBS, DPT, GGA, GLL, GNS, GST, HDG, HDM, HDT, MTW, MWD, MWV, RMC, VHW, VTG, VLW, ZDA)
- AIS decoder: Types 1/2/3 (Class A), 5 (Voyage), 14 (Safety Broadcast), 18 (Class B), 19 (Class B+), 21 (AtoN), 24 (Class B Static)
- Shared frame layer: `parse_frame` / `encode_frame`, IEC 61162-450 tag block support
- Zero external dependencies
- CI: tests, clippy, rustfmt, doc checks on stable + MSRV 1.85.0

[0.10.0]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.10.0
[0.9.16]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.16
[0.9.15]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.15
[0.9.14]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.14
[0.9.13]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.13
[0.9.12]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.12
[0.9.11]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.11
[0.9.10]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.10
[0.9.9]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.9
[0.9.8]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.8
[0.9.7]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.7
[0.9.6]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.6
[0.9.5]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.5
[0.9.4]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.4
[0.9.3]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.3
[0.9.2]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.2
[0.9.1]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.1
[0.9.0]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/v0.9.0
[0.8.7]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.7
[0.8.6]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.6
[0.8.5]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.5
[0.8.4]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.4
[0.8.3]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.3
[0.8.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.2
[0.8.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.1
[0.8.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.8.0
[0.7.6]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.6
[0.7.5]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.5
[0.7.4]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.4
[0.7.3]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.3
[0.7.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.2
[0.7.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.1
[0.7.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.7.0
[0.6.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.6.2
[0.6.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.6.1
[0.6.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.6.0
[0.5.10]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.10
[0.5.9]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.9
[0.5.8]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.8
[0.5.7]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.7
[0.5.6]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.6
[0.5.5]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.5
[0.5.4]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.4
[0.5.3]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.3
[0.5.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.2
[0.5.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.1
[0.5.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.5.0
[0.4.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.4.0
[0.3.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.3.1
[0.3.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.3.0
[0.2.3]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.2.3
[0.2.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.2.2
[0.2.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.2.1
[0.2.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.2.0
[0.1.5]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.5
[0.1.4]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.4
[0.1.3]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.3
[0.1.2]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.2
[0.1.1]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.1
[0.1.0]: https://github.com/amoutiers/nmea-kit/releases/tag/v0.1.0
