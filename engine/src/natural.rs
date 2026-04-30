use crate::NaturalRelation;

use crate::core::{E, PI};

pub fn build_natural_relations(x: f64) -> Vec<NaturalRelation> {
    let mut relations = vec![
        NaturalRelation {
            id: "growth".to_string(),
            label: "Continuous growth arrival time".to_string(),
            formula: "e^t = x".to_string(),
            value: x.ln(),
            explanation: format!(
                "If a process grows according to y' = y and starts at 1, it reaches {:.3} after {:.5} growth units because t = ln(x).",
                x,
                x.ln()
            ),
        },
        NaturalRelation {
            id: "decay".to_string(),
            label: "Decay to unity".to_string(),
            formula: "x * e^(-t) = 1".to_string(),
            value: x.ln(),
            explanation: format!(
                "An exponentially decaying quantity starting at {:.3} takes {:.5} time constants to fall to 1.",
                x,
                x.ln()
            ),
        },
        NaturalRelation {
            id: "ode".to_string(),
            label: "Differential equation witness".to_string(),
            formula: "y' = y, y(0) = 1".to_string(),
            value: x.ln(),
            explanation: format!(
                "The unique solution to y' = y is y(t) = e^t, so {:.3} shows up at t = {:.5}.",
                x,
                x.ln()
            ),
        },
        NaturalRelation {
            id: "entropy".to_string(),
            label: "Information content".to_string(),
            formula: "log2(x) = ln(x) / ln(2)".to_string(),
            value: x.log2(),
            explanation: format!(
                "Locating one value among {:.3} equally likely possibilities takes about {:.5} bits, and natural logs translate to bits by dividing by ln(2).",
                x,
                x.log2()
            ),
        },
    ];

    if x > 1.0 {
        let factorial_rank = closest_stirling_rank(x);
        relations.push(NaturalRelation {
            id: "stirling".to_string(),
            label: "Nearest Stirling factorial scale".to_string(),
            formula: "n! ≈ sqrt(2πn) * (n/e)^n".to_string(),
            value: factorial_rank as f64,
            explanation: format!(
                "Stirling's formula suggests the factorial scale nearest {:.3} is about {}!, which is where e appears inside the (n/e)^n term.",
                x, factorial_rank
            ),
        });
    }

    if x < 20.0 {
        let k = x.floor().max(0.0) as u32;
        let probability = poisson_probability(x, k);
        relations.push(NaturalRelation {
            id: "poisson".to_string(),
            label: "Poisson self-hit".to_string(),
            formula: "P(X = k) = e^-λ λ^k / k!".to_string(),
            value: probability,
            explanation: format!(
                "For a Poisson process with rate λ = {:.3}, the chance of seeing exactly k = {} events is {:.6}; the e^(-λ) term keeps the whole distribution normalized.",
                x, k, probability
            ),
        });
    }

    relations
}

fn closest_stirling_rank(x: f64) -> u32 {
    let mut best_n = 1_u32;
    let mut best_error = (stirling(1.0) - x).abs();

    for n in 2..=24_u32 {
        let estimate = stirling(n as f64);
        let error = (estimate - x).abs();

        if error < best_error {
            best_error = error;
            best_n = n;
        }
    }

    best_n
}

fn stirling(n: f64) -> f64 {
    (2.0 * PI * n).sqrt() * (n / E).powf(n)
}

fn poisson_probability(lambda: f64, k: u32) -> f64 {
    let log_probability = -(lambda) + (k as f64) * lambda.ln() - ln_factorial(k);
    log_probability.exp()
}

fn ln_factorial(k: u32) -> f64 {
    (1..=k).map(|value| (value as f64).ln()).sum()
}
