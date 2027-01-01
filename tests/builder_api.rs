use ortools_cp_sat::builder::{print_solver_stats, CpModelBuilder, LinearExpr};
use ortools_cp_sat::proto::{CpSolverResponse, CpSolverStatus, SatParameters};

#[test]
fn print_solver_stats_formats_objective_by_status() {
    // Optimal with objective -> numeric objective and best_bound.
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 10)]);
    model.maximize(x);
    let optimal = model.solve();
    assert_eq!(optimal.status(), CpSolverStatus::Optimal);
    let opt_stats = print_solver_stats(&optimal, true);
    assert!(opt_stats.starts_with("CpSolverResponse summary:\n"));
    assert!(opt_stats.contains("status: OPTIMAL\n"));
    assert!(opt_stats.contains("objective: 1.0000000000000000e1\n"));
    assert!(opt_stats.contains("best_bound: 1.0000000000000000e1\n"));
    assert!(opt_stats.ends_with('\n'));

    // Optimal with has_objective = false -> NA.
    let no_obj_stats = print_solver_stats(&optimal, false);
    assert!(no_obj_stats.contains("status: OPTIMAL\n"));
    assert!(no_obj_stats.contains("objective: NA\n"));
    assert!(no_obj_stats.contains("best_bound: NA\n"));

    // Feasible with objective -> numeric objective and best_bound.
    let feasible = CpSolverResponse {
        status: CpSolverStatus::Feasible.into(),
        objective_value: 7.5,
        best_objective_bound: 12.0,
        ..Default::default()
    };
    let feas_stats = print_solver_stats(&feasible, true);
    assert!(feas_stats.contains("status: FEASIBLE\n"));
    assert!(feas_stats.contains("objective: 7.5000000000000000e0\n"));
    assert!(feas_stats.contains("best_bound: 1.2000000000000000e1\n"));

    // Infeasible with has_objective = true -> NA (regression test for inverted check).
    let mut inf_model = CpModelBuilder::default();
    let a = inf_model.new_bool_var();
    inf_model.add_and([a, !a]);
    inf_model.maximize(a);
    let infeasible = inf_model.solve();
    assert_eq!(infeasible.status(), CpSolverStatus::Infeasible);
    let inf_stats = print_solver_stats(&infeasible, true);
    assert!(inf_stats.contains("status: INFEASIBLE\n"));
    assert!(inf_stats.contains("objective: NA\n"));
    assert!(inf_stats.contains("best_bound: NA\n"));
}

#[test]
fn cp_model_builder_clone_is_independent() {
    let mut original = CpModelBuilder::default();
    let x = original.new_int_var([(0, 10)]);
    let mut cloned = original.clone();

    original.minimize(x);
    cloned.maximize(x);

    let r_orig = original.solve();
    let r_clone = cloned.solve();

    assert_eq!(r_orig.status(), CpSolverStatus::Optimal);
    assert_eq!(r_clone.status(), CpSolverStatus::Optimal);
    assert_eq!(x.solution_value(&r_orig), 0);
    assert_eq!(x.solution_value(&r_clone), 10);
}

#[test]
fn builder_constraints_cover_min_max_all_diff_bool_and_linear() {
    let mut model = CpModelBuilder::default();

    // add_all_different on 3 vars in [0, 2]
    let v0 = model.new_int_var([(0, 2)]);
    let v1 = model.new_int_var([(0, 2)]);
    let v2 = model.new_int_var([(0, 2)]);
    model.add_all_different([v0, v1, v2]);

    // add_min_eq and add_max_eq
    let min_v = model.new_int_var([(0, 2)]);
    let max_v = model.new_int_var([(0, 2)]);
    model.add_min_eq(min_v, [v0, v1, v2]);
    model.add_max_eq(max_v, [v0, v1, v2]);

    // Boolean constraints: add_or, add_and, add_xor, add_at_most_one, add_exactly_one
    let b0 = model.new_bool_var();
    let b1 = model.new_bool_var();
    let b2 = model.new_bool_var();
    model.add_or([b0, b1]);
    model.add_and([b0]);
    model.add_at_most_one([b0, b1]);
    model.add_exactly_one([b0, b2]);
    model.add_xor([b0, b1, b2]);

    // add_linear_constraint with constant offset and open i64::MIN / i64::MAX bounds
    let lin = LinearExpr::from([(2, v0), (1, v1)]) + 5;
    model.add_linear_constraint(lin, [(6, i64::MAX)]);
    model.add_linear_constraint(LinearExpr::from(v2) - 1, [(i64::MIN, 1)]);

    let response = model.solve();
    assert_eq!(response.status(), CpSolverStatus::Optimal);

    let vals = [
        v0.solution_value(&response),
        v1.solution_value(&response),
        v2.solution_value(&response),
    ];
    assert_ne!(vals[0], vals[1]);
    assert_ne!(vals[1], vals[2]);
    assert_ne!(vals[0], vals[2]);
    assert_eq!(min_v.solution_value(&response), 0);
    assert_eq!(max_v.solution_value(&response), 2);
    assert!(2 * vals[0] + vals[1] + 5 >= 6);
    assert!(vals[2] - 1 <= 1);

    assert!(b0.solution_value(&response));
    assert!(!b1.solution_value(&response));
    assert!(!b2.solution_value(&response));
}

