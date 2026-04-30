<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import { formatPrecise } from '$lib/format';
	import type { Analysis } from '$lib/types';
	import SectionCard from './SectionCard.svelte';

	let {
		input,
		powerOfE,
		showExplanation = false,
		explanation = ''
	}: {
		input: number;
		powerOfE: Analysis['powerOfE'];
		showExplanation?: boolean;
		explanation?: string;
	} = $props();
</script>

<SectionCard
	kicker="I."
	title="Everything is secretly a power of e"
	{showExplanation}
	{explanation}
	accent="gold"
>
	<div class="hero-equation">
		<MathText
			latex={`${formatPrecise(input, 3)}=e^{${formatPrecise(powerOfE.exponent)}}`}
			display={true}
		/>
	</div>
	<p class="section-copy">
		The oracle rewrites your number in its inevitable exponential form. The disguise is gone;
		the exponent remains.
	</p>
</SectionCard>
