<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import { formatNumber } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		natural,
		showExplanation = false,
		explanation = ''
	}: {
		natural: Analysis['natural'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();

	function formulaToLatex(id: string, fallback: string) {
		switch (id) {
			case 'growth':
				return 'e^t=x';
			case 'decay':
				return 'xe^{-t}=1';
			case 'ode':
				return "y'=y,\\ y(0)=1";
			case 'entropy':
				return '\\log_2(x)=\\frac{\\ln(x)}{\\ln(2)}';
			case 'stirling':
				return 'n!\\approx\\sqrt{2\\pi n}\\left(\\frac{n}{e}\\right)^n';
			case 'poisson':
				return 'P(X=k)=e^{-\\lambda}\\frac{\\lambda^k}{k!}';
			default:
				return fallback;
		}
	}
</script>

<SectionCard
	kicker="V."
	title="Natural relationships involving e"
	{showExplanation}
	{explanation}
	accent="silver"
>
	<div class="relations-list">
		{#each natural as relation}
			<article>
				<p class="metric-label">{relation.label}</p>
				<p class="metric-value">{formatNumber(relation.value, 5)}</p>
				<p class="metric-note">
					<MathText latex={formulaToLatex(relation.id, relation.formula)} />
				</p>
				{#if showExplanation}
					<p class="relation-copy">{relation.explanation}</p>
				{/if}
			</article>
		{/each}
	</div>
</SectionCard>
