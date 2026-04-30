use crate::{ReverseLog, ScaleMarker};

use crate::core;

const LN_10: f64 = std::f64::consts::LN_10;

pub fn build_reverse_log(input: f64) -> Result<ReverseLog, String> {
    core::validate_positive(input)?;

    let log10_value = input / LN_10;
    let exponent_of_ten = log10_value.floor() as i32;
    let mantissa = 10_f64.powf(log10_value - exponent_of_ten as f64);

    Ok(ReverseLog {
        input,
        exact_expr: if (input - input.round()).abs() < 1e-9 {
            format!("e^{}", input.round() as i64)
        } else {
            format!("e^{input:.3}")
        },
        log10_value,
        mantissa,
        exponent_of_ten,
        order_of_magnitude: exponent_of_ten,
        scale_markers: scale_markers(),
    })
}

fn scale_markers() -> Vec<ScaleMarker> {
    let mut markers = vec![
        ScaleMarker {
            label: "stars in the Milky Way".to_string(),
            log10: 11.0,
        },
        ScaleMarker {
            label: "cells in the human body".to_string(),
            log10: 13.0,
        },
        ScaleMarker {
            label: "grains of sand on Earth".to_string(),
            log10: 19.0,
        },
        ScaleMarker {
            label: "atoms in a human body".to_string(),
            log10: 27.0,
        },
        ScaleMarker {
            label: "atoms on Earth".to_string(),
            log10: 50.0,
        },
        ScaleMarker {
            label: "particles in the observable universe".to_string(),
            log10: 80.0,
        },
    ];
    markers.sort_by(|left, right| left.log10.partial_cmp(&right.log10).unwrap());
    markers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_log_of_137_has_large_scale() {
        let result = build_reverse_log(137.0).expect("reverse log should succeed");

        assert_eq!(result.exponent_of_ten, 59);
        assert!(result.mantissa > 3.1 && result.mantissa < 3.2);
        assert_eq!(result.order_of_magnitude, 59);
    }
}
