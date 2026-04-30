<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';

	let { x0 = 0 }: { x0?: number } = $props();

	const width = 860;
	const height = 360;
	const padding = 34;
	const xMin = -2;
	const xMax = 2;
	const samples = Array.from({ length: 100 }, (_, index) => {
		const x = xMin + ((xMax - xMin) * index) / 99;
		return { x, y: Math.exp(x) };
	});

	let activeX = $state(0);
	let svg: SVGSVGElement | null = null;
	let dragging = $state(false);

	const yAt = $derived(Math.exp(activeX));
	const slopeAt = $derived(Math.exp(activeX));

	function sx(x: number) {
		return padding + ((x - xMin) / (xMax - xMin)) * (width - padding * 2);
	}

	function sy(y: number) {
		const yMin = 0;
		const yMax = Math.exp(xMax);
		return height - padding - ((y - yMin) / (yMax - yMin)) * (height - padding * 2);
	}

	function curvePath() {
		return samples
			.map((sample, index) => `${index === 0 ? 'M' : 'L'} ${sx(sample.x)} ${sy(sample.y)}`)
			.join(' ');
	}

	const tangentPath = $derived.by(() => {
		const leftX = xMin;
		const rightX = xMax;
		const leftY = yAt + slopeAt * (leftX - activeX);
		const rightY = yAt + slopeAt * (rightX - activeX);

		return `M ${sx(leftX)} ${sy(leftY)} L ${sx(rightX)} ${sy(rightY)}`;
	});

	function updateFromPointer(clientX: number) {
		if (!svg) return;
		const rect = svg.getBoundingClientRect();
		const ratio = (clientX - rect.left - padding) / (rect.width - padding * 2);
		activeX = xMin + Math.min(1, Math.max(0, ratio)) * (xMax - xMin);
	}
</script>

<div class="witness-shell">
	<svg
		bind:this={svg}
		viewBox={`0 0 ${width} ${height}`}
		role="img"
		aria-label="Interactive derivative witness"
		onpointerdown={(event) => {
			dragging = true;
			updateFromPointer(event.clientX);
		}}
		onpointermove={(event) => {
			if (dragging) updateFromPointer(event.clientX);
		}}
		onpointerup={() => (dragging = false)}
		onpointerleave={() => (dragging = false)}
	>
		<line x1={padding} y1={height - padding} x2={width - padding} y2={height - padding} class="axis" />
		<line x1={padding} y1={padding} x2={padding} y2={height - padding} class="axis" />
		<path d={curvePath()} class="curve curve-base" />
		<path d={tangentPath} class="curve witness-tangent" />
		<circle cx={sx(activeX)} cy={sy(yAt)} r="8" class="witness-point" />
	</svg>

	<div class="metric-grid">
		<article>
			<p class="metric-label">x</p>
			<p class="metric-value">{activeX.toFixed(3)}</p>
		</article>
		<article>
			<p class="metric-label"><MathText latex={'e^x'} /></p>
			<p class="metric-value">{yAt.toFixed(4)}</p>
		</article>
		<article>
			<p class="metric-label">Slope at x</p>
			<p class="metric-value">{slopeAt.toFixed(4)}</p>
		</article>
	</div>
</div>
