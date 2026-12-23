# Changelog

All notable changes to Mora Browser are documented here.

## Unreleased

### Added
- Initial Tauri 2 and Rust application scaffold.
- Minimal dark start-page UI with a restrained purple accent.
- Rust app-info command bridge and starter unit test.
- GitHub Actions workflow for Rust formatting, compile checks, Clippy, and tests.
- Debian 12 build and setup guide.
- Initial 256×256 PNG application icon at src-tauri/icons/icon.png for Tauri context generation.

### Fixed
- Added the default icon file required by tauri::generate_context!() after CI Run #4 failed because the file was missing.

### Notes
- CI verification of the icon fix is pending.
- No website renderer or real browsing functionality is included yet.
