use num_bigint::BigUint;
use num_traits::Zero;

use crate::DigitsPayload;

pub fn compute_e_digits(count: u32) -> Result<DigitsPayload, String> {
    if count == 0 {
        return Err("Digit count must be greater than zero.".to_string());
    }

    let guard = 30_u32;
    let scale = pow10(count + guard);
    let mut sum = BigUint::zero();
    let mut term = scale.clone();
    let mut k = 0_u32;

    while !term.is_zero() {
        sum += &term;
        k += 1;
        term /= BigUint::from(k);
    }

    let trimmed = sum / pow10(guard);
    let rendered = trimmed.to_str_radix(10);

    let mut digits_only = if let Some(rest) = rendered.strip_prefix('2') {
        rest.to_string()
    } else {
        rendered
    };

    if digits_only.len() < count as usize {
        let padding = "0".repeat(count as usize - digits_only.len());
        digits_only.push_str(&padding);
    }

    digits_only.truncate(count as usize);

    Ok(DigitsPayload {
        count,
        digits: digits_only,
    })
}

pub fn find_digit_pattern(pattern: &str, digits: &str) -> Option<u32> {
    let normalized_pattern: String = pattern.chars().filter(|char| char.is_ascii_digit()).collect();
    if normalized_pattern.is_empty() {
        return None;
    }

    digits
        .find(&normalized_pattern)
        .map(|index| index as u32 + 1)
}

fn pow10(power: u32) -> BigUint {
    BigUint::from(10_u32).pow(power)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_known_prefix() {
        let payload = compute_e_digits(20).expect("digits should compute");
        assert_eq!(payload.digits, "71828182845904523536");
    }

    #[test]
    fn finds_digit_pattern() {
        assert_eq!(find_digit_pattern("1828", "718281828459"), Some(2));
        assert_eq!(find_digit_pattern("zzz", "7182818"), None);
    }
}
