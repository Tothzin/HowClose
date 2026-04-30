<script lang="ts">
	import MathText from '$lib/components/MathText.svelte';
	import MathNote from '$lib/components/museum/MathNote.svelte';
	import RoomShell from '$lib/components/museum/RoomShell.svelte';
	import DerivativeWitness from '$lib/components/what/DerivativeWitness.svelte';
	import { formatPrecise } from '$lib/format';

	let slider = $state(0);
	const n = $derived(Math.max(1, Math.round(10 ** (slider / 100 * 6))));
	const limitValue = $derived((1 + 1 / n) ** n);
	const actualE = Math.E;
	const whimsical = [
		'the number that grows by being itself',
		'the patron saint of continuous change',
		'what appears when nature compounds without stopping',
		'the hidden constant inside growth, decay, probability, and calculus'
	];
</script>

<svelte:head>
	<title>Room 3: What is e?</title>
</svelte:head>

<RoomShell
	kicker="Room 3"
	title="What is e?"
	subtitle="A chamber for the constant itself: part rigorous definition, part reverent mythology."
	accent="room-what"
>
	<div class="page-shell room-page">
		<section class="what-grid">
			<div class="section-card silver">
				<p class="eyebrow">Limit definition</p>
				<h2>
					<MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} /> drifting toward
					<MathText latex={'e'} />
				</h2>
				<label class="slider-label">
					<span>n = {n.toLocaleString()}</span>
					<input type="range" min="0" max="100" bind:value={slider} />
				</label>
				<p class="hero-equation">{formatPrecise(limitValue, 8)}</p>
				<p class="metric-note">
					The actual value of e is {formatPrecise(actualE, 8)}. The gap is
					{' '}{formatPrecise(Math.abs(limitValue - actualE), 8)}.
				</p>
				<MathNote>
					<p>
						This limit comes from repeated tiny growth steps. If each step grows by 1/n and
						you take n steps, the total growth is
						<MathText latex={'\\left(1+\\frac{1}{n}\\right)^n'} />. As n increases, the
						staircase converges to <MathText latex={'e'} />.
					</p>
				</MathNote>
			</div>

			<div class="section-card teal">
				<p class="eyebrow">Derivative witness</p>
				<h2>Drag the point and watch slope = value</h2>
				<p class="section-copy">
					For the exponential function <MathText latex={'e^x'} />, the tangent slope at each
					point equals the height of the curve itself. Dragging the point lets you see the
					coincidence become a rule.
				</p>
				<DerivativeWitness />
				<MathNote>
					<p>
						The special property of <MathText latex={'e^x'} /> is that its derivative equals
						itself. That means the tangent slope at every point is numerically identical to
						the height of the curve at that point.
					</p>
				</MathNote>
			</div>
		</section>

		<section class="what-grid">
			<div class="section-card gold">
				<p class="eyebrow">Rigorous definitions</p>
				<div class="formula-stack">
					<p class="metric-label">Limit</p>
					<div class="readout-line">
						<MathText latex={'e=\\lim_{n\\to\\infty}\\left(1+\\frac{1}{n}\\right)^n'} />
					</div>
					<p class="metric-label">Derivative</p>
					<div class="readout-line">
						<MathText latex={'\\frac{d}{dx}e^x=e^x'} />
					</div>
					<p class="metric-label">Logarithm</p>
					<div class="readout-line">
						<MathText latex={'\\ln(x)\\text{ is the inverse of }e^x'} />
					</div>
				</div>
				<MathNote>
					<p>
						The three definitions line up: the limit defines <MathText latex={'e'} />,
						<MathText latex={'e^x'} /> is the function whose rate of change equals itself, and
						<MathText latex={'\\ln(x)'} /> is the inverse operation that recovers the exponent.
					</p>
				</MathNote>
			</div>

			<div class="section-card rose">
				<p class="eyebrow">Whimsical definitions</p>
				<div class="quote-stack">
					{#each whimsical as line}
						<blockquote>“{line}”</blockquote>
					{/each}
				</div>
			</div>
		</section>
	</div>
</RoomShell>
