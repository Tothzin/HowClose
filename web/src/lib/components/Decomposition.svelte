<script lang="ts">
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		decomposition,
		showExplanation = false,
		explanation = ''
	}: {
		decomposition: Analysis['decomposition'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();
</script>

<SectionCard
	kicker="III."
	title="Decompose the number using e"
	{showExplanation}
	{explanation}
	accent="rose"
>
	<div class="stacked-readout">
		<div>
			<p class="metric-label">Closest pure e-power</p>
			<p class="readout-line">
				e<sup>{decomposition.nearestEPower.k}</sup> = {formatNumber(decomposition.nearestEPower.value, 2)}
			</p>
			<p class="metric-note">
				residual {formatPrecise(decomposition.nearestEPower.residual, 4)}
			</p>
		</div>

		<div>
			<p class="metric-label">Best simple expression</p>
			<p class="readout-line">{formatNumber(decomposition.linearCombo.a, 0)}e with offset {formatNumber(decomposition.linearCombo.b, 2)}</p>
			<p class="metric-note">{decomposition.linearCombo.expr}</p>
		</div>

		<div>
			<p class="metric-label">Exotic cabinet</p>
			<ul class="formula-list">
				{#each decomposition.exotic as approximation}
					<li>
						<span>{approximation.expr}</span>
						<span>{formatNumber(approximation.value, 3)}</span>
						<span>residual {formatPrecise(approximation.residual, 4)}</span>
					</li>
				{/each}
			</ul>
		</div>
	</div>
</SectionCard>
