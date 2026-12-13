# Changelog

## [0.2.0] - 2026-12-13

### Changed
- Renamed the project and package from `TICore` to `TICore-DLL`.
- Changed the primary build artifact from a command-line executable to a Windows dynamic library (`cdylib`).
- Retained an `rlib` target for Rust consumers.

### Added
- Exported the stable C ABI functions `TICore_Run` and `TICore_GetVersion`.
- Added `include/TICore-DLL.h` with C declarations, mode/flag constants, and status-code documentation.
- Added UTF-16 command-line input and optional UTF-16 error reporting.
- Rewrote the README for DLL consumers and documented build, loading, and usage.

### Notes
- DLL operations require the host process to already be elevated; the former executable's automatic UAC relaunch behavior is intentionally not part of a DLL.
- Windows build and runtime validation are still required.
