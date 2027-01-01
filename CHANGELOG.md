# Changelog

All notable changes to `ortools-cp-sat` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2027-01-01

### Added
- Initial release of `ortools-cp-sat`, derived from [`KardinalAI/cp_sat`](https://github.com/KardinalAI/cp_sat) under the Apache License, Version 2.0 (see `NOTICE`).
- Safe, ergonomic `CpModelBuilder` API (`Clone`, `Default`, `Debug`) with `BoolVar`, `IntVar`, `IntervalVar`, `Constraint`, and `LinearExpr` handles, solution hints (`add_hint`, `clear_hints`), assumptions and UNSAT core extraction (`add_assumption`, `add_assumptions`, `clear_assumptions`, `sufficient_assumptions`), half-reification (`only_enforce_if`), and scheduling constraints (`new_interval_var`, `new_fixed_size_interval_var`, `new_optional_interval_var`, `new_optional_fixed_size_interval_var`, `add_no_overlap`).
- Memory- and panic-safe `cxx` C++20 FFI bridge (`src/ffi.rs`, `src/cp-sat-wrapper.{h,cc}`) with `INT_MAX` overflow checks, exception capture, `catch_unwind` across observer callbacks and logging, static `Send + Sync + Unpin` assertions, explicit `has_params` handling, and `NDEBUG` ABI parity for prebuilt Release OR-Tools SDKs.
- Modular `build_script/` with `ORTOOLS_PREFIX` resolution, opt-in `download-ortools` feature (macOS `arm64`, SHA-256 verification, file-locked cache), atomic `ORTOOLS_*_PROTO` overrides, structured `cargo::` diagnostics, and `links = "ortools"`.
- `protoc`-free `docs.rs` builds using a checked-in protobuf snapshot (`src/docs_rs/operations_research.sat.rs.inc`) verified in CI against freshly generated `operations_research.sat.rs`.
- Four standalone Cargo examples (`interval_sample`, `nurse_scheduling`, `nurse_scheduling_with_requests`, `shift_scheduling`).
- Bazel 9 + Cargo coexistence (`BUILD`, `MODULE.bazel`, synced lockfiles), OpenSpec specifications (`openspec/specs/build-script/`), and GitHub Actions CI/CD workflows (`.github/workflows/{ci,release,openspec}.yml`).
- Integration test suite covering builder APIs, assumptions/enforcement, boolean constraints, FFI safety, SAT parameters, and tutorial models.

### Fixed
- Fixed inverted status check in `builder::print_solver_stats` so `objective` and `best_bound` are printed for `Optimal` and `Feasible` responses (and `NA` for `Infeasible` or when `has_objective` is `false`), rewritten using `std::fmt::Write`.
- Fixed rustdoc links, typos, doctest assertions, unused hidden imports, and missing examples across `src/builder.rs`, `src/ffi.rs`, and `src/lib.rs`.
