use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};

use cp_sat::builder::CpModelBuilder;
use cp_sat::ffi;
use cp_sat::proto::{CpModelProto, CpSolverResponse, CpSolverStatus, SatParameters};

/// Verifies that zero-length/default protobuf payloads and empty slices cross the
/// FFI boundary without triggering null-pointer slice UB.
#[test]
fn empty_and_default_protos_roundtrip_safely() {
    let empty_model = CpModelProto::default();
    assert!(ffi::validate_cp_model(&empty_model).is_empty());
    assert!(!ffi::cp_model_stats(&empty_model).is_empty());
    assert!(ffi::solution_is_feasible(&empty_model, &[]));

    let resp = ffi::solve(&empty_model);
    assert_eq!(resp.status(), CpSolverStatus::Optimal);
    assert!(!ffi::cp_solver_response_stats(&resp, false).is_empty());
    assert!(!ffi::cp_solver_response_stats(&CpSolverResponse::default(), true).is_empty());

    let default_params = SatParameters::default();
    let resp_with_params = ffi::solve_with_parameters(&empty_model, &default_params);
    assert_eq!(resp_with_params.status(), CpSolverStatus::Optimal);
}

/// Verifies that returning `false` from a solution observer halts enumeration
/// stickily and never invokes the observer closure again.
#[test]
fn observer_stops_stickily_after_returning_false() {
    let mut model = CpModelBuilder::default();
    let vars: Vec<_> = (0..5).map(|_| model.new_bool_var()).collect();
    model.add_or(vars);

    let params = SatParameters {
        enumerate_all_solutions: Some(true),
        ..Default::default()
    };

    let mut seen = 0usize;
    let response = model.solve_with_observer(
        |_sol| {
            seen += 1;
            seen < 3
        },
        Some(&params),
    );

    assert_eq!(seen, 3, "observer must not be called again after returning false");
    assert!(matches!(
        response.status(),
        CpSolverStatus::Feasible | CpSolverStatus::Optimal
    ));
}

/// Exercises observer synchronization across multiple concurrent OR-Tools search
/// worker threads (`num_search_workers = 4`).
#[test]
fn observer_works_safely_across_multiple_search_workers() {
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 40)]);
    let y = model.new_int_var([(0, 40)]);
    let z = model.new_int_var([(0, 40)]);
    model.add_le([(2, x), (3, y), (4, z)], 100);
    model.maximize([(5, x), (4, y), (6, z)]);

    let params = SatParameters {
        num_search_workers: Some(4),
        max_time_in_seconds: Some(5.0),
        ..Default::default()
    };

    let callbacks = AtomicUsize::new(0);
    let response = model.solve_with_observer(
        |_sol| {
            callbacks.fetch_add(1, Ordering::Relaxed);
            true
        },
        Some(&params),
    );

    assert_eq!(response.status(), CpSolverStatus::Optimal);
    assert!(callbacks.load(Ordering::Relaxed) >= 1);
}

/// Verifies that a panic inside an observer running on an OR-Tools C++ worker
/// thread is caught before crossing the `noexcept` FFI boundary, halts all workers,
/// and resumes cleanly with its original payload on the calling Rust thread.
#[test]
fn observer_panic_is_caught_and_resumed_cleanly_without_aborting_cpp() {
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 20)]);
    let y = model.new_int_var([(0, 20)]);
    model.add_ne(x, y);
    model.maximize([(1, x), (2, y)]);

    let params = SatParameters {
        num_search_workers: Some(4),
        ..Default::default()
    };

    let calls = AtomicUsize::new(0);
    let panic_result = panic::catch_unwind(AssertUnwindSafe(|| {
        model.solve_with_observer(
            |_sol| {
                let prev = calls.fetch_add(1, Ordering::SeqCst);
                panic!("observer intentional panic on call {prev}");
            },
            Some(&params),
        )
    }));

    let err = panic_result.expect_err("expected panic from observer to propagate to caller");
    let msg = err
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| err.downcast_ref::<&str>().copied())
        .unwrap_or("<non-string panic>");
    assert_eq!(msg, "observer intentional panic on call 0");
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "observer must not be invoked again once a panic occurs"
    );
}
