use crate::{DecayPoint, DecayPreset, core::validate_positive};

pub fn decay_curve_points(
    initial: f64,
    lambda: f64,
    t_end: f64,
    steps: u32,
) -> Result<Vec<DecayPoint>, String> {
    validate_positive(initial)?;
    if !lambda.is_finite() || lambda <= 0.0 {
        return Err("Decay constant must be a finite positive number.".to_string());
    }
    if !t_end.is_finite() || t_end <= 0.0 {
        return Err("Time horizon must be a finite positive number.".to_string());
    }
    if steps < 2 {
        return Err("Use at least 2 samples for the decay curve.".to_string());
    }

    let dt = t_end / (steps - 1) as f64;
    Ok((0..steps)
        .map(|index| {
            let t = dt * index as f64;
            DecayPoint {
                t,
                n: initial * (-lambda * t).exp(),
            }
        })
        .collect())
}

pub fn half_life_to_lambda_value(t_half: f64) -> Result<f64, String> {
    validate_positive(t_half)?;
    Ok(std::f64::consts::LN_2 / t_half)
}

pub fn lambda_to_half_life_value(lambda: f64) -> Result<f64, String> {
    if !lambda.is_finite() || lambda <= 0.0 {
        return Err("Decay constant must be a finite positive number.".to_string());
    }
    Ok(std::f64::consts::LN_2 / lambda)
}

pub fn decay_presets() -> Vec<DecayPreset> {
    vec![
        DecayPreset {
            label: "I-131".to_string(),
            half_life_years: 8.02 / 365.25,
        },
        DecayPreset {
            label: "Cs-137".to_string(),
            half_life_years: 30.17,
        },
        DecayPreset {
            label: "Tritium".to_string(),
            half_life_years: 12.32,
        },
        DecayPreset {
            label: "C-14".to_string(),
            half_life_years: 5730.0,
        },
        DecayPreset {
            label: "U-238".to_string(),
            half_life_years: 4.468e9,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_life_round_trip() {
        let half_life = 30.17;
        let lambda = half_life_to_lambda_value(half_life).expect("valid half-life");
        let recovered = lambda_to_half_life_value(lambda).expect("valid lambda");
        assert!((recovered - half_life).abs() < 1e-9);
    }
}
