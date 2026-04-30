use crate::{CompoundingPoint, FinanceResult, core::validate_positive};

pub fn compound_result(
    principal: f64,
    annual_rate: f64,
    years: f64,
    periods: u32,
) -> Result<FinanceResult, String> {
    validate_positive(principal)?;
    if !annual_rate.is_finite() {
        return Err("Annual rate must be finite.".to_string());
    }
    if years < 0.0 || !years.is_finite() {
        return Err("Years must be finite and non-negative.".to_string());
    }
    if periods == 0 {
        return Err("Compounding periods must be at least 1.".to_string());
    }

    let periods_f = periods as f64;
    let discrete_base = 1.0 + annual_rate / periods_f;
    if discrete_base <= 0.0 {
        return Err("Rate is too negative for the chosen compounding frequency.".to_string());
    }

    let discrete = principal * discrete_base.powf(periods_f * years);
    let continuous = principal * (annual_rate * years).exp();

    Ok(FinanceResult {
        principal,
        annual_rate,
        years,
        periods,
        discrete,
        continuous,
        gap: continuous - discrete,
        present_value: principal * (-annual_rate * years).exp(),
    })
}

pub fn compounding_convergence_points(
    rate: f64,
    years: f64,
    max_periods: u32,
) -> Result<Vec<CompoundingPoint>, String> {
    if !rate.is_finite() || !years.is_finite() || years < 0.0 {
        return Err("Rate and years must be finite, with years non-negative.".to_string());
    }
    if max_periods < 2 {
        return Err("Use at least 2 periods for the convergence plot.".to_string());
    }

    let max_periods = max_periods.min(512);
    let mut points = Vec::with_capacity(max_periods as usize);

    for periods in 1..=max_periods {
        let periods_f = periods as f64;
        let base = 1.0 + rate / periods_f;
        if base <= 0.0 {
            return Err("Rate is too negative for the convergence plot.".to_string());
        }

        points.push(CompoundingPoint {
            periods,
            value: base.powf(periods_f * years),
        });
    }

    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_beats_monthly() {
        let payload = compound_result(1000.0, 0.05, 10.0, 12).expect("valid finance input");
        assert!(payload.continuous > payload.discrete);
    }
}
