# Changelog

All notable changes to **prisM. Suite** are documented in this file.

## [v2027.1.1] - 2027-01-01

### Changed
- **Sharp Obsidian UI Redesign**: Overhauled `prism-app` (`theme.rs`, sidebar, apps grid, recent projects, what's new, and modals) with a crisp architectural carbon/obsidian neutral palette, sharp corners (`0px`–`2px` radius tokens), bolder typography hierarchy (`26px` page headers, `19px` card titles, monospace metadata/version tags), flush `3px` top accent bars on app cards, and a rectangular architectural toggle switch.
- Updated `triM.` capability chip from `FFmpeg 7` to `prisM-Engine`, updated `jaM.` chip to `Pure Rust DAW` / `Saf Rust DAW`, and listed all 5 apps in the About dialog ecosystem row.

### Fixed
- **Download Resilience (`prism-net`)**: Replaced the global 180-second total request timeout with `connect_timeout(20s)` and `read_timeout(60s)`, added automatic retry with HTTP `Range` resume (`206 Partial Content` + `200 OK` fallback, up to 3 attempts), and surfaced full error source chains for clearer diagnostics on slow or interrupted GitHub CDN transfers.

## [v2027.1.0] - 2027-01-01

### Added
- Completed `jaM.` music studio integration across `prism-app` (`app_icons`, vector icon motif, accent color, bilingual capability chips) and updated the embedded catalog test for all 5 applications.

### Security
- Enforced `SHA256SUMS` verification during launcher self-updates instead of discarding checksum mismatches.

### Fixed
- Fixed `app_icons` array length mismatch and removed unused `log` dependencies / `ACCENT_ROSE` constant so CI passes cleanly.

## [v2026.12.2] - 2026-12-19

### Fixed
- Updated `jaM.` `primary_binary_name` from `loopcraft` to `jam` to match `MOzcelik14/jaM` `v2026.12.1+` release archives.

### Changed
- Updated English and Turkish READMEs to include `jaM.` as the 5th application in the suite.

## [v2026.12.1] - 2026-12-19

### Added
- Added `jaM.` (lightweight native pattern-based music production studio, `GPL-3.0-only`) as the 5th application in the prisM. Suite catalog (`MOzcelik14/jaM`, `main`).
- Added `jaM.` app icon assets (`jam.svg`, `jam.png`, `jam.rgba`), Rose/Coral accent token (`ACCENT_ROSE`), CLI `jam` identifier, and English/Turkish localization entries.

## [v2026.12.0] - 2026-12-16

### Changed
- Updated 104 workspace dependencies in `Cargo.lock` to latest compatible versions (`hyper`, `hyper-rustls`, `http`, `flate2`, `chrono`, `env_logger`, `rustls`, `tokio`, etc.).
- Adopted December CalVer release (`2026.12.0`).

## [v2026.11.1] - 2026-12-06

### Security
- **Archive extraction hardening** (`prism-install`): Added decompression-bomb limits (`MAX_ARCHIVE_ENTRIES = 10,000`, `MAX_ENTRY_BYTES = 512 MiB`, `MAX_TOTAL_BYTES = 2 GiB`) using bounded reads (`std::io::Read::take`). Replaced `ZipFile::mangled_name()` with `enclosed_name()` to reject zip-slip paths explicitly, normalized `destination_dir` in tar symlink checks, and rejected tar hardlinks, FIFOs, and device nodes.
- **Desktop & process integration hardening** (`prism-install`): Switched macOS `.app` launcher wrapper generation to POSIX single-quoting and added XML escaping for `Info.plist`; sanitized newlines/control characters in Linux `.desktop` entries; rejected empty or control/quote/separator characters in `is_binary_running`.
- **Network & manifest hardening** (`prism-net`): Enabled `https_only(true)`, connect/request timeouts (`15s` / `180s`), and redirect limits (`10`) on `NetworkClient`; added explicit `https://` validation and download/manifest size caps (`2 GiB` / `16 MiB`).

### Added
- **Storage disk usage & cache cleanup**: Added total installed applications disk usage display and a **Clear Cache** (**Önbelleği Temizle**) button under *Settings > Storage* to prune old rollback versions (preserving active `current` installations) and clear cached release manifests.
- **Tests**: Added unit tests for zip-slip, decompression size limits, tar symlink/hardlink rejection, HTTPS URL validation, and CalVer (`2026.11.x`) SemVer ordering.

## [v2026.11.0] - 2026-11-25

### Changed
- Adopted CalVer (`2026.11.0`) versioning across the workspace.
