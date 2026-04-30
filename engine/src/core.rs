use crate::{Distance, GravityField, GravityGuide, GravityPoint, NearestEPower, PowerOfE};

pub const E: f64 = std::f64::consts::E;
pub const PI: f64 = std::f64::consts::PI;

pub fn validate_positive(x: f64) -> Result<(), String> {
    if !x.is_finite() {
        return Err("Input must be a finite positive number.".to_string());
    }

    if x <= 0.0 {
        return Err("Input must be greater than zero.".to_string());
    }

    Ok(())
}

pub fn build_power_of_e(x: f64) -> PowerOfE {
    PowerOfE { exponent: x.ln() }
}

pub fn distance_from_e(x: f64) -> Distance {
    Distance {
        diff: x - E,
        ratio: x / E,
        log_distance: x.ln() - 1.0,
    }
}

pub fn nearest_e_power(x: f64) -> NearestEPower {
    let k = x.ln().round() as i32;
    let value = f64::exp(k as f64);

    NearestEPower {
        k,
        value,
        residual: x - value,
    }
}

pub fn pull_position(x0: f64, t: f64) -> f64 {
    let clamped_t = t.clamp(0.0, 1.0);
    let start = x0.ln() - 1.0;
    let decay = (-2.6 * clamped_t).exp();
    let oscillation = 1.0 + 0.16 * (clamped_t * 16.0).sin() * (-2.2 * clamped_t).exp();
    (1.0 + start * decay * oscillation).exp()
}

pub fn build_gravity_field(x: f64) -> GravityField {
    let start_offset = x.ln() - 1.0;
    let nearest_k = x.ln().round() as i32;
    let guides = vec![
        ("1/e", -2.0),
        ("1", -1.0),
        ("e", 0.0),
        ("e^2", 1.0),
        ("e^3", 2.0),
        ("e^4", 3.0),
        ("e^5", 4.0),
        ("e^6", 5.0),
    ]
    .into_iter()
    .map(|(label, offset)| GravityGuide {
        label: label.to_string(),
        offset,
        emphasized: if label == "e" {
            true
        } else {
            let power = offset + 1.0;
            power.round() as i32 == nearest_k
        },
    })
    .collect();

    let steps = 96;
    let path = (0..steps)
        .map(|index| {
            let t = index as f64 / (steps - 1) as f64;
            let radius = start_offset * (-2.35 * t).exp();
            let orbit = (10.0 * PI * t).sin() * radius.abs() * 0.22;
            let drift = radius + 0.08 * (7.0 * PI * t).cos() * radius.abs() * (-3.0 * t).exp();

            GravityPoint {
                t,
                x: drift,
                y: orbit,
                size: 2.0 + 2.6 * (1.0 - t),
                opacity: 0.15 + 0.85 * (1.0 - t * 0.65),
            }
        })
        .collect();

    GravityField {
        start_offset,
        guides,
        path,
    }
}