#[test]
fn hints_support_negated_bool_and_clear_hints() {
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 100)]);
    let b = model.new_bool_var();

    model.add_hint(x, 42);
    model.add_hint(!b, 1);

    let hint = model
        .proto()
        .solution_hint
        .as_ref()
        .expect("solution_hint should be populated");
    assert_eq!(hint.vars, vec![x.index(), b.index()]);
    assert_eq!(hint.values, vec![42, 0]);

    model.clear_hints();
    assert!(model.proto().solution_hint.is_none());

    model.add_hint(x, 7);
    model.add_hint(b, 1);
    let hint_after = model
        .proto()
        .solution_hint
        .as_ref()
        .expect("solution_hint should be re-populated");
    assert_eq!(hint_after.vars, vec![x.index(), b.index()]);
    assert_eq!(hint_after.values, vec![7, 1]);

    let params = SatParameters {
        num_workers: Some(1),
        ..Default::default()
    };
    let response = model.solve_with_parameters(&params);
    assert_eq!(response.status(), CpSolverStatus::Optimal);
}

#[test]
fn naming_accepts_str_and_string_for_vars_constraints_and_intervals() {
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 10)]);
    let y = model.new_bool_var();

    assert_eq!(model.var_name(x), "");
    model.set_var_name(x, "x_name");
    assert_eq!(model.var_name(x), "x_name");
    model.set_var_name(y, String::from("y_name"));
    assert_eq!(model.var_name(y), "y_name");

    let cst = model.add_ge(x, 1);
    assert_eq!(model.constraint_name(cst), "");
    model.set_constraint_name(cst, "ge_one");
    assert_eq!(model.constraint_name(cst), "ge_one");
    model.set_constraint_name(cst, String::from("ge_one_owned"));
    assert_eq!(model.constraint_name(cst), "ge_one_owned");

    let iv = model.new_fixed_size_interval_var(x, 3);
    model.set_constraint_name(iv, "task_iv");
    assert_eq!(model.constraint_name(iv), "task_iv");
    model.set_constraint_name(iv, String::from("task_iv_owned"));
    assert_eq!(model.constraint_name(iv), "task_iv_owned");
}

#[test]
fn intervals_true_var_and_no_overlap() {
    let mut model = CpModelBuilder::default();
    let t = model.true_var();

    let s1 = model.new_int_var([(0, 10)]);
    let e1 = model.new_int_var([(0, 10)]);
    let iv1 = model.new_interval_var(s1, 4, e1);

    let s2 = model.new_int_var([(0, 10)]);
    let iv2 = model.new_fixed_size_interval_var(s2, 3);

    let p_opt = model.new_bool_var();
    let iv3 = model.new_optional_interval_var(0, 4, 4, p_opt);
    let iv4 = model.new_optional_fixed_size_interval_var(0, 4, t);

    model.add_no_overlap([iv1, iv2, iv3, iv4]);
    model.add_le(s1, s2);
    model.minimize(s2);

    assert!(model.validate_cp_model().is_empty());
    let response = model.solve();
    assert_eq!(response.status(), CpSolverStatus::Optimal);
    assert!(t.solution_value(&response));
    assert!(!p_opt.solution_value(&response));
    assert_eq!(s1.solution_value(&response), 4);
    assert_eq!(e1.solution_value(&response), 8);
    assert_eq!(s2.solution_value(&response), 8);
}

#[test]
fn linear_expr_ops_and_negated_bool_var() {
    let mut model = CpModelBuilder::default();
    let x = model.new_int_var([(0, 10)]);
    let y = model.new_int_var([(0, 10)]);
    let b = model.new_bool_var();

    let mut expr = LinearExpr::from(x) + (2, y);
    expr -= 3;
    expr *= 2;
    expr += !b; // represents 1 - b
    let negated = -expr.clone();

    let mut collected: LinearExpr = [x, y].into_iter().collect();
    collected.extend([LinearExpr::from(1)]);

    // expr = 2 * (x + 2*y - 3) + (1 - b) = 2x + 4y - b - 5
    // Require expr == 10, negated == -10, collected == 5, b == true
    model.add_and([b]);
    model.add_eq(expr, 10);
    model.add_eq(negated, -10);
    model.add_eq(collected, 5);
    model.maximize(y);

    let response = model.solve();
    assert_eq!(response.status(), CpSolverStatus::Optimal);
    let xv = x.solution_value(&response);
    let yv = y.solution_value(&response);
    let bv = b.solution_value(&response) as i64;
    assert_eq!(bv, 1);
    assert_eq!(2 * xv + 4 * yv - bv - 5, 10);
    assert_eq!(xv + yv + 1, 5);
    assert_eq!(xv, 0);
    assert_eq!(yv, 4);
}
