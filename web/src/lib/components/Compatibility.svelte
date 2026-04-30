<script lang="ts">
	import { percent } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		compatibility,
		showExplanation = false,
		explanation = ''
	}: {
		compatibility: Analysis['compatibility'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();
</script>

<SectionCard
	kicker="VI."
	title="How related to e is your number?"
	{showExplanation}
	{explanation}
	accent="violet"
>
	<div class="compatibility-shell">
		<div class="score-orb">
			<p>e-compatibility</p>
			<strong>{percent(compatibility.score)}</strong>
			<span>{compatibility.verdict}</span>
		</div>

		<div class="breakdown-list">
			<div>
				<span>exponential</span>
				<strong>{percent(compatibility.breakdown.exponential)}</strong>
			</div>
			<div>
				<span>logarithmic</span>
				<strong>{percent(compatibility.breakdown.logarithmic)}</strong>
			</div>
			<div>
				<span>transcendental soulmate</span>
				<strong>{percent(compatibility.breakdown.transcendental)}</strong>
			</div>
		</div>
	</div>
</SectionCard>
