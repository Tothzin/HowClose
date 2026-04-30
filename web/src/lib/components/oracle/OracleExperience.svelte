<script lang="ts">
	import { onMount } from 'svelte';

	import Compatibility from '$lib/components/Compatibility.svelte';
	import ContinuedFraction from '$lib/components/ContinuedFraction.svelte';
	import Decomposition from '$lib/components/Decomposition.svelte';
	import DistanceFromE from '$lib/components/DistanceFromE.svelte';
	import GravityGraph from '$lib/components/GravityGraph.svelte';
	import NaturalRelations from '$lib/components/NaturalRelations.svelte';
	import NumberInput from '$lib/components/NumberInput.svelte';
	import PowerOfE from '$lib/components/PowerOfE.svelte';
	import { inputValue } from '$lib/stores/input';
	import { showExplanation } from '$lib/stores/settings';
	import type { Analysis } from '$lib/types';
	import { analyzeNumber, warmEngine } from '$lib/wasm';

	let analysis = $state<Analysis | null>(null);
	let loading = $state(true);
	let error = $state<string | null>(null);
	let requestId = 0;
	let debounceTimer: ReturnType<typeof setTimeout> | null = null;

	function handleInput(nextValue: string) {
		inputValue.set(nextValue);
		schedule(nextValue);
	}

	function schedule(raw: string) {
		if (debounceTimer) clearTimeout(debounceTimer);
		debounceTimer = setTimeout(() => {
			void runAnalysis(raw);
		}, 140);
	}

	async function runAnalysis(raw: string) {
		const nextValue = Number(raw);

		if (!raw.trim() || !Number.isFinite(nextValue) || nextValue <= 0) {
			error = 'Enter a finite number greater than zero.';
			loading = false;
			return;
		}

		const activeRequest = ++requestId;
		loading = true;
		error = null;

		try {
			const nextAnalysis = await analyzeNumber(nextValue);
			if (activeRequest !== requestId) return;
			analysis = nextAnalysis;
		} catch (caught) {
			if (activeRequest !== requestId) return;
			error = caught instanceof Error ? caught.message : String(caught);
		} finally {
			if (activeRequest === requestId) {
				loading = false;
			}
		}
	}

	onMount(() => {
		void warmEngine().then(() => runAnalysis($inputValue));

		return () => {
			if (debounceTimer) clearTimeout(debounceTimer);
		};
	});
</script>

<div class={`page-shell room-page ${$showExplanation ? 'showing-math' : ''}`}>
	{#if $showExplanation}
		<div class="math-banner">
			<p class="eyebrow">Mathematical annotations enabled</p>
			<p>
				Each section now expands with the real derivation, the actual formula being used, and
				why the joke is not entirely a joke.
			</p>
		</div>
	{/if}

	<NumberInput value={$inputValue} busy={loading} {error} onChange={handleInput} />

	{#if analysis}
		<GravityGraph gravity={analysis.gravity} input={analysis.input} />

		<div class="sections-shell">
			<PowerOfE
				input={analysis.input}
				powerOfE={analysis.powerOfE}
				showExplanation={$showExplanation}
				explanation={analysis.explain.powerOfE}
			/>
			<DistanceFromE
				distance={analysis.distance}
				showExplanation={$showExplanation}
				explanation={analysis.explain.distance}
			/>
			<Decomposition
				decomposition={analysis.decomposition}
				showExplanation={$showExplanation}
				explanation={analysis.explain.decomposition}
			/>
			<ContinuedFraction
				continuedFraction={analysis.continuedFraction}
				showExplanation={$showExplanation}
				explanation={analysis.explain.continuedFraction}
			/>
			<NaturalRelations
				natural={analysis.natural}
				showExplanation={$showExplanation}
				explanation={analysis.explain.natural}
			/>
			<Compatibility
				compatibility={analysis.compatibility}
				showExplanation={$showExplanation}
				explanation={analysis.explain.compatibility}
			/>
		</div>
	{:else if !loading}
		<section class="empty-state">
			<p>The oracle is waiting for a finite positive number.</p>
		</section>
	{/if}
</div>
