<script lang="ts">
	import { onMount } from 'svelte';

	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import { formatNumber, formatPrecise } from '$lib/format';
	import type { ShannonPayload } from '$lib/types';
	import { boltzmannEntropy, shannonEntropy, warmEngine } from '$lib/wasm';

	let weights = $state([1, 1, 1, 1, 1]);
	let microstateSlider = $state(12);
	let payload = $state<ShannonPayload | null>(null);
	let boltzmann = $state(0);

	const microstates = $derived(10 ** microstateSlider);
	const scientificMicrostates = $derived(`1.000\\times 10^{${microstateSlider}}`);
	const trailingZerosCopy = $derived(
		microstateSlider === 0 ? 'Exactly one microstate.' : `Exactly 1 followed by ${microstateSlider} zeros.`
	);

	async function refresh() {
		payload = await shannonEntropy([...weights]);
		boltzmann = await boltzmannEntropy(microstates);
	}

	onMount(() => {
		void warmEngine().then(refresh);
	});

	$effect(() => {
		weights;
		microstates;
		void refresh();
	});
</script>

<svelte:head>
	<title>Room 9: e in entropy</title>
</svelte:head>

<RoomShell
	kicker="Room 9"
	title="e in entropy"
	subtitle="A room about uncertainty, logarithms, and the reason entropy prefers additive language even when the underlying possibilities multiply."
	accent="room-entropy"
>
	<div class="page-shell room-page">
		<section class="identity-grid">
			<div class="section-card silver">
				<p class="eyebrow">Distribution playground</p>
				{#each weights as weight, index}
					<label class="slider-label">
						<span>Weight p{index + 1} = {formatNumber(weight, 2)}</span>
						<input
							type="range"
							min="0"
							max="10"
							step="0.1"
							value={weight}
							oninput={(event) =>
								(weights[index] = Number((event.currentTarget as HTMLInputElement).value))}
						/>
					</label>
				{/each}

				{#if payload}
					<div class="metric-grid">
						<article>
							<p class="metric-label">Shannon entropy</p>
							<p class="metric-value">{formatPrecise(payload.nats, 4)} nats</p>
						</article>
						<article>
							<p class="metric-label">In bits</p>
							<p class="metric-value">{formatPrecise(payload.bits, 4)} bits</p>
						</article>
						<article>
							<p class="metric-label">Most likely state</p>
							<p class="metric-value">
								p{payload.normalizedProbs.indexOf(Math.max(...payload.normalizedProbs)) + 1}
							</p>
						</article>
					</div>

					<div class="prob-bars">
						{#each payload.normalizedProbs as prob, index}
							<div class="bar-card entropy-bar">
								<div class="bar-fill" style:height={`${prob * 220}px`}></div>
								<span>p{index + 1}</span>
								<small>{formatPrecise(prob, 3)}</small>
							</div>
						{/each}
					</div>
				{/if}

				<MathNote>
					<p>
						Shannon entropy is <MathText latex={'H=-\\sum p\\log(p)'} />. Using the natural
						logarithm measures uncertainty in nats; dividing by
						<MathText latex={'\\ln(2)'} /> converts the same information into bits.
					</p>
				</MathNote>
			</div>

			<div class="section-card violet">
				<p class="eyebrow">Boltzmann card</p>
				<label class="slider-label">
					<span>log10 microstates W = {microstateSlider}</span>
					<input type="range" min="0" max="24" step="1" bind:value={microstateSlider} />
				</label>
				<div class="hero-equation">
					<MathText latex={`W=10^{${microstateSlider}}`} display={true} />
				</div>
				<div class="metric-grid">
					<article>
						<p class="metric-label">ln(W)</p>
						<p class="metric-value">{formatPrecise(boltzmann, 5)}</p>
					</article>
					<article>
						<p class="metric-label">Microstates</p>
						<p class="metric-value">
							<MathText latex={scientificMicrostates} />
						</p>
						<p class="metric-note">{trailingZerosCopy}</p>
					</article>
					<article>
						<p class="metric-label">Black-hole tie-in</p>
						<p class="metric-value">Room 11</p>
					</article>
				</div>
				<p class="section-copy">
					Taking a logarithm turns multiplicative state-counting into an additive quantity,
					which is why entropy scales sensibly when independent systems are combined.
				</p>
				<MathNote>
					<p>
						Boltzmann’s formula is <MathText latex={'S=k_B\\ln(W)'} />. The logarithm is the
						structural reason entropy is extensive: when microstates multiply, entropy adds.
					</p>
				</MathNote>
			</div>
		</section>
	</div>
</RoomShell>
