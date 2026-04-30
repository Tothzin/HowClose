use std::collections::BTreeMap;

use crate::{
    Compatibility, ContinuedFraction, Decomposition, Distance, NaturalRelation, PowerOfE,
};

pub fn build_explanations(
    input: f64,
    power_of_e: &PowerOfE,
    distance: &Distance,
    decomposition: &Decomposition,
    continued_fraction: &ContinuedFraction,
    natural: &[NaturalRelation],
    compatibility: &Compatibility,
) -> BTreeMap<String, String> {
    let mut explain = BTreeMap::new();

    explain.insert(
        "powerOfE".to_string(),
        format!(
            "This one is exact: every positive number x can be written as e^ln(x). For {:.3}, the exponent is ln(x) = {:.5}.",
            input, power_of_e.exponent
        ),
    );

    explain.insert(
        "distance".to_string(),
        format!(
            "These are three honest metrics. Additive distance is x - e = {:.5}; multiplicative distance is x / e = {:.5}; logarithmic distance is ln(x) - 1 = {:.5}, which measures how far x sits from e on a log scale.",
            distance.diff, distance.ratio, distance.log_distance
        ),
    );

    explain.insert(
        "decomposition".to_string(),
        format!(
            "The decomposition section searches a small library of expressions involving e and keeps the simplest close fits. The nearest pure power is e^{} = {:.5}; the linear fit {} is exact because it rewrites the leftover after taking {} copies of e.",
            decomposition.nearest_e_power.k,
            decomposition.nearest_e_power.value,
            decomposition.linear_combo.expr,
            decomposition.linear_combo.a
        ),
    );

    explain.insert(
        "continuedFraction".to_string(),
        format!(
            "Euler's number has the classic continued fraction [2; 1, 2, 1, 1, 4, 1, ...]. This app checks convergents of e, then rescales them by small powers of e to find a rational-looking cousin of {:.3}. The best match here is {}.",
            input, continued_fraction.best_match.expr
        ),
    );

    explain.insert(
        "natural".to_string(),
        format!(
            "Every relation in this section is anchored to a standard formula where e naturally appears: growth and decay solve y' = y, Stirling's approximation contains (n/e)^n, Poisson probabilities include e^-λ, and entropy changes of base are powered by natural logs. This input triggered {} such relationships.",
            natural.len()
        ),
    );

    explain.insert(
        "compatibility".to_string(),
        format!(
            "The labels are jokes, but the ingredients are real. The score blends three deterministic signals: closeness to a pure e-power, closeness to a continued-fraction style e approximation, and how simply the number can be decomposed using e. That yields {}% overall, with a verdict of \"{}\".",
            compatibility.score, compatibility.verdict
        ),
    );

    explain
}
