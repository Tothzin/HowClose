use crate::{Approximation, Decomposition, LinearCombo, NearestEPower};

use crate::core::{E, PI};

pub fn build_decomposition(x: f64, nearest_e_power: NearestEPower) -> Decomposition {
    let linear_combo = best_linear_combo(x);
    let exotic = exotic_approximations(x);

    Decomposition {
        nearest_e_power,
        linear_combo,
        exotic,
    }
}

fn best_linear_combo(x: f64) -> LinearCombo {
    let mut best = LinearCombo {
        a: 1,
        b: x - E,
        expr: format_expression(1, x - E),
        residual: 0.0,
    };
    let mut best_score = candidate_score(1, x - E);

    for a in 0..=60 {
        let b = x - (a as f64 * E);
        let score = candidate_score(a, b);

        if score < best_score {
            let rounded_b = (b * 100.0).round() / 100.0;
            best = LinearCombo {
                a,
                b: rounded_b,
                expr: format_expression(a, rounded_b),
                residual: x - (a as f64 * E + rounded_b),
            };
            best_score = score;
        }
    }

    best
}

fn candidate_score(a: i32, b: f64) -> f64 {
    (b.abs() / 6.0) + (a as f64 / 25.0)
}

fn format_expression(a: i32, b: f64) -> String {
    if a == 0 {
        return format!("{b:.3}");
    }

    if b.abs() < 0.005 {
        return format!("{a}e");
    }

    let sign = if b >= 0.0 { "+" } else { "-" };
    format!("{a}e {sign} {:.2}", b.abs())
}

fn exotic_approximations(x: f64) -> Vec<Approximation> {
    let basis = vec![
        ("e".to_string(), E),
        ("e^2".to_string(), E.powi(2)),
        ("e^3".to_string(), E.powi(3)),
        ("e^4".to_string(), E.powi(4)),
        ("e^e".to_string(), E.powf(E)),
        ("e^pi".to_string(), E.powf(PI)),
        ("pi^e".to_string(), PI.powf(E)),
        ("sqrt(e)".to_string(), E.sqrt()),
        ("1/e".to_string(), 1.0 / E),
    ];

    let mut candidates = Vec::new();

    for (expr, value) in &basis {
        candidates.push(Approximation {
            expr: expr.clone(),
            value: *value,
            residual: x - *value,
        });
    }

    for (left_expr, left_value) in &basis {
        for (right_expr, right_value) in &basis {
            if left_expr == right_expr {
                continue;
            }

            for left_coeff in 1_i32..=3 {
                for right_coeff in -2_i32..=2 {
                    if right_coeff == 0 {
                        continue;
                    }

                    let value =
                        *left_value * left_coeff as f64 + *right_value * right_coeff as f64;
                    let sign = if right_coeff > 0 { "+" } else { "-" };
                    let expr = format!(
                        "{left_coeff}{left_expr} {sign} {}{right_expr}",
                        right_coeff.abs()
                    );

                    candidates.push(Approximation {
                        expr,
                        value,
                        residual: x - value,
                    });
                }
            }
        }
    }

    candidates.sort_by(|left, right| {
        left.residual
            .abs()
            .partial_cmp(&right.residual.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    candidates.dedup_by(|left, right| left.expr == right.expr);
    candidates.truncate(4);
    candidates
}
