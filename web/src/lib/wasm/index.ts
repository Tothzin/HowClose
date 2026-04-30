import type {
	Analysis,
	BlackHoleMetrics,
	BlackHolePreset,
	CompoundingPoint,
	CurvePoint,
	DecayPoint,
	DecayPreset,
	DigitsPayload,
	FinanceResult,
	IdentityPoint,
	IdentityValue,
	ReverseLog,
	ShannonPayload
} from '$lib/types';

type EngineModule = {
	default: (
		input?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module
	) => Promise<unknown>;
	analyze: (x: number) => Analysis;
	reverse_log: (x: number) => ReverseLog;
	sample_exponential: (n: number, xMin: number, xMax: number, steps: number) => CurvePoint[];
	compute_digits: (count: number) => DigitsPayload;
	search_digits: (pattern: string, digits: string) => number | null;
	sample_unit_circle: (steps: number) => IdentityPoint[];
	identity_value: (theta: number) => IdentityValue;
	compound: (principal: number, annualRate: number, years: number, periods: number) => FinanceResult;
	compounding_convergence: (rate: number, years: number, maxPeriods: number) => CompoundingPoint[];
	shannon_entropy: (probs: number[]) => ShannonPayload;
	boltzmann_entropy: (microstates: number) => number;
	decay_curve: (initial: number, lambda: number, tEnd: number, steps: number) => DecayPoint[];
	half_life_to_lambda: (tHalf: number) => number;
	lambda_to_half_life: (lambda: number) => number;
	decay_presets: () => DecayPreset[];
	black_hole_metrics_value: (massKg: number) => BlackHoleMetrics;
	black_hole_presets_value: () => BlackHolePreset[];
	ln: (x: number) => number;
	nearest_e_power_value: (x: number) => number;
	pull_position: (x: number, t: number) => number;
};

let enginePromise: Promise<EngineModule> | null = null;

async function loadEngine(): Promise<EngineModule> {
	if (!enginePromise) {
		enginePromise = (async () => {
			const mod = (await import('./pkg/engine.js')) as unknown as EngineModule;
			await mod.default();
			return mod;
		})();
	}

	return enginePromise;
}

export async function analyzeNumber(input: number): Promise<Analysis> {
	const engine = await loadEngine();
	return engine.analyze(input);
}

export async function analyzeReverseLog(input: number): Promise<ReverseLog> {
	const engine = await loadEngine();
	return engine.reverse_log(input);
}

export async function sampleExponential(
	n: number,
	xMin: number,
	xMax: number,
	steps: number
): Promise<CurvePoint[]> {
	const engine = await loadEngine();
	return engine.sample_exponential(n, xMin, xMax, steps);
}

export async function computeDigits(count: number): Promise<DigitsPayload> {
	const engine = await loadEngine();
	return engine.compute_digits(count);
}

export async function sampleUnitCircle(steps: number): Promise<IdentityPoint[]> {
	const engine = await loadEngine();
	return engine.sample_unit_circle(steps);
}

export async function identityValue(theta: number): Promise<IdentityValue> {
	const engine = await loadEngine();
	return engine.identity_value(theta);
}

export async function compoundFinance(
	principal: number,
	annualRate: number,
	years: number,
	periods: number
): Promise<FinanceResult> {
	const engine = await loadEngine();
	return engine.compound(principal, annualRate, years, periods);
}

export async function compoundingConvergence(
	rate: number,
	years: number,
	maxPeriods: number
): Promise<CompoundingPoint[]> {
	const engine = await loadEngine();
	return engine.compounding_convergence(rate, years, maxPeriods);
}

export async function shannonEntropy(probs: number[]): Promise<ShannonPayload> {
	const engine = await loadEngine();
	return engine.shannon_entropy(probs);
}

export async function boltzmannEntropy(microstates: number): Promise<number> {
	const engine = await loadEngine();
	return engine.boltzmann_entropy(microstates);
}

export async function decayCurve(
	initial: number,
	lambda: number,
	tEnd: number,
	steps: number
): Promise<DecayPoint[]> {
	const engine = await loadEngine();
	return engine.decay_curve(initial, lambda, tEnd, steps);
}

export async function halfLifeToLambda(tHalf: number): Promise<number> {
	const engine = await loadEngine();
	return engine.half_life_to_lambda(tHalf);
}

export async function lambdaToHalfLife(lambda: number): Promise<number> {
	const engine = await loadEngine();
	return engine.lambda_to_half_life(lambda);
}

export async function getDecayPresets(): Promise<DecayPreset[]> {
	const engine = await loadEngine();
	return engine.decay_presets();
}

export async function blackHoleMetrics(massKg: number): Promise<BlackHoleMetrics> {
	const engine = await loadEngine();
	return engine.black_hole_metrics_value(massKg);
}

export async function getBlackHolePresets(): Promise<BlackHolePreset[]> {
	const engine = await loadEngine();
	return engine.black_hole_presets_value();
}

export async function searchDigits(pattern: string, digits: string): Promise<number | null> {
	const engine = await loadEngine();
	return engine.search_digits(pattern, digits);
}

export async function warmEngine(): Promise<void> {
	await loadEngine();
}
