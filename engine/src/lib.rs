mod compat;
mod black_holes;
mod continued;
mod core;
mod decay;
mod decompose;
mod digits;
mod eulers_identity;
mod explain;
mod finance;
mod natural;
mod entropy;
mod playground;
mod reverse;

use std::collections::BTreeMap;

use serde::Serialize;
use wasm_bindgen::prelude::*;

use compat::build_compatibility;
use black_holes::{black_hole_metrics, black_hole_presets};
use continued::build_continued_fraction;
use core::{build_gravity_field, build_power_of_e, distance_from_e, nearest_e_power};
use decay::{
    decay_curve_points, decay_presets as build_decay_presets, half_life_to_lambda_value,
    lambda_to_half_life_value,
};
use decompose::build_decomposition;
use digits::{compute_e_digits, find_digit_pattern};
use eulers_identity::{identity_state, sample_unit_circle_points};
use explain::build_explanations;
use finance::{compound_result, compounding_convergence_points};
use entropy::{boltzmann_entropy_value, shannon_entropy_payload};
use natural::build_natural_relations;
use playground::sample_exponential_points;
use reverse::build_reverse_log;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerOfE {
    pub exponent: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Distance {
    pub diff: f64,
    pub ratio: f64,
    pub log_distance: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NearestEPower {
    pub k: i32,
    pub value: f64,
    pub residual: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinearCombo {
    pub a: i32,
    pub b: f64,
    pub expr: String,
    pub residual: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Approximation {
    pub expr: String,
    pub value: f64,
    pub residual: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decomposition {
    pub nearest_e_power: NearestEPower,
    pub linear_combo: LinearCombo,
    pub exotic: Vec<Approximation>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Convergent {
    pub p: i64,
    pub q: i64,
    pub value: f64,
    pub terms: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContinuedMatch {
    pub p: i64,
    pub q: i64,
    pub k_power: i32,
    pub expr: String,
    pub residual: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContinuedFraction {
    pub convergents: Vec<Convergent>,
    pub best_match: ContinuedMatch,
    pub terms_needed: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NaturalRelation {
    pub id: String,
    pub label: String,
    pub formula: String,
    pub value: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityBreakdown {
    pub exponential: u32,
    pub logarithmic: u32,
    pub transcendental: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compatibility {
    pub score: u32,
    pub breakdown: CompatibilityBreakdown,
    pub verdict: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GravityGuide {
    pub label: String,
    pub offset: f64,
    pub emphasized: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GravityPoint {
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub opacity: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GravityField {
    pub start_offset: f64,
    pub guides: Vec<GravityGuide>,
    pub path: Vec<GravityPoint>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleMarker {
    pub label: String,
    pub log10: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReverseLog {
    pub input: f64,
    pub exact_expr: String,
    pub log10_value: f64,
    pub mantissa: f64,
    pub exponent_of_ten: i32,
    pub order_of_magnitude: i32,
    pub scale_markers: Vec<ScaleMarker>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DigitsPayload {
    pub count: u32,
    pub digits: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityPoint {
    pub theta: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityValue {
    pub theta: f64,
    pub real: f64,
    pub imag: f64,
    pub magnitude: f64,
    pub magnitude_plus_one: f64,
    pub distance_to_minus_one: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceResult {
    pub principal: f64,
    pub annual_rate: f64,
    pub years: f64,
    pub periods: u32,
    pub discrete: f64,
    pub continuous: f64,
    pub gap: f64,
    pub present_value: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompoundingPoint {
    pub periods: u32,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShannonPayload {
    pub normalized_probs: Vec<f64>,
    pub nats: f64,
    pub bits: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecayPoint {
    pub t: f64,
    pub n: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecayPreset {
    pub label: String,
    pub half_life_years: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackHolePreset {
    pub label: String,
    pub mass_kg: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackHoleMetrics {
    pub mass_kg: f64,
    pub schwarzschild_radius_m: f64,
    pub bekenstein_entropy_kb: f64,
    pub hawking_temperature_k: f64,
    pub evaporation_time_s: f64,
    pub peak_photon_energy_ev: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub input: f64,
    pub power_of_e: PowerOfE,
    pub distance: Distance,
    pub decomposition: Decomposition,
    pub continued_fraction: ContinuedFraction,
    pub natural: Vec<NaturalRelation>,
    pub compatibility: Compatibility,
    pub gravity: GravityField,
    pub explain: BTreeMap<String, String>,
}

impl Analysis {
    fn build(input: f64) -> Result<Self, String> {
        core::validate_positive(input)?;

        let power_of_e = build_power_of_e(input);
        let distance = distance_from_e(input);
        let nearest_e_power = nearest_e_power(input);
        let decomposition = build_decomposition(input, nearest_e_power.clone());
        let continued_fraction = build_continued_fraction(input);
        let natural = build_natural_relations(input);
        let compatibility = build_compatibility(input, &decomposition, &continued_fraction);
        let gravity = build_gravity_field(input);
        let explain = build_explanations(
            input,
            &power_of_e,
            &distance,
            &decomposition,
            &continued_fraction,
            &natural,
            &compatibility,
        );

        Ok(Self {
            input,
            power_of_e,
            distance,
            decomposition,
            continued_fraction,
            natural,
            compatibility,
            gravity,
            explain,
        })
    }
}

#[wasm_bindgen]
pub fn analyze(x: f64) -> Result<JsValue, JsValue> {
    let analysis = Analysis::build(x).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&analysis)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize analysis: {error}")))
}

#[wasm_bindgen]
pub fn ln(x: f64) -> Result<f64, JsValue> {
    core::validate_positive(x).map_err(|message| JsValue::from_str(&message))?;
    Ok(x.ln())
}

#[wasm_bindgen]
pub fn nearest_e_power_value(x: f64) -> Result<f64, JsValue> {
    core::validate_positive(x).map_err(|message| JsValue::from_str(&message))?;
    Ok(nearest_e_power(x).value)
}

#[wasm_bindgen]
pub fn pull_position(x0: f64, t: f64) -> Result<f64, JsValue> {
    core::validate_positive(x0).map_err(|message| JsValue::from_str(&message))?;
    Ok(core::pull_position(x0, t))
}

#[wasm_bindgen]
pub fn reverse_log(x: f64) -> Result<JsValue, JsValue> {
    let payload = build_reverse_log(x).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize reverse log: {error}")))
}

#[wasm_bindgen]
pub fn sample_exponential(
    n: f64,
    x_min: f64,
    x_max: f64,
    steps: u32,
) -> Result<JsValue, JsValue> {
    let payload = sample_exponential_points(n, x_min, x_max, steps)
        .map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize samples: {error}")))
}

#[wasm_bindgen]
pub fn compute_digits(count: u32) -> Result<JsValue, JsValue> {
    let payload = compute_e_digits(count).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize digits: {error}")))
}

#[wasm_bindgen]
pub fn search_digits(pattern: &str, digits: &str) -> Option<u32> {
    find_digit_pattern(pattern, digits)
}

#[wasm_bindgen]
pub fn sample_unit_circle(steps: u32) -> Result<JsValue, JsValue> {
    let payload =
        sample_unit_circle_points(steps).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize circle samples: {error}")))
}

#[wasm_bindgen]
pub fn identity_value(theta: f64) -> Result<JsValue, JsValue> {
    let payload = identity_state(theta).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize identity value: {error}")))
}

#[wasm_bindgen]
pub fn compound(
    principal: f64,
    annual_rate: f64,
    years: f64,
    periods: u32,
) -> Result<JsValue, JsValue> {
    let payload = compound_result(principal, annual_rate, years, periods)
        .map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize finance result: {error}")))
}

#[wasm_bindgen]
pub fn compounding_convergence(
    rate: f64,
    years: f64,
    max_periods: u32,
) -> Result<JsValue, JsValue> {
    let payload = compounding_convergence_points(rate, years, max_periods)
        .map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload).map_err(|error| {
        JsValue::from_str(&format!("failed to serialize compounding convergence: {error}"))
    })
}

#[wasm_bindgen]
pub fn shannon_entropy(probs: JsValue) -> Result<JsValue, JsValue> {
    let weights: Vec<f64> = serde_wasm_bindgen::from_value(probs)
        .map_err(|error| JsValue::from_str(&format!("invalid entropy inputs: {error}")))?;
    let payload = shannon_entropy_payload(weights).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize entropy payload: {error}")))
}

#[wasm_bindgen]
pub fn boltzmann_entropy(microstates: f64) -> Result<f64, JsValue> {
    boltzmann_entropy_value(microstates).map_err(|message| JsValue::from_str(&message))
}

#[wasm_bindgen]
pub fn decay_curve(
    initial: f64,
    lambda: f64,
    t_end: f64,
    steps: u32,
) -> Result<JsValue, JsValue> {
    let payload = decay_curve_points(initial, lambda, t_end, steps)
        .map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize decay curve: {error}")))
}

#[wasm_bindgen]
pub fn half_life_to_lambda(t_half: f64) -> Result<f64, JsValue> {
    half_life_to_lambda_value(t_half).map_err(|message| JsValue::from_str(&message))
}

#[wasm_bindgen]
pub fn lambda_to_half_life(lambda: f64) -> Result<f64, JsValue> {
    lambda_to_half_life_value(lambda).map_err(|message| JsValue::from_str(&message))
}

#[wasm_bindgen]
pub fn decay_presets() -> Result<JsValue, JsValue> {
    let payload = build_decay_presets();
    serde_wasm_bindgen::to_value(&payload)
        .map_err(|error| JsValue::from_str(&format!("failed to serialize decay presets: {error}")))
}

#[wasm_bindgen]
pub fn black_hole_metrics_value(mass_kg: f64) -> Result<JsValue, JsValue> {
    let payload = black_hole_metrics(mass_kg).map_err(|message| JsValue::from_str(&message))?;
    serde_wasm_bindgen::to_value(&payload).map_err(|error| {
        JsValue::from_str(&format!("failed to serialize black hole metrics: {error}"))
    })
}

#[wasm_bindgen]
pub fn black_hole_presets_value() -> Result<JsValue, JsValue> {
    let payload = black_hole_presets();
    serde_wasm_bindgen::to_value(&payload).map_err(|error| {
        JsValue::from_str(&format!("failed to serialize black hole presets: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_analysis_for_reference_number() {
        let analysis = Analysis::build(137.0).expect("137 should be analyzable");

        assert_eq!(analysis.input, 137.0);
        assert!((analysis.power_of_e.exponent - 4.919_980_9).abs() < 1e-6);
        assert_eq!(analysis.natural.len(), 5);
        assert!(analysis.compatibility.score >= 70);
        assert!(!analysis.gravity.path.is_empty());
    }

    #[test]
    fn rejects_non_positive_values() {
        let error = Analysis::build(0.0).expect_err("zero should fail");
        assert!(error.contains("greater than zero"));
    }
}
