use std::collections::HashMap;

use env_logger::Env;
use ortools_cp_sat::builder::{BoolVar, CpModelBuilder, LinearExpr};
use ortools_cp_sat::proto::SatParameters;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    const NUM_NURSES: i64 = 4;
    const NUM_SHIFTS: i64 = 3;
    const NUM_DAYS: i64 = 3;

    let all_nurses: Vec<_> = (0..NUM_NURSES).collect();
    let all_shifts: Vec<_> = (0..NUM_SHIFTS).collect();
    let all_days: Vec<_> = (0..NUM_DAYS).collect();

    let mut cp_model = CpModelBuilder::default();

    let mut shifts = HashMap::<(&i64, &i64, &i64), BoolVar>::default();

    for nurse in &all_nurses {
        for day in &all_days {
            for shift in &all_shifts {
                shifts.insert(
                    (nurse, day, shift),
                    cp_model.new_bool_var_with_name(format!("shift_n{}d{}s{}", nurse, day, shift)),
                );
            }
        }
    }

    for day in &all_days {
        for shift in &all_shifts {
            cp_model.add_exactly_one(all_nurses.iter().map(|n| shifts[&(n, day, shift)]));
        }
    }

    for nurse in &all_nurses {
        for day in &all_days {
            cp_model.add_at_most_one(all_shifts.iter().map(|s| shifts[&(nurse, day, s)]));
        }
    }

    // Try to distribute the shifts evenly, so that each nurse works
    // min_shifts_per_nurse shifts. If this is not possible, because the total
    // number of shifts is not divisible by the number of nurses, some nurses will
    // be assigned one more shift.
    let min_shifts_per_nurse = (NUM_SHIFTS * NUM_DAYS) / NUM_NURSES;
    let max_shifts_per_nurse: i64 = if (NUM_SHIFTS * NUM_DAYS) % NUM_NURSES == 0 {
        min_shifts_per_nurse
    } else {
        min_shifts_per_nurse + 1
    };

    for nurse in &all_nurses {
        let mut shifts_worked = Vec::<BoolVar>::new();
        for day in &all_days {
            for shift in &all_shifts {
                shifts_worked.push(shifts[&(nurse, day, shift)]);
            }
        }
        cp_model.add_le(
            min_shifts_per_nurse,
            LinearExpr::from_iter(shifts_worked.clone()),
        );
        cp_model.add_le(LinearExpr::from_iter(shifts_worked), max_shifts_per_nurse);
    }

    let params = SatParameters {
        linearization_level: Some(0),
        enumerate_all_solutions: Some(true),
        ..Default::default()
    };

    let mut cnt = 0;
    cp_model.solve_with_observer(
        |r| {
            log::info!("Solution {}", cnt);
            for d in &all_days {
                log::info!("Day {}", d);
                for n in &all_nurses {
                    let mut is_working = false;
                    for s in &all_shifts {
                        if shifts[&(n, d, s)].solution_value(&r) {
                            is_working = true;
                            log::info!("  Nurse {} works shift {}", n, s);
                        }
                    }
                    if !is_working {
                        log::info!("  Nurse {} does not work", n);
                    }
                }
            }
            cnt += 1;
            if cnt >= 5 {
                log::info!("Stop search after {} solutions.", cnt);
                false
            } else {
                true
            }
        },
        Some(&params),
    );
}
