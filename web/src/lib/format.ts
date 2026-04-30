export function formatNumber(value: number, digits = 2): string {
	if (!Number.isFinite(value)) return 'not finite';
	return new Intl.NumberFormat('en-US', {
		maximumFractionDigits: digits,
		minimumFractionDigits: 0
	}).format(value);
}

export function formatPrecise(value: number, digits = 5): string {
	if (!Number.isFinite(value)) return 'not finite';
	return value.toFixed(digits);
}

export function signed(value: number, digits = 2): string {
	const rendered = formatNumber(Math.abs(value), digits);
	return value >= 0 ? `+${rendered}` : `-${rendered}`;
}

export function percent(value: number): string {
	return `${Math.round(value)}%`;
}

export function scientific(mantissa: number, exponent: number, digits = 3): string {
	return `${mantissa.toFixed(digits)} × 10^${exponent}`;
}
