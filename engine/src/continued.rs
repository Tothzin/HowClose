use crate::{ContinuedFraction, ContinuedMatch, Convergent};

use crate::core::E;

pub fn build_continued_fraction(x: f64) -> ContinuedFraction {
    let convergents = e_convergents(14);
    let mut best_match = ContinuedMatch {
        p: 2,
        q: 1,
        k_power: 0,
        expr: "2".to_string(),
        residual: (x - 2.0).abs(),
    };
    let mut best_terms = 1usize;

    for convergent in &convergents {
        for k_power in -2..=3 {
            let value = convergent.value * E.powi(k_power);
            let residual = x - value;
            let expr = if k_power == 0 {
                format!("{}/{}", convergent.p, convergent.q)
            } else {
                format!("({}/{}) * e^{}", convergent.p, convergent.q, k_power)
            };

            if residual.abs() < best_match.residual.abs() {
                best_match = ContinuedMatch {
                    p: convergent.p,
                    q: convergent.q,
                    k_power,
                    expr,
                    residual,
                };
                best_terms = convergent.terms;
            }
        }
    }

    ContinuedFraction {
        convergents,
        best_match,
        terms_needed: best_terms,
    }
}

fn e_convergents(terms: usize) -> Vec<Convergent> {
    let coefficients = e_coefficients(terms + 1);
    let mut previous_num = 1_i64;
    let mut previous_den = 0_i64;
    let mut current_num = coefficients[0] as i64;
    let mut current_den = 1_i64;

    let mut convergents = vec![Convergent {
        p: current_num,
        q: current_den,
        value: current_num as f64 / current_den as f64,
        terms: 1,
    }];

    for (index, coefficient) in coefficients.iter().enumerate().skip(1) {
        let next_num = (*coefficient as i64) * current_num + previous_num;
        let next_den = (*coefficient as i64) * current_den + previous_den;

        previous_num = current_num;
        previous_den = current_den;
        current_num = next_num;
        current_den = next_den;

        convergents.push(Convergent {
            p: current_num,
            q: current_den,
            value: current_num as f64 / current_den as f64,
            terms: index + 1,
        });
    }

    convergents
}

fn e_coefficients(terms: usize) -> Vec<u32> {
    let mut coefficients = Vec::with_capacity(terms);
    coefficients.push(2);

    for index in 1..terms {
        if index % 3 == 2 {
            coefficients.push(2 * ((index + 1) / 3) as u32);
        } else {
            coefficients.push(1);
        }
    }

    coefficients
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_known_first_terms() {
        let convergents = e_convergents(5);

        assert_eq!(convergents[0].p, 2);
        assert_eq!(convergents[1].p, 3);
        assert_eq!(convergents[2].p, 8);
        assert_eq!(convergents[2].q, 3);
    }
}
