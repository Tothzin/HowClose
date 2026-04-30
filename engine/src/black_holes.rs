use crate::{BlackHoleMetrics, BlackHolePreset, core::validate_positive};

const G: f64 = 6.67430e-11;
const C: f64 = 299_792_458.0;
const HBAR: f64 = 1.054_571_817e-34;
const K_B: f64 = 1.380_649e-23;
const E_CHARGE: f64 = 1.602_176_634e-19;
const PI: f64 = std::f64::consts::PI;

pub fn black_hole_metrics(mass_kg: f64) -> Result<BlackHoleMetrics, String> {
    validate_positive(mass_kg)?;

    let schwarzschild_radius_m = 2.0 * G * mass_kg / C.powi(2);
    let planck_length_sq = HBAR * G / C.powi(3);
    let area = 4.0 * PI * schwarzschild_radius_m.powi(2);
    let bekenstein_entropy_kb = area / (4.0 * planck_length_sq);
    let hawking_temperature_k = HBAR * C.powi(3) / (8.0 * PI * G * mass_kg * K_B);
    let evaporation_time_s = 5120.0 * PI * G.powi(2) * mass_kg.powi(3) / (HBAR * C.powi(4));
    let peak_photon_energy_ev = 2.821_439 * K_B * hawking_temperature_k / E_CHARGE;

    Ok(BlackHoleMetrics {
        mass_kg,
        schwarzschild_radius_m,
        bekenstein_entropy_kb,
        hawking_temperature_k,
        evaporation_time_s,
        peak_photon_energy_ev,
    })
}

pub fn black_hole_presets() -> Vec<BlackHolePreset> {
    vec![
        BlackHolePreset {
            label: "Planck-scale".to_string(),
            mass_kg: 2.176e-8,
        },
        BlackHolePreset {
            label: "Primordial (10^11 kg)".to_string(),
            mass_kg: 1.0e11,
        },
        BlackHolePreset {
            label: "Solar mass".to_string(),
            mass_kg: 1.988_47e30,
        },
        BlackHolePreset {
            label: "Sagittarius A*".to_string(),
            mass_kg: 4.154e6 * 1.988_47e30,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solar_mass_has_kilometer_scale_radius() {
        let metrics = black_hole_metrics(1.988_47e30).expect("solar mass should be valid");
        assert!(metrics.schwarzschild_radius_m > 2_000.0);
        assert!(metrics.schwarzschild_radius_m < 4_000.0);
    }
}
