<script lang="ts">
	import { onMount } from 'svelte';

	import CurvePlot from '$lib/components/playground/CurvePlot.svelte';
	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber } from '$lib/format';
	import type { CurvePoint } from '$lib/types';
	import { sampleExponential, warmEngine } from '$lib/wasm';

	let n = $state(1);
	let showDerivative = $state(true);
	let showIntegral = $state(true);
	let samples = $state<CurvePoint[]>([]);
	let loading = $state(true);

	async function refresh() {
		loading = true;
		samples = await sampleExponential(n, -2.5, 2.5, 120);
		loading = false;
	}

	onMount(() => {
		void warmEngine().then(refresh);
	});

	$effect(() => {
		n;
		void refresh();
	});
</script>

<svelte:head>
	<title>Room 5: The self-deriving function</title>
</svelte:head>

<RoomShell
	kicker="Room 5"
	title="The self-deriving function"
	subtitle="A place to drag the multiplier and watch the scaled exponential remain itself under both differentiation and integration."
	accent="room-play"
>
	<div class="page-shell room-page">
		<section class="playground-shell">
			<div class="playground-controls section-card violet">
				<p class="eyebrow">Interactive controls</p>
				<label class="slider-label">
					<span>Multiplier n</span>
					<input
						type="range"
						min="-5"
						max="5"
						step="0.1"
						bind:value={n}
					/>
				</label>
				<div class="hero-equation">
					<MathText latex={`${formatNumber(n, 1)}e^x`} display={true} />
				</div>

				<div class="toggle-row">
					<label><input type="checkbox" bind:checked={showDerivative} /> derivative</label>
					<label><input type="checkbox" bind:checked={showIntegral} /> integral (+ C)</label>
				</div>

				<div class="formula-stack">
					<p class="metric-label">Derivative</p>
					<div class="readout-line">
						<MathText
							latex={`\\frac{d}{dx}\\left(${formatNumber(n, 1)}e^x\\right)=${formatNumber(n, 1)}e^x`}
						/>
					</div>
					<p class="metric-label">Integral</p>
					<div class="readout-line">
						<MathText latex={`\\int ${formatNumber(n, 1)}e^x\\,dx=${formatNumber(n, 1)}e^x+C`} />
					</div>
				</div>
				<MathNote>
					<p>
						Because <MathText latex={'\\frac{d}{dx}e^x=e^x'} />, multiplying by a constant
						n does not change the shape: <MathText latex={'\\frac{d}{dx}(ne^x)=ne^x'} />.
						Integration returns the same curve family up to an additive constant C.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Graph explorer</p>
				<p class="section-copy">
					The gold curve is the original function. Cyan traces the derivative; rose traces
					the integral shifted upward by a visible constant so you can see the family
					resemblance.
				</p>
				{#if samples.length > 1 && !loading}
					<CurvePlot {samples} {showDerivative} {showIntegral} />
				{:else}
					<p class="metric-note">Sampling the curve...</p>
				{/if}
				<MathNote>
					<p>
						The three plotted curves differ only by calculus bookkeeping. The derivative
						sits directly on top of the original, while the integral is the same exponential
						shape shifted by the chosen constant.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
