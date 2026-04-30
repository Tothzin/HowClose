<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber } from '$lib/format';
	import type { BlackHoleMetrics, BlackHolePreset } from '$lib/types';
	import { blackHoleMetrics, getBlackHolePresets, warmEngine } from '$lib/wasm';

	let presets = $state<BlackHolePreset[]>([]);
	let massExponent = $state(30);
	let metrics = $state<BlackHoleMetrics | null>(null);

	const massKg = $derived(10 ** massExponent);
	const earthRadiusM = 6.371e6;
	const schwarzschildRadius = $derived(metrics?.schwarzschildRadiusM ?? earthRadiusM);
	const comparisonBase = $derived(Math.max(earthRadiusM, schwarzschildRadius));
	const radiusRatio = $derived(schwarzschildRadius / earthRadiusM);

	function scientificLatex(value: number, digits = 3) {
		if (!Number.isFinite(value) || value <= 0) return '\\text{not finite}';
		const exponent = Math.floor(Math.log10(value));
		return `${(value / 10 ** exponent).toFixed(digits)}\\times 10^{${exponent}}`;
	}

	function visualDiameter(radius: number, largestRadius: number) {
		if (!Number.isFinite(radius) || radius <= 0) return 18;
		const relative = radius / Math.max(largestRadius, 1);
		return Math.max(18, Math.min(220, 220 * relative ** 0.18));
	}

	const earthDiameter = $derived(visualDiameter(earthRadiusM, comparisonBase));
	const holeDiameter = $derived(visualDiameter(schwarzschildRadius, comparisonBase));

	async function refresh() {
		metrics = await blackHoleMetrics(massKg);
	}

	function selectPreset(preset: BlackHolePreset) {
		massExponent = Math.log10(preset.massKg);
	}

	onMount(() => {
		void warmEngine().then(async () => {
			presets = await getBlackHolePresets();
			if (presets[2]) selectPreset(presets[2]);
			await refresh();
		});
	});

	$effect(() => {
		massKg;
		if (!presets.length) return;
		void refresh();
	});
</script>

<svelte:head>
	<title>Room 11: e in black holes</title>
</svelte:head>

<RoomShell
	kicker="Room 11"
	title="e in black holes"
	subtitle="An honest detour into the far edge of the museum, where e appears through entropy, Hawking radiation, and the thermodynamic grammar of horizons."
	accent="room-blackholes"
>
	<div class="page-shell room-page">
		<section class="identity-grid">
			<div class="section-card violet">
				<p class="eyebrow">Black-hole console</p>
				<div class="preset-row">
					{#each presets as preset}
						<button type="button" onclick={() => selectPreset(preset)}>{preset.label}</button>
					{/each}
				</div>
				<label class="slider-label">
					<span>log10 mass (kg) = {massExponent.toFixed(2)}</span>
					<input type="range" min="-8" max="38" step="0.05" bind:value={massExponent} />
				</label>
				<div class="hero-equation">
					<MathText latex={`${scientificLatex(massKg)}\\ \\mathrm{kg}`} display={true} />
				</div>

				{#if metrics}
					<div class="metric-grid">
						<article>
							<p class="metric-label">Schwarzschild radius</p>
							<p class="metric-value">
								<MathText latex={`${scientificLatex(metrics.schwarzschildRadiusM)}\\ \\mathrm{m}`} />
							</p>
						</article>
						<article>
							<p class="metric-label">Hawking temperature</p>
							<p class="metric-value">
								<MathText latex={`${scientificLatex(metrics.hawkingTemperatureK)}\\ \\mathrm{K}`} />
							</p>
						</article>
						<article>
							<p class="metric-label">Entropy / k_B</p>
							<p class="metric-value"><MathText latex={scientificLatex(metrics.bekensteinEntropyKb)} /></p>
						</article>
						<article>
							<p class="metric-label">Evaporation time</p>
							<p class="metric-value">
								<MathText latex={`${scientificLatex(metrics.evaporationTimeS)}\\ \\mathrm{s}`} />
							</p>
						</article>
						<article>
							<p class="metric-label">Peak Hawking photon</p>
							<p class="metric-value">
								<MathText latex={`${scientificLatex(metrics.peakPhotonEnergyEv)}\\ \\mathrm{eV}`} />
							</p>
						</article>
					</div>
				{/if}

				<MathNote>
					<p>
						The connection to e is indirect but real. Black-hole entropy is still a
						logarithm, <MathText latex={'S=k_B\\ln(W)'} />, and Hawking radiation uses the
						thermal factor <MathText latex={'\\frac{1}{e^x-1}'} />, the same Bose-Einstein
						structure that appears across quantum statistics.
					</p>
				</MathNote>
			</div>

			<div class="section-card gold">
				<p class="eyebrow">Horizon comparison</p>
				<div class="horizon-shell">
					<div class="horizon-reference">
						<div
							class="horizon-earth"
							style:width={`${earthDiameter}px`}
							style:height={`${earthDiameter}px`}
						></div>
						<span>Earth radius</span>
					</div>
					<div class="horizon-reference">
						<div
							class="horizon-hole"
							style:width={`${holeDiameter}px`}
							style:height={`${holeDiameter}px`}
						></div>
						<span>Schwarzschild radius</span>
					</div>
				</div>
				{#if metrics}
					<p class="metric-note">
						The event horizon is {formatNumber(metrics.schwarzschildRadiusM / 1000, 3)} km
						across in radius, compared with Earth’s {formatNumber(earthRadiusM / 1000, 0)} km.
					</p>
					<p class="metric-note horizon-scale-note">
						Shared scale: <MathText latex={`\\frac{r_s}{R_\\oplus}=${scientificLatex(radiusRatio)}`} />.
						As the black hole grows, Earth shrinks within the same visual frame.
					</p>
				{/if}
				<MathNote>
					<p>
						The area law gives entropy proportional to horizon area, not volume. That strange
						geometric fact is one reason black holes became a testing ground for deep links
						between gravity, thermodynamics, and information.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
