#pragma once

#include <cstdint>

#include "rust/cxx.h"

// C++ entry points bridged to Rust via `#[cxx::bridge]` in `src/ffi.rs`.
//
// `cxx` validates these declarations at C++ compile time against the signatures
// generated in `ortools-cp-sat/src/ffi.rs.h`, and automatically wraps each function in a
// `try / catch (const std::exception&)` boundary so C++ exceptions translate into
// Rust `Result::Err(cxx::Exception)` values instead of unwinding across FFI.
namespace cp_sat_ffi {

// Forward-declared here because `ortools-cp-sat/src/ffi.rs.h` includes this header before
// emitting the complete `ObserverContext` definition with its `on_solution` method.
struct ObserverContext;

rust::Vec<std::uint8_t> cp_sat_solve(rust::Slice<const std::uint8_t> model_buf);

rust::Vec<std::uint8_t> cp_sat_solve_with_parameters(
    rust::Slice<const std::uint8_t> model_buf,
    rust::Slice<const std::uint8_t> params_buf);

rust::Vec<std::uint8_t> cp_sat_solve_with_parameters_and_observer(
    rust::Slice<const std::uint8_t> model_buf,
    bool has_params,
    rust::Slice<const std::uint8_t> params_buf,
    const ObserverContext& observer);

rust::String cp_sat_model_stats(rust::Slice<const std::uint8_t> model_buf);

rust::String cp_sat_solver_response_stats(
    rust::Slice<const std::uint8_t> response_buf,
    bool has_objective);

rust::String cp_sat_validate_model(rust::Slice<const std::uint8_t> model_buf);

bool cp_sat_solution_is_feasible(
    rust::Slice<const std::uint8_t> model_buf,
    rust::Slice<const std::int64_t> solution_buf);

}  // namespace cp_sat_ffi
