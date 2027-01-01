use env_logger::Env;
use ortools_cp_sat::builder::{print_solver_stats, CpModelBuilder};
use ortools_cp_sat::proto::CpSolverStatus;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let mut model_builder = CpModelBuilder::default();

    const HORIZON: i64 = 21; // 3 weeks.
    const DOMAIN: [(i64, i64); 1] = [(0, HORIZON)];

    // Task 0, duration 2.
    let start_0 = model_builder.new_int_var(DOMAIN);
    let duration_0 = 2;
    let end_0 = model_builder.new_int_var(DOMAIN);
    let task_0 = model_builder.new_interval_var(start_0, duration_0, end_0);

    // Task 1, duration 4.
    let start_1 = model_builder.new_int_var(DOMAIN);
    let duration_1 = 4;
    let end_1 = model_builder.new_int_var(DOMAIN);
    let task_1 = model_builder.new_interval_var(start_1, duration_1, end_1);

    // Task 2, duration 3.
    let start_2 = model_builder.new_int_var(DOMAIN);
    let duration_2 = 3;
    let end_2 = model_builder.new_int_var(DOMAIN);
    let task_2 = model_builder.new_interval_var(start_2, duration_2, end_2);

    // Weekends.
    let weekend_0 = model_builder.new_interval_var(5, 2, 7);
    let weekend_1 = model_builder.new_interval_var(12, 2, 14);
    let weekend_2 = model_builder.new_interval_var(19, 2, 21);

    // No overlap constraint.
    model_builder.add_no_overlap([task_0, task_1, task_2, weekend_0, weekend_1, weekend_2]);

    // Makespan.
    let makespan = model_builder.new_int_var(DOMAIN);
    model_builder.add_le(end_0, makespan);
    model_builder.add_le(end_1, makespan);
    model_builder.add_le(end_2, makespan);

    model_builder.minimize(makespan);

    // Solving part.
    let response = model_builder.solve();
    log::info!("{}", print_solver_stats(&response, true));

    if response.status() == CpSolverStatus::Optimal {
        log::info!("Optimal Schedule Length: {}", response.objective_value);
        log::info!("Task 0 starts at {}", start_0.solution_value(&response));
        log::info!("Task 1 starts at {}", start_1.solution_value(&response));
        log::info!("Task 2 starts at {}", start_2.solution_value(&response));
    }
}
