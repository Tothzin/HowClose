export type PowerOfE = {
	exponent: number;
};

export type Distance = {
	diff: number;
	ratio: number;
	logDistance: number;
};

export type NearestEPower = {
	k: number;
	value: number;
	residual: number;
};

export type LinearCombo = {
	a: number;
	b: number;
	expr: string;
	residual: number;
};

export type Approximation = {
	expr: string;
	value: number;
	residual: number;
};

export type Decomposition = {
	nearestEPower: NearestEPower;
	linearCombo: LinearCombo;
	exotic: Approximation[];
};

export type Convergent = {
	p: number;
	q: number;
	value: number;
	terms: number;
};

export type ContinuedMatch = {
	p: number;
	q: number;
	kPower: number;
	expr: string;
	residual: number;
};

export type ContinuedFraction = {
	convergents: Convergent[];
	bestMatch: ContinuedMatch;
	termsNeeded: number;
};

export type NaturalRelation = {
	id: string;
	label: string;
	formula: string;
	value: number;
	explanation: string;
};

export type Compatibility = {
	score: number;
	breakdown: {
		exponential: number;
		logarithmic: number;
		transcendental: number;
	};
	verdict: string;
};

export type GravityGuide = {
	label: string;
	offset: number;
	emphasized: boolean;
};

export type GravityPoint = {
	t: number;
	x: number;
	y: number;
	size: number;
	opacity: number;
};

export type GravityField = {
	startOffset: number;
	guides: GravityGuide[];
	path: GravityPoint[];
};

export type ScaleMarker = {
	label: string;
	log10: number;
};

export type ReverseLog = {
	input: number;
	exactExpr: string;
	log10Value: number;
	mantissa: number;
	exponentOfTen: number;
	orderOfMagnitude: number;
	scaleMarkers: ScaleMarker[];
};

export type CurvePoint = {
	x: number;
	y: number;
};

export type DigitsPayload = {
	count: number;
	digits: string;
};

export type IdentityPoint = {
	theta: number;
	x: number;
	y: number;
};

export type IdentityValue = {
	theta: number;
	real: number;
	imag: number;
	magnitude: number;
	magnitudePlusOne: number;
	distanceToMinusOne: number;
};

export type FinanceResult = {
	principal: number;
	annualRate: number;
	years: number;
	periods: number;
	discrete: number;
	continuous: number;
	gap: number;
	presentValue: number;
};

export type CompoundingPoint = {
	periods: number;
	value: number;
};

export type ShannonPayload = {
	normalizedProbs: number[];
	nats: number;
	bits: number;
};

export type DecayPoint = {
	t: number;
	n: number;
};

export type DecayPreset = {
	label: string;
	halfLifeYears: number;
};

export type BlackHolePreset = {
	label: string;
	massKg: number;
};

export type BlackHoleMetrics = {
	massKg: number;
	schwarzschildRadiusM: number;
	bekensteinEntropyKb: number;
	hawkingTemperatureK: number;
	evaporationTimeS: number;
	peakPhotonEnergyEv: number;
};

export type Analysis = {
	input: number;
	powerOfE: PowerOfE;
	distance: Distance;
	decomposition: Decomposition;
	continuedFraction: ContinuedFraction;
	natural: NaturalRelation[];
	compatibility: Compatibility;
	gravity: GravityField;
	explain: Record<string, string>;
};
