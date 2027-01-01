# Releasing nmea-0183-rs

The publication workflow uses the CHANGELOG to generate GitHub release notes.

## Workflow

1. While developing, add bullets under `## [Unreleased]` in `CHANGELOG.md`.
2. Cutting a release:
   - Bump version in `Cargo.toml`.
   - Rename `[Unreleased]` → `[X.Y.Z] - YYYY-MM-DD` (date = day you actually publish, not when you wrote the bullets).
   - Add the version link footnote at the bottom.
   - Commit and tag `vX.Y.Z`; ensure `main` and the tag point to the same release commit.
   - Push both together with `git push --atomic origin main vX.Y.Z`.
   - If rejected, resolve the cause before retrying the atomic push. Never push the tag separately.
   - Verify that remote `main` and the dereferenced tag both point to the release commit.
3. Publication is permanent. Do not run `cargo publish` locally.
   The tag validates its version and dated CHANGELOG section, then the workflow
   publishes to crates.io and creates the GitHub Release. Monitor the GitHub
   Actions workflow after pushing the tag. Recover manually only after
   inspecting whether publication or release creation already completed.

## CHANGELOG entry template

```markdown
## [Unreleased]

### Added
- <FOO> (<Full Sentence Name>) sentence type — <one-line field summary>

### Changed
- <Brief description of behavior change, with rationale if non-obvious>

### Fixed
- <Bug description> — <impact: what would break / who would notice>

### Removed
- <What was removed and why>

NMEA sentence coverage: <prev> → <new> types.   <!-- only if the count changed -->
```

Rules:
- Sections in fixed order: **Added, Changed, Fixed, Removed**. Omit empty sections.
- One bullet = one logical change. Don't bundle.
- For sentence additions: `<TLA> (<Full Name>) — <field summary>`. No field count unless the field-count form is used consistently in the same release.
- For fixes: state the **impact**, not just the symptom. "Bad checksum in DTM fixture" → say *what would have broken* if shipped.
- Avoid internal jargon. A user reading the CHANGELOG without the codebase open should understand each line.
- Convert relative dates to absolute (`YYYY-MM-DD`).

## GitHub release body

The release job in `.github/workflows/publish.yml` generates the body from
the dated CHANGELOG section. It removes the version heading, preserves the
`###` subsections and appends links to the full changelog and the crate version.
Edit the CHANGELOG before tagging to correct the release notes.

To preview the extracted section for an existing release, run

```sh
bash .github/scripts/release-notes.sh v0.9.14 0.9.14 CHANGELOG.md
```

## Version link footnote (bottom of CHANGELOG)

After cutting each release, add:

```markdown
[X.Y.Z]: https://github.com/amoutiers/nmea-0183-rs/releases/tag/vX.Y.Z
```

Newest version on top. Every released version must have a corresponding footnote.
