use crate::ShannonPayload;

pub fn shannon_entropy_payload(weights: Vec<f64>) -> Result<ShannonPayload, String> {
    if weights.is_empty() {
        return Err("Provide at least one probability weight.".to_string());
    }

    let cleaned: Vec<f64> = weights
        .into_iter()
        .map(|value| if value.is_finite() && value > 0.0 { value } else { 0.0 })
        .collect();

    let total: f64 = cleaned.iter().sum();
    let normalized_probs = if total <= 0.0 {
        vec![1.0 / cleaned.len() as f64; cleaned.len()]
    } else {
        cleaned.iter().map(|value| value / total).collect()
    };

    let nats = -normalized_probs
        .iter()
        .filter(|value| **value > 0.0)
        .map(|value| value * value.ln())
        .sum::<f64>();

    Ok(ShannonPayload {
        normalized_probs,
        nats,
        bits: nats / std::f64::consts::LN_2,
    })
}

pub fn boltzmann_entropy_value(microstates: f64) -> Result<f64, String> {
    if !microstates.is_finite() || microstates <= 0.0 {
        return Err("Microstate count must be a finite positive number.".to_string());
    }

    Ok(microstates.ln())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_distribution_has_entropy() {
        let payload = shannon_entropy_payload(vec![1.0, 1.0, 1.0, 1.0]).expect("valid weights");
        assert!((payload.bits - 2.0).abs() < 1e-9);
    }
}
