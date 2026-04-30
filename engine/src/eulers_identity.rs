use crate::{IdentityPoint, IdentityValue, core::PI};

pub fn sample_unit_circle_points(steps: u32) -> Result<Vec<IdentityPoint>, String> {
    if steps < 8 {
        return Err("Use at least 8 steps for the unit circle.".to_string());
    }

    Ok((0..=steps)
        .map(|index| {
            let theta = 2.0 * PI * index as f64 / steps as f64;
            IdentityPoint {
                theta,
                x: theta.cos(),
                y: theta.sin(),
            }
        })
        .collect())
}

pub fn identity_state(theta: f64) -> Result<IdentityValue, String> {
    if !theta.is_finite() {
        return Err("Theta must be finite.".to_string());
    }

    let real = theta.cos();
    let imag = theta.sin();
    let magnitude_plus_one = ((real + 1.0).powi(2) + imag.powi(2)).sqrt();

    Ok(IdentityValue {
        theta,
        real,
        imag,
        magnitude: (real.powi(2) + imag.powi(2)).sqrt(),
        magnitude_plus_one,
        distance_to_minus_one: ((real + 1.0).powi(2) + imag.powi(2)).sqrt(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pi_maps_to_minus_one() {
        let value = identity_state(PI).expect("pi should be valid");
        assert!(value.real < -0.999_999);
        assert!(value.imag.abs() < 1e-9);
        assert!(value.magnitude_plus_one < 1e-9);
    }
}
