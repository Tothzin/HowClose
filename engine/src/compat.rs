use crate::{Compatibility, CompatibilityBreakdown, ContinuedFraction, Decomposition};

pub fn build_compatibility(
    x: f64,
    decomposition: &Decomposition,
    continued_fraction: &ContinuedFraction,
) -> Compatibility {
    let log_value = x.ln();
    let fractional_distance = distance_to_nearest_integer(log_value);
    let exp_raw = (1.0 - fractional_distance).clamp(0.0, 1.0);

    let continued_residual = continued_fraction.best_match.residual.abs();
    let log_raw = (1.0 / (1.0 + continued_residual / (x.max(1.0) * 0.35))).clamp(0.0, 1.0);

    let simplicity =
        1.0 / (1.0 + decomposition.linear_combo.a as f64 / 40.0 + decomposition.linear_combo.b.abs() / 10.0);
    let exotic_residual = decomposition
        .exotic
        .first()
        .map(|candidate| candidate.residual.abs())
        .unwrap_or(x);
    let exotic_alignment = 1.0 / (1.0 + exotic_residual / (x.max(1.0) * 0.4));
    let trans_raw = (0.55 * simplicity + 0.45 * exotic_alignment).clamp(0.0, 1.0);

    let total = exp_raw + log_raw + trans_raw;
    let exponential = ((exp_raw / total) * 100.0).round() as i32;
    let logarithmic = ((log_raw / total) * 100.0).round() as i32;
    let transcendental = 100 - exponential - logarithmic;

    let weighted = 0.5 * exp_raw + 0.25 * log_raw + 0.25 * trans_raw;
    let score = (100.0 * (0.32 + 0.68 * weighted)).round().clamp(0.0, 100.0) as u32;

    Compatibility {
        score,
        breakdown: CompatibilityBreakdown {
            exponential: exponential.max(0) as u32,
            logarithmic: logarithmic.max(0) as u32,
            transcendental: transcendental.max(0) as u32,
        },
        verdict: verdict_for(score).to_string(),
    }
}

fn distance_to_nearest_integer(value: f64) -> f64 {
    (value - value.round()).abs().min(1.0)
}

fn verdict_for(score: u32) -> &'static str {
    match score {
        0..=39 => "distant acquaintance",
        40..=54 => "logarithmically curious",
        55..=69 => "mild exponential sympathizer",
        70..=84 => "serious growth-energy",
        85..=94 => "transcendental soulmate",
        _ => "practically an e-power in disguise",
    }
}
