<script lang="ts">
	import MathNote from '$lib/components/museum/MathNote.svelte';

	let {
		kicker,
		title,
		explanation = null,
		showExplanation = false,
		accent = '',
		children
	}: {
		kicker: string;
		title: string;
		explanation?: string | null;
		showExplanation?: boolean;
		accent?: string;
		children?: import('svelte').Snippet;
	} = $props();
</script>

<section class={`section-card ${accent} ${showExplanation ? 'explaining' : ''}`}>
	<header>
		<p class="kicker">{kicker}</p>
		<h2>{title}</h2>
	</header>

	<div class="section-body">
		{@render children?.()}
	</div>

	{#if showExplanation && explanation}
		<MathNote>
			<p>{explanation}</p>
		</MathNote>
	{/if}
</section>
