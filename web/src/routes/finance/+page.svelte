<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { CompoundingPoint, FinanceResult } from '$lib/types';
	import { compoundFinance, compoundingConvergence, warmEngine } from '$lib/wasm';

	let principal = $state(1000);
	let ratePercent = $state(5);
	let years = $state(10);
	let periods = $state(12);
	let finance = $state<FinanceResult | null>(null);
	let convergence = $state<CompoundingPoint[]>([]);

	const rate = $derived(ratePercent / 100);
	const continuousFactor = $derived(Math.exp(rate * years));
	const plottedValues = $derived(convergence.map((point) => principal * point.value));

	function pathFromValues(values: number[]) {
		if (values.length < 2) return '';
		const min = Math.min(...values);
		const max = Math.max(...values);
		const width = 560;
		const height = 240;
		return values
			.map((value, index) => {
				const x = 20 + (index / (values.length - 1)) * (width - 40);
				const y =
					height - 20 - ((value - min) / Math.max(1e-9, max - min || 1)) * (height - 40);
				return `${index === 0 ? 'M' : 'L'} ${x} ${y}`;
			})
			.join(' ');
	}

	async function refresh() {
		finance = await compoundFinance(principal, rate, years, periods);
		convergence = await compoundingConvergence(rate, years, 120);
	}

	onMount(() => {
		void warmEngine().then(refresh);
	});

	$effect(() => {
		principal;
		rate;
		years;
		periods;
		void refresh();
	});

	const convergencePath = $derived(pathFromValues(plottedValues));
	const continuousY = $derived.by(() => {
		if (!plottedValues.length) return 0;
		const min = Math.min(...plottedValues);
		const max = Math.max(...plottedValues);
		const target = principal * continuousFactor;
		return 240 - 20 - ((target - min) / Math.max(1e-9, max - min || 1)) * (240 - 40);
	});
</script>

<svelte:head>
	<title>Room 8: e in finance</title>
</svelte:head>

<RoomShell
	kicker="Room 8"
	title="e in finance"
	subtitle="A room for compounding, discounting, and the quiet way the exponential sneaks into every sufficiently patient balance sheet."
	accent="room-finance"
>
	<div class="page-shell room-page">
		<section class="identity-grid">
			<div class="section-card gold">
				<p class="eyebrow">Compound-interest console</p>
				<label class="slider-label">
					<span>Principal = ${formatNumber(principal, 0)}</span>
					<input type="range" min="100" max="100000" step="100" bind:value={principal} />
				</label>
				<label class="slider-label">
					<span>Annual rate = {formatNumber(ratePercent, 2)}%</span>
					<input type="range" min="0" max="20" step="0.25" bind:value={ratePercent} />
				</label>
				<label class="slider-label">
					<span>Years = {formatNumber(years, 1)}</span>
					<input type="range" min="0.5" max="40" step="0.5" bind:value={years} />
				</label>
				<label class="slider-label">
					<span>Discrete periods per year = {periods}</span>
					<input type="range" min="1" max="365" step="1" bind:value={periods} />
				</label>

				{#if finance}
					<div class="metric-grid">
						<article>
							<p class="metric-label">Discrete payoff</p>
							<p class="metric-value">${formatNumber(finance.discrete, 2)}</p>
						</article>
						<article>
							<p class="metric-label">Continuous payoff</p>
							<p class="metric-value">${formatNumber(finance.continuous, 2)}</p>
						</article>
						<article>
							<p class="metric-label"><MathText latex={'e^{rt}'} /></p>
							<p class="metric-value">${formatNumber(finance.gap, 4)}</p>
						</article>
					</div>

					<div class="formula-stack">
						<p class="metric-label">Present-value flip</p>
						<p class="readout-line">
							If ${formatNumber(principal, 0)} were your future amount, continuous discounting
							gives ${formatNumber(finance.presentValue, 2)} today.
						</p>
					</div>
				{/if}

				<MathNote>
					<p>
						Discrete compounding is
						<MathText latex={'P\\left(1+\\frac{r}{n}\\right)^{nt}'} />. Letting n grow without
						bound turns the bracket into <MathText latex={'e^{rt}'} />, which is why
						continuous-growth models in finance naturally use the exponential.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Frequency convergence</p>
				<p class="section-copy">
					As compounding frequency rises, the discrete curve climbs toward the continuous
					reference line and then nearly stops moving.
				</p>
				<svg viewBox="0 0 560 240" class="convergence-plot">
					<line x1="20" y1="220" x2="540" y2="220" class="axis" />
					<line x1="20" y1="20" x2="20" y2="220" class="axis" />
					<path d={convergencePath} class="curve curve-base" />
					<line x1="20" x2="540" y1={continuousY} y2={continuousY} class="curve curve-derivative" />
				</svg>
				<p class="metric-note">
					Continuous target: ${formatNumber(principal * continuousFactor, 2)} =
					<MathText latex={'Pe^{rt}'} />
				</p>
				<MathNote>
					<p>
						The convergence plot is the limit in motion. Increasing the number of discrete
						steps makes the factor
						<MathText latex={'\\left(1+\\frac{r}{n}\\right)^{nt}'} /> approach the single
						smooth exponential <MathText latex={'e^{rt}'} />.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
