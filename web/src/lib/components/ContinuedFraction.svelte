<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		continuedFraction,
		showExplanation = false,
		explanation = ''
	}: {
		continuedFraction: Analysis['continuedFraction'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();

	function continuedExprToLatex(expr: string) {
		const rationalMatch = expr.match(/^([-\d]+)\/([-\d]+)$/);
		if (rationalMatch) {
			const [, numerator, denominator] = rationalMatch;
			return `\\frac{${numerator}}{${denominator}}`;
		}

		if (!expr.includes('e^')) {
			return expr;
		}

		const match = expr.match(/^\(([-\d]+)\/([-\d]+)\) \* e\^([-\d]+)$/);
		if (!match) return expr;

		const [, numerator, denominator, power] = match;
		return `\\left(\\frac{${numerator}}{${denominator}}\\right)e^{${power}}`;
	}
</script>

<SectionCard
	kicker="IV."
	title="Continued-fraction relation"
	{showExplanation}
	{explanation}
	accent="teal"
>
	<div class="hero-equation">
		<MathText latex={continuedExprToLatex(continuedFraction.bestMatch.expr)} display={true} />
	</div>
	<p class="section-copy">
		Closest rational-flavored approximation using Euler’s continued fraction, discovered after
		{formatNumber(continuedFraction.termsNeeded, 0)} convergent terms.
	</p>

	<div class="cf-grid">
		<div>
			<p class="metric-label">Residual</p>
			<p class="metric-value">{formatPrecise(continuedFraction.bestMatch.residual, 5)}</p>
		</div>
		<div>
			<p class="metric-label">Nearby convergents of e</p>
			<ul class="formula-list compact">
				{#each continuedFraction.convergents.slice(0, 6) as convergent}
					<li>
						<span>{convergent.p}/{convergent.q}</span>
						<span>{formatNumber(convergent.value, 6)}</span>
					</li>
				{/each}
			</ul>
		</div>
	</div>
</SectionCard>
