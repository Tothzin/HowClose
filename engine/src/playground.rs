use crate::CurvePoint;

pub fn sample_exponential_points(
    n: f64,
    x_min: f64,
    x_max: f64,
    steps: u32,
) -> Result<Vec<CurvePoint>, String> {
    if !n.is_finite() || !x_min.is_finite() || !x_max.is_finite() {
        return Err("Playground parameters must be finite.".to_string());
    }

    if x_max <= x_min {
        return Err("x_max must be larger than x_min.".to_string());
    }

    if steps < 2 {
        return Err("Need at least two sample points.".to_string());
    }

    let dx = (x_max - x_min) / (steps - 1) as f64;

    Ok((0..steps)
        .map(|index| {
            let x = x_min + dx * index as f64;
            CurvePoint { x, y: n * x.exp() }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_monotone_curve_for_positive_n() {
        let samples = sample_exponential_points(1.0, -2.0, 2.0, 5).expect("samples should work");
        assert_eq!(samples.len(), 5);
        assert!(samples[4].y > samples[0].y);
    }
}
