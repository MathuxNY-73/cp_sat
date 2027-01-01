# Google CP-SAT solver Rust bindings [![](https://img.shields.io/crates/v/ortools-cp-sat.svg)](https://crates.io/crates/ortools-cp-sat) [![](https://docs.rs/ortools-cp-sat/badge.svg)](https://docs.rs/ortools-cp-sat)

Rust bindings to the Google OR-Tools CP-SAT constraint programming solver.

Building `ortools-cp-sat` requires a C++20 compiler and Google OR-Tools (`9.11`–`9.15`, defaulting to `9.15`).

## Building with Cargo

### Option 1: Automatic OR-Tools download (opt-in feature, macOS `arm64`)

Enable the `download-ortools` feature to let `build.rs` automatically download, SHA-256-verify, cache, and link a prebuilt OR-Tools release (along with its bundled `protoc` and matching `.proto` definitions):

```zsh
cargo build --features download-ortools
cargo test --features download-ortools
```

Optional environment variables when `download-ortools` is enabled:
- `ORTOOLS_VERSION`: Select a cataloged release (`9.11`, `9.12`, `9.13`, `9.14`, or `9.15`; defaults to `9.15`).
- `ORTOOLS_CACHE_DIR`: Override the cache directory (defaults to `~/Library/Caches/ortools-cp-sat/ortools` on macOS).
- `ORTOOLS_ARCHIVE_URL` & `ORTOOLS_ARCHIVE_SHA256` (plus optional `ORTOOLS_ARCHIVE_STRIP_PREFIX`): Override the prebuilt archive URL and expected SHA-256 digest.

### Option 2: Pre-installed OR-Tools (`ORTOOLS_PREFIX`)

Point `ORTOOLS_PREFIX` to an extracted OR-Tools C++ release archive (or installation prefix containing `include/` and `lib/`). When `ORTOOLS_PREFIX` is set, it always takes precedence over `download-ortools` (no network calls are made):

```zsh
ORTOOLS_PREFIX="/path/to/or-tools" cargo build
ORTOOLS_PREFIX="/path/to/or-tools" cargo test
```

If `ORTOOLS_PREFIX` is not set and `download-ortools` is not enabled, `build.rs` defaults to `/opt/ortools`.

## Building with Bazel (macOS `arm64`)

The repository supports [Bazel](https://bazel.build) (pinned via `bazelisk` in `.bazelversion`) and automatically downloads OR-Tools `9.15` hermetically:

```zsh
bazelisk build //...
bazelisk test //...
```

To run the Cargo examples (e.g., with `download-ortools` or `ORTOOLS_PREFIX`):

```zsh
cargo run --example interval_sample --features download-ortools
cargo run --example nurse_scheduling --features download-ortools
cargo run --example nurse_scheduling_with_requests --features download-ortools
cargo run --example shift_scheduling --features download-ortools
```

To switch the OR-Tools version under Bazel (`9.11`–`9.15`), adjust `ortools.configure(version = "9.15")` in `MODULE.bazel`.
