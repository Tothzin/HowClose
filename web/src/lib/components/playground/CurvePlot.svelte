<script lang="ts">
	import type { CurvePoint } from '$lib/types';

	let {
		samples,
		showDerivative = true,
		showIntegral = true
	}: {
		samples: CurvePoint[];
		showDerivative?: boolean;
		showIntegral?: boolean;
	} = $props();

	const width = 900;
	const height = 420;
	const padding = 34;
	const integralOffset = 1.2;

	const xMin = $derived(samples[0]?.x ?? -2);
	const xMax = $derived(samples[samples.length - 1]?.x ?? 2);
	const yMin = $derived(
		Math.min(
			...samples.map((sample) => sample.y),
			...(showIntegral ? samples.map((sample) => sample.y + integralOffset) : [0])
		)
	);
	const yMax = $derived(
		Math.max(
			...samples.map((sample) => sample.y),
			...(showIntegral ? samples.map((sample) => sample.y + integralOffset) : [0])
		)
	);

	function sx(x: number) {
		return padding + ((x - xMin) / (xMax - xMin || 1)) * (width - padding * 2);
	}

	function sy(y: number) {
		return height - padding - ((y - yMin) / (yMax - yMin || 1)) * (height - padding * 2);
	}

	function pathFor(values: number[]) {
		return values
			.map((value, index) => `${index === 0 ? 'M' : 'L'} ${sx(samples[index].x)} ${sy(value)}`)
			.join(' ');
	}

	const basePath = $derived(pathFor(samples.map((sample) => sample.y)));
	const integralPath = $derived(pathFor(samples.map((sample) => sample.y + integralOffset)));
</script>

<div class="curve-plot">
	<svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Exponential playground chart">
		<line x1={padding} y1={height - padding} x2={width - padding} y2={height - padding} class="axis" />
		<line x1={padding} y1={padding} x2={padding} y2={height - padding} class="axis" />

		<path d={basePath} class="curve curve-base" />
		{#if showDerivative}
			<path d={basePath} class="curve curve-derivative" />
		{/if}
		{#if showIntegral}
			<path d={integralPath} class="curve curve-integral" />
		{/if}
	</svg>
</div>
