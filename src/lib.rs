//! The `ortools-cp-sat` crate provides an interface to [Google CP
//! SAT](https://developers.google.com/optimization/cp/cp_solver).
//!
//! # OR-Tools installation
//!
//! Building `ortools-cp-sat` requires a C++20 compiler, Rust `1.101.0` or
//! newer (MSRV), and Google OR-Tools (`9.11`–`9.15`, defaulting to `9.15`).
//!
//! SDK resolution precedence:
//! 1. `ORTOOLS_PREFIX` — path to an extracted OR-Tools C++ prefix containing
//!    `include/` and `lib/` (always takes precedence; fails fast if invalid).
//! 2. Opt-in `download-ortools` Cargo feature (macOS `arm64`) — automatically
//!    downloads, SHA-256-verifies, caches, and links a prebuilt release.
//! 3. Default `/opt/ortools` prefix.
//!
//! ## Build-time environment variables
//!
//! - `ORTOOLS_PREFIX`: Pre-installed OR-Tools C++ SDK directory.
//! - `ORTOOLS_VERSION`: Cataloged version for `download-ortools` (`9.11`–`9.15`).
//! - `ORTOOLS_CACHE_DIR`: Override cache directory for `download-ortools`.
//! - `ORTOOLS_ARCHIVE_URL`: Custom OR-Tools release archive URL.
//! - `ORTOOLS_ARCHIVE_SHA256`: Expected SHA-256 hex digest for the archive.
//! - `ORTOOLS_ARCHIVE_STRIP_PREFIX`: Optional top-level archive prefix to strip.
//! - `ORTOOLS_CP_MODEL_PROTO`: Override path to `cp_model.proto` (must pair with `ORTOOLS_SAT_PARAMETERS_PROTO`).
//! - `ORTOOLS_SAT_PARAMETERS_PROTO`: Override path to `sat_parameters.proto` (must pair with `ORTOOLS_CP_MODEL_PROTO`).
//! - `PROTOC`: Explicit path to the `protoc` compiler binary.
//! - `BAZEL_SKIP_CPP`: When truthy, skip C++ compilation/linking (used by Bazel).
//! - `DOCS_RS`: When truthy (without `BAZEL_SKIP_CPP` or `ORTOOLS_*_PROTO`), copy the checked-in `src/docs_rs/operations_research.sat.rs.inc` snapshot without invoking `protoc` or linking C++.
//!
//! ## Runtime library path (downstream consumers)
//!
//! Cargo does **not** propagate `cargo::rustc-link-arg=-Wl,-rpath,...` emitted
//! by library build scripts to downstream consumer binaries. Binaries depending
//! on `ortools-cp-sat` must either set `DYLD_LIBRARY_PATH` (macOS) /
//! `LD_LIBRARY_PATH` (Linux) to `<ortools_prefix>/lib` at runtime, or pass
//! `-Wl,-rpath,<ortools_prefix>/lib` when linking the final executable.
//!
//! # Brief overview
//!
//! The [builder::CpModelBuilder] provides an easy interface to
//! construct your problem. You can then solve and access to the
//! solver response easily. Here you can find the translation of the
//! first tutorial in the official documentation of CP SAT:
//!
//! ```
//! # #![allow(clippy::needless_doctest_main)]
//! use ortools_cp_sat::builder::CpModelBuilder;
//! use ortools_cp_sat::proto::CpSolverStatus;
//!
//! fn main() {
//!     let mut model = CpModelBuilder::default();
//!
//!     let x = model.new_int_var_with_name([(0, 2)], "x");
//!     let y = model.new_int_var_with_name([(0, 2)], "y");
//!     let z = model.new_int_var_with_name([(0, 2)], "z");
//!
//!     model.add_ne(x, y);
//!
//!     let response = model.solve();
//!     println!(
//!         "{}",
//!         ortools_cp_sat::ffi::cp_solver_response_stats(&response, false)
//!     );
//!
//!     if response.status() == CpSolverStatus::Optimal {
//!         println!("x = {}", x.solution_value(&response));
//!         println!("y = {}", y.solution_value(&response));
//!         println!("z = {}", z.solution_value(&response));
//!     }
//! }
//! ```

#![deny(missing_docs, unsafe_code)]

/// Model builder for ergonomic and efficient model creation.
pub mod builder;

/// Export of the CP SAT protobufs
#[allow(missing_docs, clippy::all, rustdoc::all)]
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/operations_research.sat.rs"));
}

/// Interface with the CP SAT functions.
pub mod ffi;

pub use prost;
