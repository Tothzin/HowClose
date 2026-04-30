<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import type { ReverseLog } from '$lib/types';

	let { payload }: { payload: ReverseLog } = $props();

	const maxLog10 = $derived(
		Math.max(payload.log10Value, ...payload.scaleMarkers.map((marker) => marker.log10)) + 4
	);

	function toPercent(log10: number) {
		return `${(log10 / maxLog10) * 100}%`;
	}
</script>

<div class="log-ruler">
	<div class="log-ruler-track"></div>

	{#each payload.scaleMarkers as marker}
		<div class="log-ruler-marker" style:left={toPercent(marker.log10)}>
			<span class="log-ruler-dot"></span>
			<span class="log-ruler-label">{marker.label}</span>
			<span class="log-ruler-power">
				<MathText latex={`10^{${Math.round(marker.log10)}}`} />
			</span>
		</div>
	{/each}

	<div class="log-ruler-pin" style:left={toPercent(payload.log10Value)}>
		<span class="log-ruler-glow"></span>
		<span class="log-ruler-value">
			<MathText latex={`e^{${payload.input.toFixed(0)}}`} />
		</span>
	</div>
</div>
