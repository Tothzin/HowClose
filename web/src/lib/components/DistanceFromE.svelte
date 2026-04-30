<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		distance,
		showExplanation = false,
		explanation = ''
	}: {
		distance: Analysis['distance'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();
</script>

<SectionCard
	kicker="II."
	title="Measure the distance from e"
	{showExplanation}
	{explanation}
	accent="indigo"
>
	<div class="metric-grid">
		<article>
			<p class="metric-label">
				Difference
				<span class="metric-formula"><MathText latex={'x-e'} /></span>
			</p>
			<p class="metric-value">{formatNumber(distance.diff, 2)}</p>
			<p class="metric-note">units away from e</p>
		</article>
		<article>
			<p class="metric-label">
				Ratio
				<span class="metric-formula"><MathText latex={'\\frac{x}{e}'} /></span>
			</p>
			<p class="metric-value">{formatNumber(distance.ratio, 2)}x</p>
			<p class="metric-note">how many e's fit inside</p>
		</article>
		<article>
			<p class="metric-label">
				Log distance
				<span class="metric-formula"><MathText latex={'\\ln(x)-1'} /></span>
			</p>
			<p class="metric-value">{formatPrecise(distance.logDistance)}</p>
			<p class="metric-note">distance on a logarithmic stage</p>
		</article>
	</div>
</SectionCard>
