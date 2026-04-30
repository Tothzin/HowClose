<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { DecayPoint, DecayPreset } from '$lib/types';
	import { decayCurve, getDecayPresets, halfLifeToLambda, lambdaToHalfLife, warmEngine } from '$lib/wasm';

	let initial = $state(1000);
	let halfLife = $state(30.17);
	let lambdaValue = $state(Math.LN2 / 30.17);
	let observationTime = $state(15);
	let useLambda = $state(false);
	let presets = $state<DecayPreset[]>([]);
	let curve = $state<DecayPoint[]>([]);

	const activeLambda = $derived(useLambda ? lambdaValue : Math.LN2 / halfLife);
	const activeHalfLife = $derived(useLambda ? Math.LN2 / lambdaValue : halfLife);
	const remaining = $derived(initial * Math.exp(-activeLambda * observationTime));
	const horizon = $derived(Math.max(observationTime * 1.4, activeHalfLife * 4));

	function curvePath(points: DecayPoint[]) {
		if (points.length < 2) return '';
		const width = 560;
		const height = 260;
		const maxN = Math.max(...points.map((point) => point.n));
		const maxT = Math.max(...points.map((point) => point.t));
		return points
			.map((point, index) => {
				const x = 20 + (point.t / Math.max(1e-9, maxT)) * (width - 40);
				const y = height - 20 - (point.n / Math.max(1e-9, maxN)) * (height - 40);
				return `${index === 0 ? 'M' : 'L'} ${x} ${y}`;
			})
			.join(' ');
	}

	async function refresh() {
		if (!useLambda) {
			lambdaValue = await halfLifeToLambda(halfLife);
		} else {
			halfLife = await lambdaToHalfLife(lambdaValue);
		}
		curve = await decayCurve(initial, activeLambda, horizon, 120);
	}

	function selectPreset(preset: DecayPreset) {
		halfLife = preset.halfLifeYears;
		observationTime = preset.halfLifeYears;
		useLambda = false;
	}

	onMount(() => {
		void warmEngine().then(async () => {
			presets = await getDecayPresets();
			await refresh();
		});
	});

	$effect(() => {
		initial;
		halfLife;
		lambdaValue;
		observationTime;
		useLambda;
		if (!presets.length) return;
		void refresh();
	});

	const path = $derived(curvePath(curve));
	const observationX = $derived(20 + (observationTime / Math.max(1e-9, horizon)) * (560 - 40));
	const observationY = $derived(260 - 20 - (remaining / Math.max(1e-9, initial)) * (260 - 40));
</script>

<svelte:head>
	<title>Room 10: e in radioactive decay</title>
</svelte:head>

<RoomShell
	kicker="Room 10"
	title="e in radioactive decay"
	subtitle="A chamber for half-lives, decay constants, and the reason unstable populations shrink with the same exponential grammar that money uses to grow."
	accent="room-decay"
>
	<div class="page-shell room-page">
		<section class="identity-grid">
			<div class="section-card gold">
				<p class="eyebrow">Half-life console</p>
				<div class="toggle-row">
					<label><input type="checkbox" bind:checked={useLambda} /> parameterize by λ</label>
				</div>
				<label class="slider-label">
					<span>Initial population N₀ = {formatNumber(initial, 0)}</span>
					<input type="range" min="100" max="10000" step="10" bind:value={initial} />
				</label>

				{#if useLambda}
					<label class="slider-label">
						<span>Decay constant λ = {formatPrecise(lambdaValue, 4)} / year</span>
						<input type="range" min="0.0001" max="2" step="0.0001" bind:value={lambdaValue} />
					</label>
				{:else}
					<label class="slider-label">
						<span>Half-life = {formatNumber(halfLife, 3)} years</span>
						<input type="range" min="0.02" max="6000" step="0.02" bind:value={halfLife} />
					</label>
				{/if}

				<label class="slider-label">
					<span>Observation time = {formatNumber(observationTime, 2)} years</span>
					<input type="range" min="0" max={Math.max(1, horizon)} step="0.1" bind:value={observationTime} />
				</label>

				<div class="metric-grid">
					<article>
						<p class="metric-label">Remaining N(t)</p>
						<p class="metric-value">{formatNumber(remaining, 2)}</p>
					</article>
					<article>
						<p class="metric-label">λ</p>
						<p class="metric-value">{formatPrecise(activeLambda, 5)}</p>
					</article>
					<article>
						<p class="metric-label">t₁/₂</p>
						<p class="metric-value">{formatNumber(activeHalfLife, 3)} years</p>
					</article>
				</div>

				<div class="preset-row">
					{#each presets as preset}
						<button type="button" onclick={() => selectPreset(preset)}>{preset.label}</button>
					{/each}
				</div>

				<MathNote>
					<p>
						The differential equation is <MathText latex={'\\frac{dN}{dt}=-\\lambda N'} />, whose
						solution is <MathText latex={'N(t)=N_0e^{-\\lambda t}'} />. Half-life is just a
						friendlier reparameterization, related by
						<MathText latex={'t_{1/2}=\\frac{\\ln(2)}{\\lambda}'} />.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Decay curve</p>
				<svg viewBox="0 0 560 260" class="decay-plot">
					<line x1="20" y1="240" x2="540" y2="240" class="axis" />
					<line x1="20" y1="20" x2="20" y2="240" class="axis" />
					<path d={path} class="curve curve-base" />
					<circle cx={observationX} cy={observationY} r="6" class="identity-active" />
				</svg>
				<p class="metric-note">
					At {formatNumber(observationTime, 2)} years, the sample has decayed to
					{' '}{formatPrecise((remaining / initial) * 100, 2)}% of its starting value.
				</p>
				<MathNote>
					<p>
						The point marker sits on the exact exponential solution, not a simulation. A
						constant probability of decay per unit time is precisely what produces the
						exponential curve.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
