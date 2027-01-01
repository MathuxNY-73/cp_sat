# ortools-cp-sat

[![crates.io](https://img.shields.io/crates/v/ortools-cp-sat.svg)](https://crates.io/crates/ortools-cp-sat)
[![docs.rs](https://docs.rs/ortools-cp-sat/badge.svg)](https://docs.rs/ortools-cp-sat)
[![CI](https://github.com/MathuxNY-73/cp_sat/actions/workflows/ci.yml/badge.svg)](https://github.com/MathuxNY-73/cp_sat/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Idiomatic Rust bindings to the [Google OR-Tools CP-SAT](https://developers.google.com/optimization/cp/cp_solver) constraint programming solver, backed by a memory- and panic-safe [`cxx`](https://cxx.rs) C++20 bridge.

## Quick Start

Add `ortools-cp-sat` to your `Cargo.toml`:

```toml
[dependencies]
ortools-cp-sat = "0.1.0"
```

Solve a small constraint model:

```rust
use ortools_cp_sat::builder::CpModelBuilder;
use ortools_cp_sat::proto::CpSolverStatus;

fn main() {
    let mut model = CpModelBuilder::default();

    let x = model.new_int_var_with_name([(0, 2)], "x");
    let y = model.new_int_var_with_name([(0, 2)], "y");
    let z = model.new_int_var_with_name([(0, 2)], "z");
    model.add_ne(x, y);
    model.maximize([(1, x), (1, y), (1, z)]);

    let response = model.solve();
    assert_eq!(response.status(), CpSolverStatus::Optimal);
    println!("objective = {}", response.objective_value);
    println!("x = {}, y = {}, z = {}",
        x.solution_value(&response),
        y.solution_value(&response),
        z.solution_value(&response),
    );
}
```

## Requirements & Compatibility

- **Rust (MSRV):** `1.101.0` (pinned in `rust-toolchain.toml`).
- **C++ toolchain:** C++20 compiler (`clang++` on macOS, `g++` / `clang++` on Linux).
- **OR-Tools:** `9.11`–`9.15` (defaults to `9.15`).
- **Supported platforms:**
  - macOS `arm64` (manual `ORTOOLS_PREFIX`, opt-in `download-ortools`, and Bazel).
  - Linux `x86_64` (manual `ORTOOLS_PREFIX`; tested in CI on Ubuntu 24.04 with OR-Tools `9.15`).
  - Windows is not yet supported (`build_script` fails fast in C++ mode; `DOCS_RS=1` and `BAZEL_SKIP_CPP=1` still work).

## Building with Cargo

### Option 1: Automatic OR-Tools download (opt-in feature, macOS `arm64`)

Enable the `download-ortools` feature to let `build_script` automatically download, SHA-256-verify, cache, and link a prebuilt OR-Tools release (along with its bundled `protoc` and matching `.proto` definitions):

```zsh
cargo build --features download-ortools
cargo test --features download-ortools
```

### Option 2: Pre-installed OR-Tools (`ORTOOLS_PREFIX`)

Point `ORTOOLS_PREFIX` to an extracted OR-Tools C++ release archive (or installation prefix containing `include/` and `lib/`). When `ORTOOLS_PREFIX` is set, it always takes precedence over `download-ortools` (no network calls are made):

```zsh
ORTOOLS_PREFIX="/path/to/or-tools" cargo build
ORTOOLS_PREFIX="/path/to/or-tools" cargo test
```

If `ORTOOLS_PREFIX` is not set and `download-ortools` is not enabled, `build_script` defaults to `/opt/ortools`.

## Runtime Library Path (Downstream Consumers)

Cargo does **not** propagate `cargo::rustc-link-arg=-Wl,-rpath,...` emitted by a library dependency's build script to downstream consumer binaries. If your binary depends on `ortools-cp-sat`, make sure the dynamic loader can find OR-Tools' shared libraries (`libortools`, `libprotobuf`, Abseil, etc.) at runtime:

- **macOS:** run with `DYLD_LIBRARY_PATH="/path/to/or-tools/lib"` or link your final binary with `println!("cargo::rustc-link-arg=-Wl,-rpath,/path/to/or-tools/lib");` in its own `build.rs` (or `RUSTFLAGS="-C link-arg=-Wl,-rpath,/path/to/or-tools/lib"`).
- **Linux:** run with `LD_LIBRARY_PATH="/path/to/or-tools/lib"` or link your final binary with `-Wl,-rpath,/path/to/or-tools/lib`.

## Environment Variables

| Variable | Description |
|---|---|
| `ORTOOLS_PREFIX` | Path to a pre-installed OR-Tools C++ SDK containing `include/` and `lib/`. Supersedes `download-ortools` and fails fast if invalid. |
| `ORTOOLS_VERSION` | Cataloged OR-Tools release for `download-ortools` (`9.11`, `9.12`, `9.13`, `9.14`, or `9.15`; defaults to `9.15`). |
| `ORTOOLS_CACHE_DIR` | Overrides the `download-ortools` cache directory (defaults to `~/Library/Caches/ortools-cp-sat/ortools` on macOS). |
| `ORTOOLS_ARCHIVE_URL` | Overrides the archive URL when using `download-ortools`. |
| `ORTOOLS_ARCHIVE_SHA256` | Expected SHA-256 hex digest paired with `ORTOOLS_ARCHIVE_URL`. |
| `ORTOOLS_ARCHIVE_STRIP_PREFIX` | Optional top-level directory prefix to strip when extracting an overridden archive. |
| `ORTOOLS_CP_MODEL_PROTO` | Custom path to `cp_model.proto` (must be set together with `ORTOOLS_SAT_PARAMETERS_PROTO`). |
| `ORTOOLS_SAT_PARAMETERS_PROTO` | Custom path to `sat_parameters.proto` (must be set together with `ORTOOLS_CP_MODEL_PROTO`). |
| `PROTOC` | Explicit path to the `protoc` executable (overrides any bundled SDK `protoc`). |
| `BAZEL_SKIP_CPP` | Boolean flag (`0`/`false`/`no`/`off` are false; other non-empty values are true). Skips C++ compilation/linking for hermetic Bazel proto codegen. |
| `DOCS_RS` | Boolean flag. When truthy (with `BAZEL_SKIP_CPP` false and no `ORTOOLS_*_PROTO` overrides), copies the checked-in `src/docs_rs/operations_research.sat.rs.inc` snapshot without invoking `protoc` or linking C++. |

## Running Examples

```zsh
cargo run --example interval_sample --features download-ortools
cargo run --example nurse_scheduling --features download-ortools
cargo run --example nurse_scheduling_with_requests --features download-ortools
cargo run --example shift_scheduling --features download-ortools
```

## Building with Bazel (macOS `arm64`)

The repository supports [Bazel](https://bazel.build) (pinned via `bazelisk` in `.bazelversion`) and automatically downloads OR-Tools `9.15` hermetically:

```zsh
bazelisk build //...
bazelisk test //...
```

To switch the OR-Tools version under Bazel (`9.11`–`9.15`), adjust `ortools.configure(version = "9.15")` in `MODULE.bazel`.

## License & Attribution

Licensed under the [Apache License, Version 2.0](LICENSE).

See [`NOTICE`](NOTICE) for attribution details. This project includes software derived from [`KardinalAI/cp_sat`](https://github.com/KardinalAI/cp_sat) (Copyright 2021 KardinalAI / Guillaume Pinot and contributors).
